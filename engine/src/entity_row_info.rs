//! Reihen-Info auf dem Zell-Token (PREREG_entity_net_tiling.md par.4i-h-8, Schritt B): nativer Spiegel von
//! `engine/py/entity_row_info.py`. Das Entity-Netz mit Kennung `mosaic.entity_row_info` = `v1` (ONNX
//! `metadata_props`, geschrieben von `export_onnx.py`) rechnet aus Planes und Flachvektor 16 feste Kanaele und
//! haengt sie VOR der Einbettung an die Zell-Token; `conv.embed` hat dann `C + 16` Eingaenge.
//!
//! Kanaele je Spieler (Ausgang: Spieler am Zug 0-7, Gegner 8-15): 0 Fuellstand der speisenden Reihe, 1 voll
//! (>= 0,999), 2-6 Farbe (5-fach), 7 "Farbe passt auf offenes Feld" (`dome.rs::accepts`; Vollstaendigkeit der
//! Reihe und Reihenfolge-Sperre werden NICHT geprueft). Jeder Reihenwert steht auf allen 6 Zellen der Brettzeile
//! der Reihe (Zelle = Zeile * 6 + Spalte).
//!
//! Spaltenlage der Musterreihen im Flachvektor: Spielerblock ab dem Index von `estimated_score` minus 1
//! (`features::SOLVER_INPUT_INDICES`), Reihen ab Blockanfang + 3, je Reihe Fuellstand und 5 Farben. Im
//! loeserfreien Vektor (`features::solver_free_legacy_width`) rueckt jede Spalte um die Zahl der davor
//! gestrichenen Loeser-Indizes vor. Die Breite wird wie in `entity_infer::margin_now_from_flat` an der Breite
//! OHNE Chip-Stufen-Block entschieden.
//!
//! Eingaben: ROHE Planes und rohes Flach (die Skalierung `input_rescale` beruehrt weder Kanaele 0-31 noch die
//! Reihenspalten, siehe Python-Modulkopf).

use crate::features::{solver_free_legacy_width, SOLVER_INPUT_INDICES};

/// Zahl der angehaengten Kanaele.
pub const ROW_INFO_CHANNELS: usize = 16;
/// `metadata_props`-Schluessel und -Wert (Spiegel: `entity_row_info.py`).
pub const ROW_INFO_META_KEY: &str = "mosaic.entity_row_info";
pub const ROW_INFO_META_VALUE: &str = "v1";

const CELLS: usize = 36;
const PER_PLAYER: usize = ROW_INFO_CHANNELS / 2;
const N_ROWS: usize = 6;
const ROW_STRIDE: usize = 6;
const ROW_OFFSET_IN_BLOCK: usize = 3;
const BOARD_CHANNEL_BASE: [usize; 2] = [0, 16];

/// Erste Reihenspalte je Spieler (am Zug, Gegner) im Flachvektor der Breite `flat_width`.
pub fn pattern_row_base(flat_width: usize) -> [usize; 2] {
    let full = [
        SOLVER_INPUT_INDICES[0] - 1 + ROW_OFFSET_IN_BLOCK,
        SOLVER_INPUT_INDICES[1] - 1 + ROW_OFFSET_IN_BLOCK,
    ];
    let base_width = crate::chip_stage::chip_stage_base_width(flat_width).unwrap_or(flat_width);
    if solver_free_legacy_width(base_width).is_none() {
        return full;
    }
    let shift = |b: usize| SOLVER_INPUT_INDICES.iter().filter(|&&d| d < b).count();
    [full[0] - shift(full[0]), full[1] - shift(full[1])]
}

