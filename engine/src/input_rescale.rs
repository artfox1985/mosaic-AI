//! Skalen-Umbau der Netzeingaenge, Arm g2-b13
//! (`evaluations/PREREG_entity_g2_window.md` Armtabelle g2-b13 und "Paket fuer
//! die zweite Maschine"; Befund: `PREREG_entity_search_generations.md`
//! "ERGEBNIS (1) Eingangs-Inventur").
//!
//! # Weg B: die Skalierung steht IM NETZ-GRAPHEN (Nutzer-Entscheid 2026-12-03)
//!
//! Alle Merkmalsbauer (Rust-Suchpfad, Record-Pfad, Python-Encoder, Cache)
//! liefern weiter die ROHEN Werte: Buchung `/100` (`margin_booked.rs`),
//! Kanal 77 `special_yield` 0..6 und Kanal 78 `special_unlock_distance` 0..3
//! roh. Ein Netz mit Kennung `v1` rechnet am Anfang seines `forward` um:
//!
//! * die zwei Buchungsspalten mal 100/12 (also auf `d/12`, Werte in [-1, 0];
//!   12 = Regelmaximum des Abzugs, `margin_booked.rs`
//!   `pending_settlement_penalty`),
//! * Kanal 77 durch 6, Kanal 78 durch 3 (beide danach in [0, 1]).
//!
//! Der Grund fuer den Graphen statt des Merkmalsbaus: die Kanaele 77/78 liegen
//! im Cache roh als uint8 (`corpus_dataset.py` `_pack_planes`), Bruchteile
//! liessen sich dort nicht speichern. Im Graphen bleibt jeder Bauer und jeder
//! Cache unveraendert, und kein Verbraucher kann die Umrechnung vergessen.
//!
//! m_now liest der Margin-Kopf aus den ROHEN Flachwerten (Skala 100), vor der
//! Umrechnung (`entity_infer.rs` `margin_now_from_flat`).
//!
//! tract und ORT fuehren den Graphen aus und brauchen nichts. Nur der native
//! Pfad (`entity_infer.rs`), der das Netz aus den Gewichten nachrechnet, muss
//! die Umrechnung spiegeln ([`rescale_entity_tokens`], [`rescale_entity_flat`]).
//! Weicht er ab, faellt das in der Lade-Selbstpruefung gegen tract auf
//! (`net.rs` `build_entity_native`, Eingaben in [0, 1) auf allen Stellen).
//!
//! # Kennung IM MODELL
//!
//! `ModelProto.metadata_props`, geschrieben vom Export aus dem Checkpoint:
//!
//! | Schluessel | Wert | Bedeutung |
//! |---|---|---|
//! | `mosaic.input_rescale` | fehlt | `Legacy` (jedes Bestandsnetz) |
//! | `mosaic.input_rescale` | `none` | `Legacy`, ausdruecklich |
//! | `mosaic.input_rescale` | `v1` | `RescaleV1` |
//! | `mosaic.input_rescale` | alles andere, oder doppelt | Ladefehler |
//!
//! Ein unbekannter Wert (etwa eine spaetere `v2`) bricht das Laden ab, statt
//! still als Bestand zu laufen.

use tract_onnx::prelude::Framework;

use crate::features::{SPECIAL_UNLOCK_DISTANCE_CHANNEL, SPECIAL_YIELD_CHANNEL};

/// Schluessel in `ModelProto.metadata_props`.
pub const INPUT_RESCALE_META_KEY: &str = "mosaic.input_rescale";
/// Wert fuer die Fassung g2-b13.
pub const INPUT_RESCALE_V1_VALUE: &str = "v1";
/// Ausdruecklicher Bestandswert.
pub const INPUT_RESCALE_NONE_VALUE: &str = "none";

/// Faktor auf die rohen Buchungswerte (`d/100` -> `d/12`). Python-Spiegel:
/// `x * (100.0 / 12.0)` im fp32-Graphen.
pub const BOOKED_RESCALE_FACTOR_V1: f32 = 100.0 / 12.0;
/// Teiler fuer Kanal 77 (Ertrag hoechstens 6, `round_end.rs` `bonus = pattern_row + 1`).
pub const SPECIAL_YIELD_SCALE_V1: f32 = 6.0;
/// Teiler fuer Kanal 78 (hoechstens 3 offene Nachbarfelder).
pub const SPECIAL_UNLOCK_DISTANCE_SCALE_V1: f32 = 3.0;

/// Eingangsfassung eines Netzes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum InputScaling {
    /// Bestand: der Graph liest die rohen Werte.
    #[default]
    Legacy,
    /// g2-b13: der Graph rechnet Buchung, Kanal 77 und Kanal 78 um.
    RescaleV1,
}

