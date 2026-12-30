//! Fabriken und Kuppelplatten als eigene Tokens mit gemeinsamen Gewichten (g4-b25,
//! `PREREG_shared_factory_weights.md` par.3 und par.9). Gegenstueck zu `engine/py/shared_items.py`; Bauform,
//! Stellen und Namen stehen dort. Erkannt an der Kennung `mosaic.shared_items` in den ONNX-`metadata_props`.
//!
//! Rechenweg: 11 Dinge (4 Fabriken, 3 offene, 4 gezogene Platten) -> je Sorte ein Leser -> Tokens hinter den
//! 36 Zellen im selben Rumpf -> Summe je Gruppe in den Flach-Zweig, je Ding ein Zugkopf. Leere
//! Plattenplaetze liest kein Token, ihre Merkmale nach dem Rumpf sind 0.

use super::{Act, Linear, OnnxWeights};

pub(super) const META_KEY: &str = "mosaic.shared_items";
pub(super) const META_VALUE: &str = "v1";

const FLAT_WIDTH: usize = 1127;
const N_ACTIONS: usize = 451;
const ITEM_VALUES: usize = 28;
const N_FACTORIES: usize = 4;
const N_DISPLAY: usize = 3;
const N_DRAWN: usize = 4;
const N_CELLS: usize = 4;
const N_COLORS: usize = 5;
const N_SLOTS: usize = 9;
pub(super) const N_ITEMS: usize = N_FACTORIES + N_DISPLAY + N_DRAWN;
/// Grenzen der drei Gruppen in den Dingen.
const GROUP_ENDS: [usize; 3] = [N_FACTORIES, N_FACTORIES + N_DISPLAY, N_ITEMS];

/// Fabrik-Bloecke im Flachvektor: (Anfang, Breite je Fabrik), wie `factory_permutation.FLAT_BLOCKS`.
const FACTORY_BLOCKS: [(usize, usize); 3] = [(35, 12), (616, 15), (923, 1)];
const DISPLAY_BASE: usize = 681;
const DISPLAY_STRIDE: usize = 8;
const DISPLAY_TYPE_BASE: usize = 714;
const DRAWN_BASE: usize = 947;

const STONE_BASE: usize = 10;
const STONE_STRIDE: usize = 6;
const STONE_GROUPS: usize = 40;
const BONUS_CHIP_BASE: usize = 401;
const DISPLAY_MOVE_BASE: usize = 328;
const DRAWN_MOVE_BASE: usize = 355;
const FACTORY_MOVES: usize = STONE_GROUPS + 1;

/// Stellen des Flachvektors, die zu keinem Ding gehoeren, in alter Reihenfolge.
fn rest_columns() -> Vec<usize> {
    let mut used = [false; FLAT_WIDTH];
    let mut mark = |from: usize, len: usize| used[from..from + len].iter_mut().for_each(|u| *u = true);
    for (start, width) in FACTORY_BLOCKS {
        mark(start, width * N_FACTORIES);
    }
    mark(DISPLAY_BASE, DISPLAY_STRIDE * N_DISPLAY);
    mark(DISPLAY_TYPE_BASE, 2 * N_DISPLAY);
    mark(DRAWN_BASE, ITEM_VALUES * N_DRAWN);
    (0..FLAT_WIDTH).filter(|&c| !used[c]).collect()
}

/// Zugnummer jedes Zuges der Dinge, in der Reihenfolge der Zugkoepfe (Ding fuer Ding).
fn item_moves() -> Vec<usize> {
    let mut out = Vec::new();
    for k in 0..N_FACTORIES {
        out.extend((0..STONE_GROUPS).map(|i| STONE_BASE + STONE_STRIDE * i + k));
        out.push(BONUS_CHIP_BASE + k);
    }
    for (base, n) in [(DISPLAY_MOVE_BASE, N_DISPLAY), (DRAWN_MOVE_BASE, N_DRAWN)] {
        out.extend(base..base + n * N_SLOTS);
    }
    out
}