/// Schreibt die 16 Kanaele fuer EINE Stichprobe in die Token-Zeilen `rows` ([36][stride]) ab Spalte
/// `offset`. `planes`: Kanal-major [C][36] (mindestens 32 Kanaele), `flat`: roher Flachvektor der
/// Modellbreite `flat_in`.
pub fn write_row_info(planes: &[f32], flat: &[f32], flat_in: usize, rows: &mut [f32], stride: usize, offset: usize) {
    assert!(planes.len() >= 32 * CELLS, "Planes: {} Werte, Brettkanaele 0-31 fehlen", planes.len());
    assert!(offset + ROW_INFO_CHANNELS <= stride);
    let bases = pattern_row_base(flat_in);
    for (pl, &base) in bases.iter().enumerate() {
        let bc = BOARD_CHANNEL_BASE[pl];
        let pb = |ch: usize, cell: usize| planes[(bc + ch) * CELLS + cell];
        for r in 0..N_ROWS {
            let fill = flat[base + ROW_STRIDE * r];
            let color: [f32; 5] = std::array::from_fn(|k| flat[base + ROW_STRIDE * r + 1 + k]);
            let has_color = color.iter().sum::<f32>().min(1.0);
            let full_row = if fill >= 0.999 { 1.0 } else { 0.0 };
            for col in 0..N_ROWS {
                let cell = r * N_ROWS + col;
                let out = &mut rows[cell * stride + offset + pl * PER_PLAYER..][..PER_PLAYER];
                out[0] = fill;
                out[1] = full_row;
                out[2..7].copy_from_slice(&color);
                let filled = (1..7).map(|ch| pb(ch, cell)).sum::<f32>().min(1.0);
                let open_cell = pb(0, cell) * (1.0 - filled) * (1.0 - pb(15, cell));
                let normal_match = (0..5).map(|k| pb(7 + k, cell) * color[k]).sum::<f32>() * pb(12, cell);
                out[7] = open_cell * (normal_match + pb(13, cell) * has_color).min(1.0);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn row_bases_full_and_solver_free() {
        // Voller Vektor 920 (888 + Chip-Gedaechtnis 30 + Buchung 2): Bloecke ab 88 / 140, Reihen ab +3.
        assert_eq!(pattern_row_base(920), [91, 143]);
        // Loeserfrei (920 - 92 = 828): Loeser-Spalte 89 faellt vor Spieler 0, 89 und 141 vor Spieler 1.
        assert_eq!(pattern_row_base(828), [90, 141]);
        // Loeserfreie Breite der Basis 888 ohne Zusaetze.
        assert_eq!(pattern_row_base(888 - 92), [90, 141]);
    }

    /// Zelle (Zeile, Spalte) -> Index; `rows` fuer einen Zustand ohne Planes-Belegung.
    fn run(planes: &[f32], flat: &[f32], flat_in: usize) -> Vec<f32> {
        let mut rows = vec![0.0f32; CELLS * ROW_INFO_CHANNELS];
        write_row_info(planes, flat, flat_in, &mut rows, ROW_INFO_CHANNELS, 0);
        rows
    }

    #[test]
    fn row_values_land_on_their_board_row() {
        let (w, planes) = (920usize, vec![0.0f32; 79 * CELLS]);
        let mut flat = vec![0.0f32; w];
        let base = pattern_row_base(w)[0] + 6 * 3; // Reihe 3: 2 von 4, Farbe 2
        flat[base] = 0.5;
        flat[base + 1 + 2] = 1.0;
        let rows = run(&planes, &flat, w);
        for cell in 0..CELLS {
            let (r, ch) = (cell / 6, &rows[cell * ROW_INFO_CHANNELS..(cell + 1) * ROW_INFO_CHANNELS]);
            assert_eq!(ch[0], if r == 3 { 0.5 } else { 0.0 }, "Fuellstand Zelle {cell}");
            assert_eq!(ch[2 + 2], if r == 3 { 1.0 } else { 0.0 }, "Farbe Zelle {cell}");
            assert_eq!(ch[1], 0.0, "nicht voll");
        }
    }

    #[test]
    fn fits_follows_accepts() {
        // Gegner (Brettkanaele ab 16), Reihe 1 voll, Farbe 4; sechs Zellen der Zeile 1 mit je anderem Slot.
        let (w, g) = (828usize, 16usize);
        let mut planes = vec![0.0f32; 79 * CELLS];
        let mut flat = vec![0.0f32; w];
        let base = pattern_row_base(w)[1] + 6;
        flat[base] = 1.0;
        flat[base + 1 + 4] = 1.0;
        // (Typ-Kanal, geforderte Farbe oder -1, gefuellt, gesperrt), wie der Python-Test RowInfoTests.
        for (c, (typ, req, filled, locked)) in
            [(12usize, 4i32, 0.0f32, 0.0f32), (12, 3, 0.0, 0.0), (13, -1, 0.0, 0.0), (14, -1, 0.0, 0.0), (12, 4, 1.0, 0.0), (12, 4, 0.0, 1.0)]
                .into_iter()
                .enumerate()
        {
            let cell = 6 + c;
            planes[g * CELLS + cell] = 1.0;
            planes[(g + typ) * CELLS + cell] = 1.0;
            if req >= 0 {
                planes[(g + 7 + req as usize) * CELLS + cell] = 1.0;
            }
            planes[(g + 1) * CELLS + cell] = filled;
            planes[(g + 15) * CELLS + cell] = locked;
        }
        let rows = run(&planes, &flat, w);
        let fits: Vec<f32> = (0..6).map(|c| rows[(6 + c) * ROW_INFO_CHANNELS + 8 + 7]).collect();
        assert_eq!(fits, vec![1.0, 0.0, 1.0, 0.0, 0.0, 0.0]);
        let full: f32 = (0..6).map(|c| rows[(6 + c) * ROW_INFO_CHANNELS + 8 + 1]).sum();
        assert_eq!(full, 6.0);
    }
}