impl InputScaling {
    pub fn is_rescaled(self) -> bool {
        self == InputScaling::RescaleV1
    }

    /// Kurzname fuer Logs.
    pub fn as_str(self) -> &'static str {
        match self {
            InputScaling::Legacy => INPUT_RESCALE_NONE_VALUE,
            InputScaling::RescaleV1 => INPUT_RESCALE_V1_VALUE,
        }
    }
}

/// Fassung aus (Schluessel, Wert)-Paaren der Metadaten. Fehlender Schluessel
/// heisst `Legacy`; ein unbekannter Wert oder ein doppelter Schluessel ist ein
/// Fehler (nie still Bestand).
pub fn scaling_from_metadata<'a, I>(props: I) -> Result<InputScaling, String>
where
    I: IntoIterator<Item = (&'a str, &'a str)>,
{
    let mut found: Option<InputScaling> = None;
    for (key, value) in props {
        if key != INPUT_RESCALE_META_KEY {
            continue;
        }
        if found.is_some() {
            return Err(format!("Metadaten-Schluessel {INPUT_RESCALE_META_KEY:?} doppelt"));
        }
        found = Some(match value {
            INPUT_RESCALE_V1_VALUE => InputScaling::RescaleV1,
            INPUT_RESCALE_NONE_VALUE => InputScaling::Legacy,
            other => {
                return Err(format!(
                    "Metadaten {INPUT_RESCALE_META_KEY:?} = {other:?} unbekannt (erwartet \
                     {INPUT_RESCALE_V1_VALUE:?} oder {INPUT_RESCALE_NONE_VALUE:?}); Engine zu alt fuer dieses Netz?"
                ))
            }
        });
    }
    Ok(found.unwrap_or_default())
}

/// Fassung aus einem bereits gelesenen ONNX-Protobuf.
pub fn scaling_from_proto(proto: &tract_onnx::pb::ModelProto) -> Result<InputScaling, String> {
    scaling_from_metadata(proto.metadata_props.iter().map(|p| (p.key.as_str(), p.value.as_str())))
}

/// Fassung der ONNX-Datei unter `path` (liest nur den Protobuf, baut keinen Plan).
pub fn read_onnx_input_scaling(path: &str) -> Result<InputScaling, String> {
    let proto = tract_onnx::onnx()
        .proto_model_for_path(path)
        .map_err(|e| format!("{path}: ONNX-Protobuf nicht lesbar: {e}"))?;
    scaling_from_proto(&proto).map_err(|e| format!("{path}: {e}"))
}

/// Native Spiegelung, Ebenen-Teil: `tok` im Token-Layout des nativen Pfads
/// (`[rows][channels]`, Kanal innen). Teilt Kanal 77 durch 6 und 78 durch 3.
/// `Legacy`: keine Aenderung. Voraussetzung `channels > 78` prueft
/// `EntityNet::load`.
pub fn rescale_entity_tokens(tok: &mut [f32], channels: usize, scaling: InputScaling) {
    if !scaling.is_rescaled() {
        return;
    }
    assert!(channels > SPECIAL_UNLOCK_DISTANCE_CHANNEL, "{channels} Kanaele, Kennung v1 braucht 77 und 78");
    for row in tok.chunks_exact_mut(channels) {
        row[SPECIAL_YIELD_CHANNEL] /= SPECIAL_YIELD_SCALE_V1;
        row[SPECIAL_UNLOCK_DISTANCE_CHANNEL] /= SPECIAL_UNLOCK_DISTANCE_SCALE_V1;
    }
}