/// Die 28 Werte jedes Dings aus dem (umskalierten) Flachvektor nach `out` [11][28].
fn write_item_values(flat: &[f32], out: &mut [f32]) {
    let (factories, tiles) = out.split_at_mut(N_FACTORIES * ITEM_VALUES);
    for (k, row) in factories.chunks_exact_mut(ITEM_VALUES).enumerate() {
        let mut at = 0;
        for (start, width) in FACTORY_BLOCKS {
            row[at..at + width].copy_from_slice(&flat[start + k * width..start + (k + 1) * width]);
            at += width;
        }
    }
    let (display, drawn) = tiles.split_at_mut(N_DISPLAY * ITEM_VALUES);
    for (t, tile) in display.chunks_exact_mut(ITEM_VALUES).enumerate() {
        // Auslage in der Schreibweise der Zwischenstufe: je Feld 5 Farben, Wild, Spezial.
        let (special, wild) = (flat[DISPLAY_TYPE_BASE + 2 * t], flat[DISPLAY_TYPE_BASE + 2 * t + 1]);
        for (c, cell) in tile.chunks_exact_mut(ITEM_VALUES / N_CELLS).enumerate() {
            let color = flat[DISPLAY_BASE + DISPLAY_STRIDE * t + 2 * c + 1] * N_COLORS as f32;
            for (k, v) in cell[..N_COLORS].iter_mut().enumerate() {
                *v = (1.0 - (color - (k + 1) as f32).abs()).max(0.0);
            }
            let blank = (1.0 - color).max(0.0);
            cell[N_COLORS] = blank * wild;
            cell[N_COLORS + 1] = blank * special;
        }
    }
    drawn.copy_from_slice(&flat[DRAWN_BASE..DRAWN_BASE + N_DRAWN * ITEM_VALUES]);
}

/// Leser einer Sorte: 28 -> 64 -> d.
#[derive(Clone, Debug)]
struct Reader {
    l1: Linear,
    l2: Linear,
}

impl Reader {
    fn load(w: &OnnxWeights, prefix: &str, d: usize) -> Result<Reader, String> {
        let hidden = w.bias_len(&format!("{prefix}.0"))?;
        Ok(Reader {
            l1: w.linear_matmul(&format!("{prefix}.0"), ITEM_VALUES, hidden)?,
            l2: w.linear_matmul(&format!("{prefix}.2"), hidden, d)?,
        })
    }

    fn forward(&self, values: &[f32], out: &mut [f32]) {
        let m = values.len() / ITEM_VALUES;
        let mut hidden = vec![0.0f32; m * self.l1.n_out];
        self.l1.forward(values, m, &mut hidden, Act::Relu);
        self.l2.forward(&hidden, m, out, Act::None);
    }
}

/// Zugkopf einer Sorte: `out(relu(item(Ding) + context(Stellung)))`.
#[derive(Clone, Debug)]
struct ItemMoves {
    context: Linear,
    item: Linear,
    out: Linear,
}

impl ItemMoves {
    fn load(w: &OnnxWeights, prefix: &str, context_width: usize, d: usize, n_moves: usize) -> Result<ItemMoves, String> {
        let context = w.linear_gemm(&format!("{prefix}.context"))?;
        if context.k != context_width {
            return Err(format!("{prefix}.context: Eingang {} statt {context_width}", context.k));
        }
        let hidden = context.n_out;
        Ok(ItemMoves {
            item: w.linear_matmul(&format!("{prefix}.item"), d, hidden)?,
            out: w.linear_matmul(&format!("{prefix}.out"), hidden, n_moves)?,
            context,
        })
    }

    /// Haengt die Logits von `items` [m][d] an `out` an; `context` [context_width] ist die Stellung.
    fn append_logits(&self, context: &[f32], items: &[f32], out: &mut Vec<f32>) {
        let h = self.context.n_out;
        let m = items.len() / self.item.k;
        let mut ctx = vec![0.0f32; h];
        self.context.forward(context, 1, &mut ctx, Act::None);
        let mut hidden = vec![0.0f32; m * h];
        self.item.forward(items, m, &mut hidden, Act::None);
        for row in hidden.chunks_exact_mut(h) {
            row.iter_mut().zip(&ctx).for_each(|(v, c)| *v = (*v + *c).max(0.0));
        }
        let from = out.len();
        out.resize(from + m * self.out.n_out, 0.0);
        self.out.forward(&hidden, m, &mut out[from..], Act::None);
    }
}

#[derive(Clone, Debug)]
pub(super) struct SharedItems {
    d: usize,
    factory_reader: Reader,
    tile_reader: Reader,
    /// Versatz gezogener gegen offene Platten.
    drawn_kind: Vec<f32>,
    factory_moves: ItemMoves,
    tile_moves: ItemMoves,
    rest_columns: Vec<usize>,
    /// Zugnummer je Logit in Rechenreihenfolge: uebrige Zuege, dann die der Dinge.
    move_ids: Vec<usize>,
}

impl SharedItems {
    /// `None` ohne Kennung. `rest_moves` = Ausgangsbreite der letzten Policy-Schicht.
    pub(super) fn load(
        w: &OnnxWeights,
        flat_in: usize,
        d: usize,
        context_width: usize,
        rest_moves: usize,
    ) -> Result<Option<SharedItems>, String> {
        match w.shared_items.as_deref() {
            None => return Ok(None),
            Some(META_VALUE) => {}
            Some(other) => return Err(format!("{META_KEY}={other:?} unbekannt (erlaubt {META_VALUE:?})")),
        }
        if flat_in != FLAT_WIDTH {
            return Err(format!("{META_KEY}: Flachbreite {flat_in} statt {FLAT_WIDTH}"));
        }
        let items = item_moves();
        let mut move_ids: Vec<usize> = (0..N_ACTIONS).filter(|m| !items.contains(m)).collect();
        if move_ids.len() != rest_moves {
            return Err(format!("{META_KEY}: policy_head gibt {rest_moves} Zuege statt {}", move_ids.len()));
        }
        move_ids.extend(items);
        let p = |name: &str| format!("shared_items.{name}");
        Ok(Some(SharedItems {
            d,
            factory_reader: Reader::load(w, &p("factory_reader"), d)?,
            tile_reader: Reader::load(w, &p("tile_reader"), d)?,
            drawn_kind: w.vec(&p("drawn_kind"), d)?,
            factory_moves: ItemMoves::load(w, &p("factory_moves"), context_width, d, FACTORY_MOVES)?,
            tile_moves: ItemMoves::load(w, &p("tile_moves"), context_width, d, N_SLOTS)?,
            rest_columns: rest_columns(),
            move_ids,
        }))
    }

    /// Breite des Eingangs, den der Flach-Zweig bekommt.
    pub(super) fn flat_branch_inputs(&self) -> usize {
        self.rest_columns.len() + GROUP_ENDS.len() * self.d
    }

    /// Tokens der Dinge [11][d] vor dem Rumpf. `present` [11]: `false` = leerer Plattenplatz (eine belegte Platte
    /// hat vier gesetzte Werte); Fabriken sind immer da.
    pub(super) fn write_tokens(&self, flat: &[f32], out: &mut [f32], present: &mut [bool]) {
        let mut values = [0.0f32; N_ITEMS * ITEM_VALUES];
        write_item_values(flat, &mut values);
        for (there, item) in present.iter_mut().zip(values.chunks_exact(ITEM_VALUES)).skip(N_FACTORIES) {
            *there = item.iter().any(|&v| v != 0.0);
        }
        let (factories, tiles) = out.split_at_mut(N_FACTORIES * self.d);
        self.factory_reader.forward(&values[..N_FACTORIES * ITEM_VALUES], factories);
        self.tile_reader.forward(&values[N_FACTORIES * ITEM_VALUES..], tiles);
        for tile in tiles[N_DISPLAY * self.d..].chunks_exact_mut(self.d) {
            tile.iter_mut().zip(&self.drawn_kind).for_each(|(v, k)| *v += *k);
        }
    }