/// Native Spiegelung, Flach-Teil: EINE Zeile mit genau `flat_in` Werten. An
/// den Buchungs-Breiten (`margin_booked::margin_booked_wanted`) werden die
/// zwei letzten Werte mit [`BOOKED_RESCALE_FACTOR_V1`] multipliziert, sonst
/// nichts. `Legacy`: keine Aenderung.
pub fn rescale_entity_flat(row: &mut [f32], flat_in: usize, scaling: InputScaling) {
    if !scaling.is_rescaled() || !crate::margin_booked::margin_booked_wanted_for_model(flat_in) {
        return;
    }
    assert_eq!(row.len(), flat_in);
    let off = flat_in - crate::margin_booked::MARGIN_BOOKED_VALUES;
    for v in &mut row[off..] {
        *v *= BOOKED_RESCALE_FACTOR_V1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn metadata_parsing() {
        assert_eq!(scaling_from_metadata(std::iter::empty::<(&str, &str)>()), Ok(InputScaling::Legacy));
        assert_eq!(scaling_from_metadata([("producer", "x")]), Ok(InputScaling::Legacy));
        assert_eq!(scaling_from_metadata([(INPUT_RESCALE_META_KEY, "none")]), Ok(InputScaling::Legacy));
        assert_eq!(scaling_from_metadata([(INPUT_RESCALE_META_KEY, "v1")]), Ok(InputScaling::RescaleV1));
        // Laut statt still: unbekannter Wert, Gross-/Kleinschreibung, Leerzeichen, doppelt.
        for bad in ["v2", "V1", " v1", "1", ""] {
            assert!(scaling_from_metadata([(INPUT_RESCALE_META_KEY, bad)]).is_err(), "Wert {bad:?}");
        }
        assert!(scaling_from_metadata([(INPUT_RESCALE_META_KEY, "v1"), (INPUT_RESCALE_META_KEY, "v1")]).is_err());
        assert_eq!(InputScaling::default(), InputScaling::Legacy);
    }

    /// Bestandsnetz-Fixture ohne Kennung: der Lader liefert `Legacy`.
    #[test]
    fn fixture_onnx_without_marker_is_legacy() {
        let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests").join("fixtures").join("net_k7_nomoon.onnx");
        let s = read_onnx_input_scaling(p.to_str().expect("Pfad")).expect("Fixture lesbar");
        assert_eq!(s, InputScaling::Legacy);
    }

    /// Legacy: Token- und Flachpuffer bitgleich.
    #[test]
    fn legacy_leaves_buffers_bit_identical() {
        let c = crate::features::NUM_PLANES_CHANNELS;
        let tok: Vec<f32> = (0..36 * c).map(|i| (i % 7) as f32 * 0.37).collect();
        let mut t = tok.clone();
        rescale_entity_tokens(&mut t, c, InputScaling::Legacy);
        assert!(t.iter().zip(tok.iter()).all(|(a, b)| a.to_bits() == b.to_bits()));
        for w in [888usize, 890, 920, 968] {
            let flat: Vec<f32> = (0..w).map(|i| -((i % 13) as f32) / 100.0).collect();
            let mut f = flat.clone();
            rescale_entity_flat(&mut f, w, InputScaling::Legacy);
            assert!(f.iter().zip(flat.iter()).all(|(a, b)| a.to_bits() == b.to_bits()), "Breite {w}");
        }
    }

    /// v1: genau Kanal 77, Kanal 78 und (nur an Buchungs-Breiten) die zwei
    /// letzten Flachwerte aendern sich, mit den erwarteten Werten.
    #[test]
    fn rescale_v1_changes_exactly_the_three_blocks() {
        let c = crate::features::NUM_PLANES_CHANNELS;
        let rows = 2 * 36;
        let tok: Vec<f32> = (0..rows * c).map(|i| (i % 7) as f32).collect();
        let mut t = tok.clone();
        rescale_entity_tokens(&mut t, c, InputScaling::RescaleV1);
        for (i, (new, old)) in t.iter().zip(tok.iter()).enumerate() {
            match i % c {
                SPECIAL_YIELD_CHANNEL => assert_eq!(*new, old / 6.0, "Stelle {i}"),
                SPECIAL_UNLOCK_DISTANCE_CHANNEL => assert_eq!(*new, old / 3.0, "Stelle {i}"),
                _ => assert_eq!(new.to_bits(), old.to_bits(), "Stelle {i} veraendert"),
            }
        }
        for w in crate::margin_booked::MARGIN_BOOKED_WIDTHS {
            let mut flat = vec![0.25f32; w];
            flat[w - 2] = -6.0 / 100.0;
            flat[w - 1] = -12.0 / 100.0;
            let old = flat.clone();
            rescale_entity_flat(&mut flat, w, InputScaling::RescaleV1);
            assert!(flat[..w - 2].iter().zip(old.iter()).all(|(a, b)| a.to_bits() == b.to_bits()), "Breite {w}");
            assert!((flat[w - 2] - (-0.5)).abs() < 1e-6, "Breite {w}: {}", flat[w - 2]);
            assert!((flat[w - 1] - (-1.0)).abs() < 1e-6, "Breite {w}: {}", flat[w - 1]);
        }
        // Ohne Buchungs-Breite bleibt der Flachvektor unberuehrt.
        for w in [888usize, 936, 918, 966] {
            let flat: Vec<f32> = (0..w).map(|i| i as f32 * 1e-3).collect();
            let mut f = flat.clone();
            rescale_entity_flat(&mut f, w, InputScaling::RescaleV1);
            assert!(f.iter().zip(flat.iter()).all(|(a, b)| a.to_bits() == b.to_bits()), "Breite {w}");
        }
    }
}