    /// Eingang des Flach-Zweigs: uebrige Werte, dann je Gruppe die Summe der Merkmale `items` [11][d] nach dem Rumpf.
    pub(super) fn write_flat_branch_input(&self, flat: &[f32], items: &[f32], out: &mut [f32]) {
        let (rest, sums) = out.split_at_mut(self.rest_columns.len());
        rest.iter_mut().zip(&self.rest_columns).for_each(|(v, &c)| *v = flat[c]);
        sums.iter_mut().for_each(|v| *v = 0.0);
        let mut from = 0;
        for (sum, to) in sums.chunks_exact_mut(self.d).zip(GROUP_ENDS) {
            for item in items[from * self.d..to * self.d].chunks_exact(self.d) {
                sum.iter_mut().zip(item).for_each(|(v, x)| *v += *x);
            }
            from = to;
        }
    }

    /// Alle 451 Logits einer Stellung in der Nummerierung der Engine. `rest` sind die Logits der uebrigen Zuege.
    pub(super) fn append_policy(&self, context: &[f32], rest: &[f32], items: &[f32], out: &mut Vec<f32>) {
        let mut logits = rest.to_vec();
        let (factories, tiles) = items.split_at(N_FACTORIES * self.d);
        self.factory_moves.append_logits(context, factories, &mut logits);
        self.tile_moves.append_logits(context, tiles, &mut logits);
        debug_assert_eq!(logits.len(), self.move_ids.len());
        let from = out.len();
        out.resize(from + N_ACTIONS, 0.0);
        for (&id, v) in self.move_ids.iter().zip(logits) {
            out[from + id] = v;
        }
    }

    pub(super) fn policy_width(&self) -> usize {
        N_ACTIONS
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn columns_and_moves_match_the_python_layout() {
        assert_eq!(rest_columns().len(), 873);
        let mut moves = item_moves();
        assert_eq!(moves.len(), N_ACTIONS - 224);
        moves.sort_unstable();
        moves.dedup();
        assert_eq!(moves.len(), N_ACTIONS - 224);
        assert_eq!(FACTORY_BLOCKS.iter().map(|b| b.1).sum::<usize>(), ITEM_VALUES);
    }

    /// Eine Platte aus der Auslage bekommt dieselben 28 Werte wie dieselbe Platte unter den gezogenen.
    #[test]
    fn display_tile_uses_the_drawn_tile_pattern() {
        let mut flat = vec![0.0f32; FLAT_WIDTH];
        // Platte 1: Farbe 2, Farbe 5, leer (Spezial), Farbe 1.
        for (c, color) in [2.0f32, 5.0, 0.0, 1.0].into_iter().enumerate() {
            flat[DISPLAY_BASE + DISPLAY_STRIDE + 2 * c + 1] = color / 5.0;
        }
        flat[DISPLAY_TYPE_BASE + 2] = 1.0;
        let mut out = vec![0.0f32; N_ITEMS * ITEM_VALUES];
        write_item_values(&flat, &mut out);
        let tile = &out[(N_FACTORIES + 1) * ITEM_VALUES..(N_FACTORIES + 2) * ITEM_VALUES];
        let on: Vec<usize> = tile.iter().enumerate().filter(|(_, v)| **v > 0.5).map(|(i, _)| i).collect();
        assert_eq!(on, vec![1, 7 + 4, 14 + 6, 21]);
        assert!((tile.iter().sum::<f32>() - 4.0).abs() < 1e-5);
        assert!(out[N_FACTORIES * ITEM_VALUES..(N_FACTORIES + 1) * ITEM_VALUES].iter().all(|v| *v == 0.0 || *v == 1.0));
    }
}
