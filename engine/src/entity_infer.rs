//! Eigene Vorwaerts-Inferenz fuer das Entity-Netz (`MosaicEntityNet`,
//! `engine/py/neural_net.py`, Klassen `EntityCellTrunk` / `_EntityBlock` /
//! `_EntityAttention` / `Mosaic2DNet`), Auftrag 2026-11-30
//! (`PREREG_entity_search_generations.md` par.10.11 "Naechster Schritt").
//!
//! Schalter `MOSAIC_ENTITY_NATIVE=1` (Default AUS, `net.rs::entity_native_enabled`).
//! Bei AUS wird dieses Modul nicht betreten; der tract-Pfad laeuft unveraendert.
//!
//! ## Gewichte
//!
//! Aus DERSELBEN ONNX-Datei, ueber den Protobuf-Leser von tract-onnx
//! (`tract_onnx::onnx().proto_model_for_path`, `tract_onnx::pb`). Kein
//! eigener Gewichts-Export: eine zweite Datei je Modell koennte gegen das
//! ONNX driften, und jedes bestehende Entity-ONNX waere ohne Nachexport
//! unbenutzbar. Die 2D-Linearschichten exportiert torch als `Gemm` mit
//! benannten Initializern (`flat_branch.0.weight`, Layout [out, in],
//! `transB=1`); die 3D-Linearschichten des Token-Trunks dagegen als
//! `MatMul` mit ANONYMEM, bereits transponiertem Initializer
//! (`onnx::MatMul_357`, Layout [in, out]) plus nachfolgendem `Add` mit dem
//! benannten Bias. Die Rolle eines solchen Gewichts wird deshalb ueber den
//! Graphen bestimmt: `MatMul(x, W) -> Add(bias, .)`, Rolle = Bias-Name mit
//! `.bias` -> `.weight` (geprueft am g1-ONNX, 2026-11-30).
//!
//! ## Akteur/Kritiker-ONNX (g2-b30, 2026-12-04)
//!
//! `tools/export_actor_critic_onnx.py` legt zwei vollstaendige Entity-Netze in EIN
//! ONNX: Initializer `actor.*` und `critic.*`, Knoten in den Scopes `/actor/...` und
//! `/critic/...`; `policy` kommt aus dem Akteur, alle anderen Ausgaenge aus dem
//! Kritiker. torch schneidet die toten Koepfe weg: im g2-b30s1-ONNX gibt es keine
//! `actor.value_head.*` / `actor.points_head.*` und kein `critic.policy_head.*`
//! (per grep auf die Datei, 2026-12-04). Erkennung `EntityNet::onnx_is_actor_critic`,
//! Laden `EntityNet::load_actor_critic`: beide Netze aus demselben Protobuf mit
//! Namens-Praefix (`OnnxWeights::from_proto`), Graph-Fakten ohne Namen (Attention-
//! Skala, Bereichswerte des Margin-Kopfs) nur aus Knoten im Scope des Netzes. Der
//! Kritiker ist das aeussere `EntityNet`, der Akteur haengt als `policy_net` daran;
//! alle Abfragen (`has_margin_head`, `margin_leaf`, `input_scaling`, ...) beziehen sich
//! auf den Kritiker. Eingangsform und Eingangsfassung muessen gleich sein, der
//! Akteur muss einen Policy-Kopf tragen und der Kritiker darf keinen tragen, sonst
//! Ladefehler; die Policy-Breite prueft die Lade-Selbstpruefung gegen tract
//! (`net.rs` `build_entity_native`). Rechenkosten: zwei Rumpf-Durchlaeufe je Aufruf.
//!
//! ## Zwei-Tuerme-ONNX (g2-b35, 2026-12-04)
//!
//! `tools/export_towers_onnx.py` legt EIN `MosaicEntityTowersNet`
//! (`engine/py/entity_towers_net.py`) in eine Huelle mit dem Attribut `towers`; alle
//! Initializer heissen darum `towers.*` (Erkennung `EntityNet::onnx_is_towers`: Initializer
//! `towers.conv.pos`). Bauform: geteilte Basis = Verkettung aus Token-Rumpf (abgeflacht) und
//! Flach-Zweig, [36 d + flat_hidden]; darauf drei Leser: `fusion` + `policy_head`
//! (Policy-Turm), `value_fusion` + `value_head` (+ Margin-Puffer, A1-Rundenbloecke; Wert-Turm)
//! und `points_head` DIREKT auf der Verkettung. Kein `opp_points`, kein Mondkopf (ein Tuerme-
//! ONNX mit `towers.opp_points_head.*` wird abgelehnt). Die Breiten der Wert-Fusion werden aus
//! den Tensorformen gelesen (`value_fusion.0` / `value_fusion.3`), nicht angenommen; BatchNorm
//! `value_fusion.1` wird wie `fusion.1` beim Laden eingefaltet (`linear_gemm_bn`). Graph-
//! Fakten ohne Namen (Attention-Skala, Margin-Bereichswerte) werden OHNE Knoten-Filter
//! gelesen: das ONNX traegt genau ein Netz, wie beim Einzelnetz. Laden
//! `EntityNet::load_towers`, gerechnet in `towers_forward`: Basis einmal, dann beide Fusionen.
//! Umgekehrt lehnt das Einzelnetz- und das Akteur/Kritiker-Laden ein Netz mit
//! `value_fusion.*` ab: es wuerde den Wert sonst still aus dem Policy-Turm lesen.
//!
//! g2-b45 (par.5c, Schalter `--towers-value-block`): der Wert-Turm kann einen eigenen obersten
//! Rumpf-Block samt Abschluss-Norm tragen (`towers.value_conv_block.*`,
//! `towers.value_conv_norm.*`, Kennung `mosaic.value_block` = "1" in `metadata_props`). Er liest
//! die Tokens VOR dem letzten Rumpf-Block; seine normierten Tokens ersetzen in der Eingabe der
//! Wert-Fusion den Token-Teil der Verkettung, der Flach-Teil bleibt geteilt
//! (`MosaicEntityTowersNet._base_and_value_input`). Policy, points und die Basis bleiben
//! unberuehrt. Initializer und Kennung muessen zusammen auftreten, sonst Ladefehler.
//!
//! ## Gesamtnetz mit Tiling-Modul (Arm D3, par.4i-h-5, 2026-12-16)
//!
//! `engine/py/tiling_module.py::CombinedTilingNet` (Export `export_onnx.py`, Eingang `state` in der
//! loeserfreien Breite, z.B. 828): Initializer `base.*` (Basisnetz, Breite +92), `tiling_module.body.{0,2,..}.*`
//! und `tiling_module.out.*` (ReLU-MLP), bei Zusatzkanaelen `extra_proj.weight/.bias` (der Export legt einen
//! Null-Bias an, damit torch ein Gemm mit benannten Initializern schreibt). Erkennung
//! `EntityNet::onnx_is_tiling_module` (`base.conv.pos` UND `tiling_module.out.weight`), Laden
//! `EntityNet::load_tiling_module`. `forward`: Modul auf dem Engine-Eingang, dessen 92 Werte an
//! `features::SOLVER_INPUT_INDICES` in den Basisnetz-Vektor (die EINZIGE Indexliste in Rust), die uebrigen
//! Werte in Reihenfolge an die anderen Stellen, danach der unveraenderte Bestandspfad (Eingangsumrechnung,
//! Margin-Kopf, Rundenbloecke lesen den zusammengesetzten Vektor wie bei einem Netz mit Loeser-Eingaengen).
//! Zusatzkanaele: im Graphen `BN(flat_branch.0(x) + extra_proj(e))`; mit eingefalteter BN sind das k weitere
//! Eingangsspalten von `flat0` mit Gewicht `s * E` und Bias-Zuschlag `s * eb` (`linear_gemm_bn_ext`), die
//! Zusatzwerte stehen HINTER dem Basisvektor und werden nicht umgerechnet. Ohne Modul (`tiling = None`)
//! aendert sich nichts (Bestand bitgleich). INT32/INT64-Initializer (Gather-Indizes der Einsetzung) werden beim
//! Lesen uebersprungen; die Einsetzstellen kommen aus `features.rs`, die Selbstpruefung gegen tract beim Laden
//! (`net.rs::build_entity_native`) faengt eine Abweichung der Indexliste.
//!
//! ## Rechenweg (je Stichprobe; Batch = Zeilen nebeneinander)
//!
//! 1. Planes [C,6,6] -> 36 Tokens mit C Merkmalen (Token t, Merkmal c =
//!    planes[c*36 + t]), Einbettung C -> d plus Positions-Einbettung.
//! 2. `L` Pre-LN-Bloecke: x += Attn(LN1(x)); x += FFN(LN2(x)), FFN d -> 2d -> d mit ReLU.
//!    Attention mit `H` Koepfen, dk = d/H, Skala dk^-0.5 (aus dem Graphen gelesen).
//! 3. Abschluss-LN, abgeflacht Token-major ([36*d], wie `flatten(1)` in torch).
//! 4. Flach-Zweig flat_in -> 512 (BN eingefaltet) ReLU; flat_in ist die Flach-Breite
//!    des Modells (`net.rs::build_entity_native` reicht sie aus dem ONNX-Eingang,
//!    `EntityNet::load` prueft sie gegen `flat_branch.0`; Bestand 888, mit Ast C 918,
//!    mit offener Rundenabrechnung je +2, `margin_booked.rs`);
//!    Fusion [36d + 512] -> 512
//!    (BN eingefaltet) ReLU -> 512 ReLU; Koepfe policy / value / points / opp_points.
//! 5. Wertkopf: WDL (2 Logits), tanh (1) oder Margin-Verteilung (Ast M, K Bereiche,
//!    Stufe M2 2026-12-02): `value` = 2 V - 1 mit V = P(x > 0) bzw. 0,5 + E[u] nach dem
//!    im ONNX eingebackenen Blattwert, x = k + m_now (Rest-Kopf) mit m_now aus dem
//!    Flachvektor; A1-Rundenbloecke: Runde r = 1..4 liest Block r, sonst der
//!    Hauptausgang (`Mosaic2DNet._margin_value` / `margin_leaf_logits`). Bereichswerte,
//!    Rest/End und Blattwert liest `MarginHead::from_weights` aus den gefalteten
//!    Puffern des Graphen; A2 ("feed") wird abgelehnt.
//!    g2-b51 (par.5e): parametrischer Hauptausgang, `value_head.2` gibt 2 (logistic) bzw.
//!    3 (logistic2) Parameter aus, die K Logits rechnet `parametric_margin_logits` wie
//!    `ParametricMarginLogits` in entity_towers_net.py. Erkennung `value_head_form`
//!    (Metadaten `mosaic.value_head_param`, sonst Graph); alles dahinter unveraendert.
//!    par.10 (PREREG_entity_shared_base_towers.md, g2-b55/g2-b56): dasselbe fuer die
//!    A1-Rundenbloecke, `margin_round_heads.<r>.2` gibt 2 bzw. 3 Parameter aus, die K
//!    Logits rechnet dieselbe Funktion. Erkennung `round_block_form` (Metadaten
//!    `mosaic.round_block_param`, sonst Ausgangsbreite); Haupt- und Blockform unabhaengig.
//!
//! LayerNorm-eps ist 1e-5 (nn.LayerNorm-Default; im g1-ONNX als Konstante
//! 9.9999997e-06 je Norm, geprueft 2026-11-30). BatchNorm-eps aus dem Attribut.
//!
//! ## Kernels
//!
//! Lineare Schichten mit beim Laden vorgepackten Gewichten (Paneele zu 16
//! Ausgaengen, [K][16] zusammenhaengend), AVX2+FMA zur Laufzeit erkannt
//! (`is_x86_feature_detected!`), sonst skalarer Rueckfall. Die Gewichte
//! werden damit je Aufruf genau einmal sequentiell gelesen; bei Batch 1 ist
//! das der dominierende Speicherstrom (rund 2,2 Mio. Gewichte im Kopfteil).
//! Kein Bitgleichheits-Anspruch gegenueber tract (andere Summationsreihenfolge,
//! BN eingefaltet, eigene exp-Naeherung in der Attention-Softmax).

use std::collections::HashMap;

use tract_onnx::prelude::Framework;

/// Breite eines Gewichts-Paneels (zwei AVX-Register).
const PANEL: usize = 16;
/// LayerNorm-eps (siehe Modulkopf).
const LN_EPS: f32 = 1e-5;
/// Zellen des 6x6-Rasters = Tokens.
const TOKENS: usize = 36;

// Ast M (PREREG_entity_value_target.md par.4j, Stufe M2): Konstanten des Margin-Kopfs,
// gespiegelt aus config.py (FLAT_EGO_SCORE_INDEX, FLAT_OPP_SCORE_INDEX, FLAT_SCORE_SCALE,
// FLAT_ROUND_INDEX, FLAT_ROUND_SCALE, MARGIN_UTILITY_K, MARGIN_ROUND_BLOCKS). Im ONNX
// stehen sie als Graph-Konstanten; eine Abweichung faellt in der Lade-Selbstpruefung
// gegen tract auf (net.rs `build_entity_native`), nicht still.
/// Stelle des angezeigten Ego-Punktestands im Flachvektor (`score / 100`).
const MARGIN_FLAT_EGO_SCORE_INDEX: usize = 88;
/// Stelle des angezeigten Gegner-Punktestands im Flachvektor.
const MARGIN_FLAT_OPP_SCORE_INDEX: usize = 88 + 52;
/// Skala des Punktestands im Flachvektor.
const MARGIN_FLAT_SCORE_SCALE: f32 = 100.0;
/// Stelle der Runde im Flachvektor (`round_number / 6`).
const MARGIN_FLAT_ROUND_INDEX: usize = 0;
/// Skala der Runde im Flachvektor.
const MARGIN_FLAT_ROUND_SCALE: f32 = 6.0;
/// Steigung der Margin-Utility u(x) = sigmoid(k x) - 0,5 (par.4j, k = 0,25).
const MARGIN_UTILITY_K: f32 = 0.25;
/// Zahl der Rundenbloecke (A1: R1..R4, R5 liest den Hauptausgang).
const MARGIN_ROUND_BLOCKS: usize = 4;

// g2-b51 (PREREG_entity_shared_base_towers.md par.5e): parametrischer Wertkopf. Konstanten
// gespiegelt aus engine/py/entity_towers_net.py (PARAM_SCALE_MIN, PARAM_MASS_MIN); im ONNX
// stehen sie als Graph-Konstanten, eine Abweichung faellt in der Lade-Selbstpruefung gegen
// tract auf (net.rs `build_entity_native`), nicht still.
/// Untergrenze der Skala in Punkten: s = softplus(roh) + PARAM_SCALE_MIN.
const PARAM_SCALE_MIN: f32 = 0.1;
/// Untergrenze der Bereichsmasse vor dem Logarithmus (`clamp(min=...)`, im Graphen `Clip`).
const PARAM_MASS_MIN: f32 = 1e-30;
/// Schwelle der torch-Softplus (`F.softplus`, beta 1, threshold 20): darueber Identitaet.
const SOFTPLUS_THRESHOLD: f32 = 20.0;
/// Kennung der Kopfform in `ModelProto.metadata_props` (tools/export_towers_onnx.py schreibt
/// sie nur fuer den parametrischen Kopf; Bestands-ONNX tragen keinen Eintrag).
pub const VALUE_HEAD_PARAM_META_KEY: &str = "mosaic.value_head_param";
/// par.10: Kennung der Form der A1-Rundenbloecke in `metadata_props` (tools/export_towers_onnx.py
/// schreibt sie nur bei parametrischen Bloecken; erlaubt auch "free").
pub const ROUND_BLOCK_PARAM_META_KEY: &str = "mosaic.round_block_param";
/// g2-b45 (par.5c): Kennung des eigenen Rumpf-Blocks des Wert-Turms in `metadata_props`
/// (tools/export_towers_onnx.py `write_value_block_metadata`, nur bei Netzen mit Block; einziger
/// erlaubter Wert `VALUE_BLOCK_META_VALUE`).
pub const VALUE_BLOCK_META_KEY: &str = "mosaic.value_block";
/// Einziger erlaubter Wert von `VALUE_BLOCK_META_KEY`.
pub const VALUE_BLOCK_META_VALUE: &str = "1";
/// Initializer-Namen (nach dem Praefix) des Wert-Blocks und seiner Abschluss-Norm
/// (`MosaicEntityTowersNet.value_conv_block` / `.value_conv_norm`).
const VALUE_BLOCK_NAME: &str = "value_conv_block";
const VALUE_BLOCK_NORM_NAME: &str = "value_conv_norm";

/// Aktivierung direkt im Linear-Kernel.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Act {
    None,
    Relu,
}

/// Lineare Schicht y = x W + b mit vorgepackten Gewichten.
#[derive(Clone, Debug)]
struct Linear {
    k: usize,
    n_out: usize,
    n_panels: usize,
    /// [n_panels][k][PANEL], Spalten jenseits n_out mit 0 gefuellt.
    packed: Vec<f32>,
    /// [n_panels * PANEL], Rest 0.
    bias: Vec<f32>,
}

impl Linear {
    /// `w_in_out`: Zeilenweise [k][n_out] (Layout eines ONNX-MatMul-Gewichts).
    fn from_in_out(w_in_out: &[f32], k: usize, n_out: usize, bias: &[f32]) -> Linear {
        assert_eq!(w_in_out.len(), k * n_out);
        assert_eq!(bias.len(), n_out);
        let n_panels = n_out.div_ceil(PANEL);
        let mut packed = vec![0.0f32; n_panels * k * PANEL];
        for p in 0..n_panels {
            for i in 0..k {
                for c in 0..PANEL {
                    let o = p * PANEL + c;
                    if o < n_out {
                        packed[(p * k + i) * PANEL + c] = w_in_out[i * n_out + o];
                    }
                }
            }
        }
        let mut b = vec![0.0f32; n_panels * PANEL];
        b[..n_out].copy_from_slice(bias);
        Linear { k, n_out, n_panels, packed, bias: b }
    }

    /// `w_out_in`: torch-Layout [n_out][k] (ONNX-Gemm mit transB=1).
    fn from_out_in(w_out_in: &[f32], n_out: usize, k: usize, bias: &[f32]) -> Linear {
        assert_eq!(w_out_in.len(), k * n_out);
        let mut t = vec![0.0f32; k * n_out];
        for o in 0..n_out {
            for i in 0..k {
                t[i * n_out + o] = w_out_in[o * k + i];
            }
        }
        Linear::from_in_out(&t, k, n_out, bias)
    }

    /// y[m][n_out] = act(x[m][k] W + b). `x` zeilenweise mit Schrittweite k.
    fn forward(&self, x: &[f32], m: usize, y: &mut [f32], act: Act) {
        debug_assert!(x.len() >= m * self.k);
        debug_assert!(y.len() >= m * self.n_out);
        #[cfg(target_arch = "x86_64")]
        {
            if avx2_available() {
                // SAFETY: AVX2 und FMA sind zur Laufzeit nachgewiesen.
                unsafe { avx2::linear_forward(self, x, m, y, act) };
                return;
            }
        }
        self.forward_scalar(x, m, y, act);
    }

    fn forward_scalar(&self, x: &[f32], m: usize, y: &mut [f32], act: Act) {
        let mut acc = [0.0f32; PANEL];
        for r in 0..m {
            let xr = &x[r * self.k..(r + 1) * self.k];
            for p in 0..self.n_panels {
                acc.copy_from_slice(&self.bias[p * PANEL..(p + 1) * PANEL]);
                let base = p * self.k * PANEL;
                for (i, &xv) in xr.iter().enumerate() {
                    let w = &self.packed[base + i * PANEL..base + (i + 1) * PANEL];
                    for c in 0..PANEL {
                        acc[c] += xv * w[c];
                    }
                }
                for c in 0..PANEL {
                    let o = p * PANEL + c;
                    if o < self.n_out {
                        let v = acc[c];
                        y[r * self.n_out + o] = if act == Act::Relu { v.max(0.0) } else { v };
                    }
                }
            }
        }
    }
}

#[cfg(target_arch = "x86_64")]
fn avx2_available() -> bool {
    use std::sync::OnceLock;
    static AVX2: OnceLock<bool> = OnceLock::new();
    *AVX2.get_or_init(|| {
        // Testhaken: MOSAIC_ENTITY_NATIVE_SCALAR=1 erzwingt den skalaren Pfad.
        if std::env::var("MOSAIC_ENTITY_NATIVE_SCALAR").map(|v| v.trim() == "1").unwrap_or(false) {
            return false;
        }
        is_x86_feature_detected!("avx2") && is_x86_feature_detected!("fma")
    })
}

#[cfg(target_arch = "x86_64")]
mod avx2 {
    use super::{Act, Linear, PANEL};
    use std::arch::x86_64::*;

    /// Kachel R Zeilen x P Paneele (je 2 Register), Akkumulatoren im Register.
    #[target_feature(enable = "avx2,fma")]
    #[inline]
    unsafe fn tile<const R: usize, const P: usize>(
        lin: &Linear,
        x: &[f32],
        r0: usize,
        p0: usize,
        y: &mut [f32],
        act: Act,
    ) {
        let k = lin.k;
        let mut acc = [[[_mm256_setzero_ps(); 2]; P]; R];
        for pi in 0..P {
            let b = lin.bias.as_ptr().add((p0 + pi) * PANEL);
            let b0 = _mm256_loadu_ps(b);
            let b1 = _mm256_loadu_ps(b.add(8));
            for row in acc.iter_mut() {
                row[pi][0] = b0;
                row[pi][1] = b1;
            }
        }
        let xp = x.as_ptr().add(r0 * k);
        let wp = lin.packed.as_ptr();
        for i in 0..k {
            let mut w = [[_mm256_setzero_ps(); 2]; P];
            for (pi, wv) in w.iter_mut().enumerate() {
                let q = wp.add(((p0 + pi) * k + i) * PANEL);
                wv[0] = _mm256_loadu_ps(q);
                wv[1] = _mm256_loadu_ps(q.add(8));
            }
            for (r, row) in acc.iter_mut().enumerate() {
                let xv = _mm256_set1_ps(*xp.add(r * k + i));
                for pi in 0..P {
                    row[pi][0] = _mm256_fmadd_ps(xv, w[pi][0], row[pi][0]);
                    row[pi][1] = _mm256_fmadd_ps(xv, w[pi][1], row[pi][1]);
                }
            }
        }
        let zero = _mm256_setzero_ps();
        let n_out = lin.n_out;
        for (r, row) in acc.iter().enumerate() {
            for (pi, a) in row.iter().enumerate() {
                let mut buf = [0.0f32; PANEL];
                let (mut a0, mut a1) = (a[0], a[1]);
                if act == Act::Relu {
                    a0 = _mm256_max_ps(a0, zero);
                    a1 = _mm256_max_ps(a1, zero);
                }
                let col0 = (p0 + pi) * PANEL;
                let dst = y.as_mut_ptr().add((r0 + r) * n_out + col0);
                if col0 + PANEL <= n_out {
                    _mm256_storeu_ps(dst, a0);
                    _mm256_storeu_ps(dst.add(8), a1);
                } else {
                    _mm256_storeu_ps(buf.as_mut_ptr(), a0);
                    _mm256_storeu_ps(buf.as_mut_ptr().add(8), a1);
                    let valid = n_out - col0;
                    std::ptr::copy_nonoverlapping(buf.as_ptr(), dst, valid);
                }
            }
        }
    }

    #[target_feature(enable = "avx2,fma")]
    pub(super) unsafe fn linear_forward(lin: &Linear, x: &[f32], m: usize, y: &mut [f32], act: Act) {
        assert!(x.len() >= m * lin.k && y.len() >= m * lin.n_out);
        let np = lin.n_panels;
        let mut r = 0;
        // Bloecke zu 4 Zeilen: 4 x 1 Paneel (8 Akkumulatoren).
        while r + 4 <= m {
            for p in 0..np {
                tile::<4, 1>(lin, x, r, p, y, act);
            }
            r += 4;
        }
        // Restzeilen einzeln: 1 Zeile x 4 Paneele (8 Akkumulatoren), damit auch
        // Batch 1 genug unabhaengige FMA-Ketten hat.
        while r < m {
            let mut p = 0;
            while p + 4 <= np {
                tile::<1, 4>(lin, x, r, p, y, act);
                p += 4;
            }
            while p + 2 <= np {
                tile::<1, 2>(lin, x, r, p, y, act);
                p += 2;
            }
            while p < np {
                tile::<1, 1>(lin, x, r, p, y, act);
                p += 1;
            }
            r += 1;
        }
    }

    /// exp(x) fuer 8 Werte (Cephes-Polynom wie avx_mathfun), relativer Fehler
    /// im Bereich der Softmax (x <= 0) unter 2e-7.
    #[target_feature(enable = "avx2,fma")]
    #[inline]
    unsafe fn exp256(x: __m256) -> __m256 {
        let x = _mm256_min_ps(x, _mm256_set1_ps(88.376_26));
        let x = _mm256_max_ps(x, _mm256_set1_ps(-88.376_26));
        let fx = _mm256_fmadd_ps(x, _mm256_set1_ps(std::f32::consts::LOG2_E), _mm256_set1_ps(0.5));
        let fx = _mm256_floor_ps(fx);
        let x = _mm256_fnmadd_ps(fx, _mm256_set1_ps(0.693_359_4), x);
        let x = _mm256_fnmadd_ps(fx, _mm256_set1_ps(-2.121_944_4e-4), x);
        let z = _mm256_mul_ps(x, x);
        let mut y = _mm256_set1_ps(1.987_569_1e-4);
        y = _mm256_fmadd_ps(y, x, _mm256_set1_ps(1.398_199_9e-3));
        y = _mm256_fmadd_ps(y, x, _mm256_set1_ps(8.333_452e-3));
        y = _mm256_fmadd_ps(y, x, _mm256_set1_ps(4.166_579_6e-2));
        y = _mm256_fmadd_ps(y, x, _mm256_set1_ps(1.666_666_5e-1));
        y = _mm256_fmadd_ps(y, x, _mm256_set1_ps(0.5));
        y = _mm256_fmadd_ps(y, z, x);
        y = _mm256_add_ps(y, _mm256_set1_ps(1.0));
        let emm0 = _mm256_cvttps_epi32(fx);
        let emm0 = _mm256_add_epi32(emm0, _mm256_set1_epi32(0x7f));
        let emm0 = _mm256_slli_epi32(emm0, 23);
        _mm256_mul_ps(y, _mm256_castsi256_ps(emm0))
    }

    /// Ein Attention-Kopf fuer eine Stichprobe. `qkv`: [36][3d], `o`: [36][d],
    /// Spalten `h*dk .. h*dk+dk` werden geschrieben. dk <= 16 vorausgesetzt.
    #[target_feature(enable = "avx2,fma")]
    pub(super) unsafe fn attention_head(qkv: &[f32], d: usize, h: usize, dk: usize, scale: f32, o: &mut [f32]) {
        const T: usize = super::TOKENS;
        const TP: usize = 40; // 36 auf 5 Register aufgefuellt
        assert!(dk <= 16 && qkv.len() >= T * 3 * d && o.len() >= T * d);
        let stride = 3 * d;
        // K transponiert [dk][40], V [36][16], jeweils mit Nullen aufgefuellt.
        let mut kt = [0.0f32; 16 * TP];
        let mut vv = [0.0f32; T * 16];
        for j in 0..T {
            let row = &qkv[j * stride..(j + 1) * stride];
            for c in 0..dk {
                kt[c * TP + j] = row[d + h * dk + c];
                vv[j * 16 + c] = row[2 * d + h * dk + c];
            }
        }
        let vscale = _mm256_set1_ps(scale);
        let neg_inf = _mm256_set1_ps(f32::NEG_INFINITY);
        // Maske fuer das letzte Register (Spalten 32..39, gueltig 32..35).
        let last_mask = _mm256_castsi256_ps(_mm256_setr_epi32(-1, -1, -1, -1, 0, 0, 0, 0));
        let mut p = [0.0f32; TP];
        for i in 0..T {
            let q = &qkv[i * stride + h * dk..i * stride + h * dk + dk];
            let mut s = [_mm256_setzero_ps(); 5];
            for c in 0..dk {
                let qv = _mm256_set1_ps(q[c]);
                let kr = kt.as_ptr().add(c * TP);
                for (v, sv) in s.iter_mut().enumerate() {
                    *sv = _mm256_fmadd_ps(qv, _mm256_loadu_ps(kr.add(v * 8)), *sv);
                }
            }
            for sv in s.iter_mut() {
                *sv = _mm256_mul_ps(*sv, vscale);
            }
            s[4] = _mm256_blendv_ps(neg_inf, s[4], last_mask);
            // Maximum
            let mut mx = _mm256_max_ps(_mm256_max_ps(s[0], s[1]), _mm256_max_ps(s[2], s[3]));
            mx = _mm256_max_ps(mx, s[4]);
            let mut mbuf = [0.0f32; 8];
            _mm256_storeu_ps(mbuf.as_mut_ptr(), mx);
            let m = mbuf.iter().cloned().fold(f32::NEG_INFINITY, f32::max);
            let vm = _mm256_set1_ps(m);
            let mut sum = _mm256_setzero_ps();
            for (v, sv) in s.iter().enumerate() {
                let mut e = exp256(_mm256_sub_ps(*sv, vm));
                if v == 4 {
                    e = _mm256_and_ps(e, last_mask);
                }
                sum = _mm256_add_ps(sum, e);
                _mm256_storeu_ps(p.as_mut_ptr().add(v * 8), e);
            }
            let mut sbuf = [0.0f32; 8];
            _mm256_storeu_ps(sbuf.as_mut_ptr(), sum);
            let total: f32 = sbuf.iter().sum();
            let inv = _mm256_set1_ps(1.0 / total);
            let mut a0 = _mm256_setzero_ps();
            let mut a1 = _mm256_setzero_ps();
            for (j, &pj) in p.iter().take(T).enumerate() {
                let pv = _mm256_set1_ps(pj);
                let vr = vv.as_ptr().add(j * 16);
                a0 = _mm256_fmadd_ps(pv, _mm256_loadu_ps(vr), a0);
                a1 = _mm256_fmadd_ps(pv, _mm256_loadu_ps(vr.add(8)), a1);
            }
            a0 = _mm256_mul_ps(a0, inv);
            a1 = _mm256_mul_ps(a1, inv);
            let mut obuf = [0.0f32; 16];
            _mm256_storeu_ps(obuf.as_mut_ptr(), a0);
            _mm256_storeu_ps(obuf.as_mut_ptr().add(8), a1);
            o[i * d + h * dk..i * d + h * dk + dk].copy_from_slice(&obuf[..dk]);
        }
    }

    #[cfg(test)]
    pub(super) fn exp256_for_test(x: [f32; 8]) -> [f32; 8] {
        let mut out = [0.0f32; 8];
        // SAFETY: nur aufgerufen, wenn der Test AVX2 nachgewiesen hat.
        unsafe {
            #[target_feature(enable = "avx2,fma")]
            unsafe fn inner(x: &[f32; 8], out: &mut [f32; 8]) {
                _mm256_storeu_ps(out.as_mut_ptr(), exp256(_mm256_loadu_ps(x.as_ptr())));
            }
            inner(&x, &mut out);
        }
        out
    }
}

/// Skalare Referenz eines Attention-Kopfs (Rueckfall und Testreferenz).
fn attention_head_scalar(qkv: &[f32], d: usize, h: usize, dk: usize, scale: f32, o: &mut [f32]) {
    let stride = 3 * d;
    let mut s = [0.0f32; TOKENS];
    for i in 0..TOKENS {
        let q = &qkv[i * stride + h * dk..i * stride + h * dk + dk];
        let mut m = f32::NEG_INFINITY;
        for (j, sj) in s.iter_mut().enumerate() {
            let k = &qkv[j * stride + d + h * dk..j * stride + d + h * dk + dk];
            let mut acc = 0.0f32;
            for c in 0..dk {
                acc += q[c] * k[c];
            }
            *sj = acc * scale;
            m = m.max(*sj);
        }
        let mut total = 0.0f32;
        for sj in s.iter_mut() {
            *sj = (*sj - m).exp();
            total += *sj;
        }
        let out = &mut o[i * d + h * dk..i * d + h * dk + dk];
        out.iter_mut().for_each(|v| *v = 0.0);
        for (j, &pj) in s.iter().enumerate() {
            let v = &qkv[j * stride + 2 * d + h * dk..j * stride + 2 * d + h * dk + dk];
            for c in 0..dk {
                out[c] += pj * v[c];
            }
        }
        let inv = 1.0 / total;
        out.iter_mut().for_each(|v| *v *= inv);
    }
}

fn attention_head(qkv: &[f32], d: usize, h: usize, dk: usize, scale: f32, o: &mut [f32]) {
    #[cfg(target_arch = "x86_64")]
    {
        if dk <= 16 && avx2_available() {
            // SAFETY: AVX2 und FMA sind zur Laufzeit nachgewiesen.
            unsafe { avx2::attention_head(qkv, d, h, dk, scale, o) };
            return;
        }
    }
    attention_head_scalar(qkv, d, h, dk, scale, o);
}

/// LayerNorm je Zeile (Breite d), wie der ONNX-Graph: (x - mean) / sqrt(var + eps) * g + b.
fn layer_norm(x: &[f32], rows: usize, d: usize, g: &[f32], b: &[f32], out: &mut [f32]) {
    let inv_d = 1.0 / d as f32;
    for r in 0..rows {
        let xr = &x[r * d..(r + 1) * d];
        let mean = xr.iter().sum::<f32>() * inv_d;
        let var = xr.iter().map(|v| (v - mean) * (v - mean)).sum::<f32>() * inv_d;
        let inv = 1.0 / (var + LN_EPS).sqrt();
        let o = &mut out[r * d..(r + 1) * d];
        for c in 0..d {
            o[c] = (xr[c] - mean) * inv * g[c] + b[c];
        }
    }
}

/// Fusion [n][k] -> f0 (BN eingefaltet) ReLU -> f3 ReLU, wie die Fusionsschritte in
/// `EntityNet::shared_features`. Nur vom Zwei-Tuerme-Weg benutzt (`towers_forward`).
fn fusion_forward(f0: &Linear, f3: &Linear, x: &[f32], n: usize) -> Vec<f32> {
    let mut h1 = vec![0.0f32; n * f0.n_out];
    f0.forward(x, n, &mut h1, Act::Relu);
    let mut out = vec![0.0f32; n * f3.n_out];
    f3.forward(&h1, n, &mut out, Act::Relu);
    out
}

/// Ein Pre-LN-Block.
#[derive(Clone, Debug)]
struct Block {
    ln1_g: Vec<f32>,
    ln1_b: Vec<f32>,
    qkv: Linear,
    out: Linear,
    ln2_g: Vec<f32>,
    ln2_b: Vec<f32>,
    ffn1: Linear,
    ffn2: Linear,
}

/// Kopf mit verdeckter Schicht: y = W2 relu(W1 x + b1) + b2.
#[derive(Clone, Debug)]
struct Head2 {
    l1: Linear,
    l2: Linear,
}

/// Wie der Wert-Ausgang `value` aus dem Wertkopf entsteht.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum ValueKind {
    /// Zwei WDL-Logits, value = 2 * softmax[1] - 1 (`Mosaic2DNet.forward`).
    Wdl,
    /// Ein Ausgang mit tanh.
    Tanh,
    /// Ast M: Margin-Verteilung ueber K ganze Punkte (`Mosaic2DNet._margin_value`),
    /// value = 2 V - 1 mit V nach dem im ONNX eingebackenen Blattwert.
    Margin,
}

/// Welcher Blattwert unter `value` ausgegeben wird (Puffer `margin_leaf_mode`,
/// neural_net.py `MARGIN_LEAF_MODES`; im ONNX als Bool-Bedingung des `Where` vor `value`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MarginLeaf {
    /// V = P(x > 0) + 0,5 P(x = 0).
    P,
    /// V = 0,5 + E[u(x)], u(x) = sigmoid(0,25 x) - 0,5.
    Eu,
}

/// Form des Margin-Hauptausgangs (g2-b51, par.5e). `Free` = Bestand: die letzte Schicht des
/// Wertkopfs gibt die K Logits direkt aus. Sonst gibt sie P Parameter aus, aus denen die K
/// Logits gerechnet werden (`parametric_margin_logits`, Spiegel von
/// `ParametricMarginLogits.forward` in engine/py/entity_towers_net.py).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ValueHeadForm {
    Free,
    /// P = 2: Lage mu, Skala s (symmetrische Logistik).
    Logistic,
    /// P = 3: Lage mu, Skala links, Skala rechts (zweiteilige Logistik).
    Logistic2,
}

impl ValueHeadForm {
    /// Zahl der Parameter je Zeile (`ParametricMarginLogits.n_params`); `None` bei `Free`.
    fn n_params(self) -> Option<usize> {
        match self {
            ValueHeadForm::Free => None,
            ValueHeadForm::Logistic => Some(2),
            ValueHeadForm::Logistic2 => Some(3),
        }
    }

    /// Name wie `VALUE_HEAD_PARAM_MODES` in entity_towers_net.py.
    pub fn as_str(self) -> &'static str {
        match self {
            ValueHeadForm::Free => "free",
            ValueHeadForm::Logistic => "logistic",
            ValueHeadForm::Logistic2 => "logistic2",
        }
    }

    /// Wert der Metadaten-Kennung -> Form; nur die zwei parametrischen Namen.
    fn from_meta(s: &str) -> Option<ValueHeadForm> {
        match s {
            "logistic" => Some(ValueHeadForm::Logistic),
            "logistic2" => Some(ValueHeadForm::Logistic2),
            _ => None,
        }
    }

    /// par.10: Wert der Kennung `mosaic.round_block_param` -> Form; dazu "free".
    fn from_block_meta(s: &str) -> Option<ValueHeadForm> {
        match s {
            "free" => Some(ValueHeadForm::Free),
            _ => ValueHeadForm::from_meta(s),
        }
    }
}

/// torch `F.softplus` (beta 1, threshold 20): x > 20 -> x, sonst ln(1 + e^x).
fn softplus_torch(x: f32) -> f32 {
    if x > SOFTPLUS_THRESHOLD {
        x
    } else {
        x.exp().ln_1p()
    }
}

/// Logistische Funktion 1 / (1 + e^-x); fuer grosse |x| endlich (0 bzw. 1).
fn sigmoid(x: f32) -> f32 {
    1.0 / (1.0 + (-x).exp())
}

/// g2-b51: Parameter einer Zeile -> K Logits, Rechnung wie `ParametricMarginLogits.forward`
/// (engine/py/entity_towers_net.py): logit_k = log(max(Masse_k, PARAM_MASS_MIN)), Masse ueber
/// [k - 0,5, k + 0,5] der (zweiteiligen) Logistik mit Lage mu = params[0] und Skalen
/// s = softplus(roh) + PARAM_SCALE_MIN (bei `Logistic` s_r = s_l). Unterster und oberster
/// Bereich offen. Links des Gipfels F(x) = a sigmoid((x - mu)/s_l), rechts 1 - F(x) =
/// b sigmoid(-(x - mu)/s_r), a = 2 s_l/(s_l + s_r), b = 2 s_r/(s_l + s_r). Gleiche
/// Fallunterscheidung und Operationsreihenfolge wie torch (f32).
fn parametric_margin_logits(params: &[f32], form: ValueHeadForm, k_values: &[f32], out: &mut [f32]) {
    let n_bins = k_values.len();
    debug_assert_eq!(out.len(), n_bins);
    debug_assert_eq!(Some(params.len()), form.n_params());
    let mu = params[0];
    let s_l = softplus_torch(params[1]) + PARAM_SCALE_MIN;
    let s_r = if form == ValueHeadForm::Logistic { s_l } else { softplus_torch(params[2]) + PARAM_SCALE_MIN };
    let tot = s_l + s_r;
    let (a, b) = (2.0 * s_l / tot, 2.0 * s_r / tot);
    for (i, (&k, o)) in k_values.iter().zip(out.iter_mut()).enumerate() {
        let (lo, hi) = (k - 0.5, k + 0.5);
        let (first, last) = (i == 0, i + 1 == n_bins);
        // F(lo) links des Gipfels, G(hi) = 1 - F(hi) rechts des Gipfels; offene Raender: 0.
        let f_lo_left = if first { 0.0 } else { a * sigmoid((lo - mu) / s_l) };
        let g_hi_right = if last { 0.0 } else { b * sigmoid(-(hi - mu) / s_r) };
        let mass = if hi <= mu {
            if last {
                1.0 - f_lo_left
            } else {
                a * sigmoid((hi - mu) / s_l) - f_lo_left
            }
        } else if lo >= mu {
            if first {
                1.0 - g_hi_right
            } else {
                b * sigmoid(-(lo - mu) / s_r) - g_hi_right
            }
        } else {
            1.0 - f_lo_left - g_hi_right
        };
        // torch `clamp(min=...)`; f32::max gibt bei NaN die Untergrenze (torch: NaN). NaN
        // entsteht hier nur aus NaN-Parametern, die schon die Lade-Selbstpruefung faengt.
        *o = mass.max(PARAM_MASS_MIN).ln();
    }
}

/// Margin-Kopf (Ast M), aus dem ONNX gelesen.
#[derive(Clone, Debug)]
struct MarginHead {
    /// Bereichswerte k (gefalteter Puffer `margin_k_range`, Form [1, K]).
    k_values: Vec<f32>,
    /// g2-b51: Form des Hauptausgangs (`Free` = Bestand, K Logits direkt).
    form: ValueHeadForm,
    /// par.10: Form der A1-Bloecke (`Free` = Bestand, K Logits direkt; sonst P Parameter je
    /// Block, tools/round_block_forms.py). Ohne Bloecke `Free`.
    block_form: ValueHeadForm,
    /// 1 = Rest-Kopf (x = m_now + k), 0 = Endmargin-Kopf (x = k); gefalteter Puffer
    /// `margin_residual`.
    residual: f32,
    leaf: MarginLeaf,
    /// A1 (par.4k): Bloecke R1..R4 (`margin_round_heads.<r>`); ein Blatt in Runde
    /// r = 1..4 liest Block r, sonst den Hauptausgang. `None` = keine Bloecke.
    round_blocks: Option<Vec<Head2>>,
    /// `true`, wenn der Graph die Ausgaenge `value_m1` UND `value_m2` traegt
    /// (`PREREG_entity_shared_base_towers.md` par.5d): dann rechnet
    /// `margin_forward` zusaetzlich E[x] und E[x^2] derselben Verteilung, die
    /// `value_p` liest. Der Schalter ist der Ausgangsname im ONNX, wie bei tract
    /// (`net::output_core_indices`); jedes Bestandsnetz hat `false` und rechnet
    /// bitgleich wie vorher.
    moments: bool,
}

/// Wertgroessen des Margin-Kopfs je Stichprobe (Namen wie die ONNX-Ausgaenge).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MarginValues {
    /// V_P der Logits, die `value` liest (A1: Block der Runde bzw. Hauptausgang).
    pub value_p: f32,
    /// V_EU = 0,5 + E[u] derselben Logits.
    pub value_eu: f32,
    /// V_P / V_EU des Hauptausgangs (`margin_logits`); ohne Bloecke gleich den obigen.
    pub value_p_main: f32,
    pub value_eu_main: f32,
    /// Gelesener Block (1..4) oder `None` = Hauptausgang.
    pub round_block: Option<u8>,
    /// (`value_m1`, `value_m2`) = (E[x], E[x^2]) derselben Logits wie `value_p`,
    /// x = k + m_now * r in Punkten aus Sicht des Ziehenden. Nur gesetzt, wenn
    /// der Graph beide Ausgaenge traegt (`MarginHead::moments`).
    pub moments: Option<(f32, f32)>,
}

/// Ausgaenge einer Stichprobe (Vertrag wie `net.rs`: moon/ownership fehlen).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EntityOutput {
    pub policy: Vec<f32>,
    pub value: f32,
    pub points: f32,
    /// `None`, wenn das Netz keinen `opp_points`-Kopf hat.
    pub opp_points: Option<f32>,
    /// Nur beim Margin-Kopf (Ast M) gesetzt.
    pub margin: Option<MarginValues>,
}

/// Geladenes Entity-Netz fuer den nativen Vorwaertslauf.
#[derive(Clone, Debug)]
pub struct EntityNet {
    channels: usize,
    d: usize,
    heads: usize,
    dk: usize,
    scale: f32,
    flat_in: usize,
    embed: Linear,
    pos: Vec<f32>,
    blocks: Vec<Block>,
    norm_g: Vec<f32>,
    norm_b: Vec<f32>,
    flat0: Linear,
    fusion0: Linear,
    fusion3: Linear,
    policy: Vec<Linear>,
    value: Head2,
    value_kind: ValueKind,
    /// Nur bei `ValueKind::Margin` gesetzt.
    margin: Option<MarginHead>,
    points: Head2,
    opp_points: Option<Head2>,
    /// Eingangsfassung (g2-b13, `input_rescale.rs`): bei `v1` rechnet
    /// `forward` Kanal 77/78 und die Buchungsspalten um wie der Graph; m_now
    /// bleibt roh.
    input_scaling: crate::input_rescale::InputScaling,
    /// Akteur/Kritiker-ONNX (g2-b30, `tools/export_actor_critic_onnx.py`): der Akteur,
    /// geladen mit `HeadSet::PolicyOnly`. `Some` -> `forward` nimmt die Policy von hier,
    /// alles andere von diesem (Kritiker-)Netz. Beim Einzelnetz `None`.
    policy_net: Option<Box<EntityNet>>,
    /// `true` nur beim Akteur innerhalb von `policy_net`: Wert-, Punkte- und
    /// Gegnerkoepfe sind Platzhalter (im ONNX weggeschnitten), `forward` ist verboten,
    /// gerechnet wird nur `policy_forward`.
    policy_only: bool,
    /// Zwei-Tuerme-ONNX (g2-b35, `tools/export_towers_onnx.py`): die Wert-Fusion. `Some` ->
    /// `forward` rechnet ueber `towers_forward` (Wert-Seite auf `value_fusion`, `points` auf
    /// der Verkettung). Beim Einzelnetz und beim Akteur/Kritiker `None`.
    value_tower: Option<ValueTower>,
    /// Arm D3: Tiling-Modul vor dem Basisnetz (Gesamtnetz, `load_tiling_module`). `Some` ->
    /// `forward` rechnet erst das Modul auf dem loeserfreien Flachvektor und setzt dessen 92 Werte
    /// an die Loeser-Stellen; `flat_in` ist dann die Breite des BASISNETZES (mit Loeser-Werten),
    /// nicht die des Engine-Eingangs. Sonst `None` und alles wie zuvor.
    tiling: Option<TilingModuleNet>,
    /// Schritt B (par.4i-h-8): Reihen-Info auf dem Zell-Token. `true` -> `channels` zaehlt die Eingabe-Kanaele
    /// der Planes (ohne die 16), `embed` hat `channels + 16` Eingaenge, `forward` haengt die Kanaele an
    /// (`entity_row_info.rs`).
    row_info: bool,
}

/// Tiling-Modul des Gesamtnetzes (Arm D3), `engine/py/tiling_module.py::TilingModule`: ReLU-MLP
/// ohne BatchNorm, loeserfreier Flachvektor -> 92 (+ k) Werte. Die 92 Werte gehen an
/// `features::SOLVER_INPUT_INDICES` des Basisnetz-Eingangs; die k Zusatzwerte laufen ueber
/// `extra_proj` additiv auf die Ausgabe von `flat_branch.0` VOR der BatchNorm. Weil die BN beim
/// Laden eingefaltet ist, steht die Addition im nativen Pfad als k zusaetzliche Eingangsspalten von
/// `flat0` (Gewicht `s_c * E[c][j]` mit `s = gamma / sqrt(var + eps)`, Bias `+ s_c * b_c`): dieselbe
/// Summe `s * (W x + b + E e - mean) + beta`.
#[derive(Clone, Debug)]
struct TilingModuleNet {
    /// Breite des Engine-Eingangs (Flach-Breite OHNE Loeser-Werte).
    in_width: usize,
    /// Verborgene Schichten, je mit ReLU.
    body: Vec<Linear>,
    /// Ausgabeschicht (ohne Aktivierung): 92 + `extra` Werte.
    out: Linear,
    /// Zahl der Zusatzkanaele k.
    extra: usize,
    /// Stellen des Basisnetz-Vektors, die KEINE Loeser-Werte sind, aufsteigend (`in_width` Stueck);
    /// die j-te davon bekommt den j-ten Wert des Engine-Eingangs.
    free_positions: Vec<usize>,
}

/// Breite des Basisnetz-Vektors (mit Loeser-Werten) zu einem Modul mit Eingangsbreite `module_in`
/// bei Engine-Eingang `flat_in`. Fehler, wenn beide nicht zusammenpassen oder die Loeser-Stellen
/// nicht in den Vektor passen.
fn tiling_model_width(module_in: usize, flat_in: usize) -> Result<usize, String> {
    if module_in != flat_in {
        return Err(format!("Modul-Eingang {module_in} statt Engine-Eingang {flat_in}"));
    }
    let full = flat_in + crate::features::SOLVER_INPUT_VALUES;
    let last = crate::features::SOLVER_INPUT_INDICES[crate::features::SOLVER_INPUT_VALUES - 1];
    if full <= last {
        return Err(format!("Basisbreite {full} zu schmal fuer die Loeser-Stellen (bis Index {last})"));
    }
    Ok(full)
}

impl TilingModuleNet {
    /// Liest `tiling_module.body.{0,2,..}` und `tiling_module.out` (torch: `Sequential` aus
    /// `Linear, ReLU`-Paaren, daher gerade Indizes). `flat_in` = Engine-Eingang.
    fn from_weights(w: &OnnxWeights, flat_in: usize) -> Result<TilingModuleNet, String> {
        let mut body: Vec<Linear> = Vec::new();
        loop {
            let name = format!("{TILING_MODULE_PREFIX}body.{}", 2 * body.len());
            if !w.named.contains_key(&format!("{name}.weight")) {
                break;
            }
            body.push(w.linear_gemm(&name)?);
        }
        let out = w.linear_gemm(&format!("{TILING_MODULE_PREFIX}out"))?;
        let mut prev = flat_in;
        for (i, l) in body.iter().enumerate() {
            if l.k != prev {
                return Err(format!("{TILING_MODULE_PREFIX}body.{}: Eingang {} statt {prev}", 2 * i, l.k));
            }
            prev = l.n_out;
        }
        if out.k != prev {
            return Err(format!("{TILING_MODULE_PREFIX}out: Eingang {} statt {prev}", out.k));
        }
        if out.n_out < crate::features::SOLVER_INPUT_VALUES {
            return Err(format!(
                "{TILING_MODULE_PREFIX}out: {} Ausgaenge, mindestens {} (Loeser-Werte)",
                out.n_out,
                crate::features::SOLVER_INPUT_VALUES
            ));
        }
        let extra = out.n_out - crate::features::SOLVER_INPUT_VALUES;
        let full = tiling_model_width(flat_in, flat_in)?;
        let free_positions: Vec<usize> =
            (0..full).filter(|i| !crate::features::SOLVER_INPUT_INDICES.contains(i)).collect();
        debug_assert_eq!(free_positions.len(), flat_in);
        Ok(TilingModuleNet { in_width: flat_in, body, out, extra, free_positions })
    }

    /// Zeilen [n][full + extra]: das Modul auf den Engine-Zeilen `flats` (je >= `in_width` Werte),
    /// dessen 92 Werte an den Loeser-Stellen eingesetzt, die uebrigen Werte in Reihenfolge an den
    /// anderen Stellen, hinten die k Zusatzwerte. Der Rest des Netzes liest diese Zeilen wie die
    /// eines Netzes mit Loeser-Eingaengen (Eingangsumrechnung, Margin-Kopf, Rundenbloecke).
    fn assemble_rows(&self, flats: &[&[f32]], full: usize) -> Vec<f32> {
        let n = flats.len();
        let iw = self.in_width;
        let mut cur = vec![0.0f32; n * iw];
        for (s, f) in flats.iter().enumerate() {
            assert!(f.len() >= iw, "Tiling-Modul: Flachzeile {} statt {iw} Werte", f.len());
            cur[s * iw..(s + 1) * iw].copy_from_slice(&f[..iw]);
        }
        for l in &self.body {
            let mut nxt = vec![0.0f32; n * l.n_out];
            l.forward(&cur, n, &mut nxt, Act::Relu);
            cur = nxt;
        }
        let on = self.out.n_out;
        let mut y = vec![0.0f32; n * on];
        self.out.forward(&cur, n, &mut y, Act::None);
        let stride = full + self.extra;
        let mut rows = vec![0.0f32; n * stride];
        for (s, f) in flats.iter().enumerate() {
            let row = &mut rows[s * stride..(s + 1) * stride];
            for (j, &i) in self.free_positions.iter().enumerate() {
                row[i] = f[j];
            }
            let ys = &y[s * on..(s + 1) * on];
            for (j, &i) in crate::features::SOLVER_INPUT_INDICES.iter().enumerate() {
                row[i] = ys[j];
            }
            row[full..].copy_from_slice(&ys[crate::features::SOLVER_INPUT_VALUES..]);
        }
        rows
    }
}

/// Wert-Fusion des Zwei-Tuerme-Netzes: [Basis] -> Linear+BN (eingefaltet) ReLU -> Linear ReLU,
/// Bauform wie `fusion` (`MosaicEntityTowersNet.value_fusion`), Breiten aus dem ONNX.
#[derive(Clone, Debug)]
struct ValueTower {
    fusion0: Linear,
    fusion3: Linear,
    /// g2-b45: eigener oberster Rumpf-Block des Wert-Turms; `None` = Bestand (die Wert-Fusion
    /// liest die Basis, bitgleich zum Stand vor dem Block).
    block: Option<ValueBlock>,
}

/// g2-b45 (par.5c): Rumpf-Block des Wert-Turms samt Abschluss-Norm (`value_conv_block`,
/// `value_conv_norm`). Liest die Tokens vor dem letzten Rumpf-Block.
#[derive(Clone, Debug)]
struct ValueBlock {
    block: Block,
    norm_g: Vec<f32>,
    norm_b: Vec<f32>,
}

/// Arbeitspuffer eines Block-Durchlaufs ueber `rows` Tokens (`EntityNet::block_forward`).
struct BlockScratch {
    z: Vec<f32>,
    qkv: Vec<f32>,
    att: Vec<f32>,
    tmp: Vec<f32>,
    hid: Vec<f32>,
}

impl BlockScratch {
    fn new(rows: usize, d: usize, ffn_hidden: usize) -> BlockScratch {
        BlockScratch {
            z: vec![0.0f32; rows * d],
            qkv: vec![0.0f32; rows * 3 * d],
            att: vec![0.0f32; rows * d],
            tmp: vec![0.0f32; rows * d],
            hid: vec![0.0f32; rows * ffn_hidden],
        }
    }
}

/// Welche Koepfe `EntityNet::from_weights` laedt.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum HeadSet {
    /// Einzelnetz: alle Koepfe (Bestand).
    All,
    /// Akteur im Akteur/Kritiker-ONNX: nur Rumpf und Policy. torch schneidet beim Export
    /// die toten Wertkoepfe des Akteurs weg (im g2-b30s1-ONNX kein Initializer
    /// `actor.value_head.*`, nur `actor.policy_head.*`; 2026-12-04 per grep).
    PolicyOnly,
    /// Kritiker im Akteur/Kritiker-ONNX: alle Koepfe ausser der Policy (dort ebenso
    /// weggeschnitten: kein `critic.policy_head.*`).
    NoPolicy,
    /// Zwei-Tuerme-Netz (g2-b35): alle Koepfe ausser `opp_points`, dazu `value_fusion`;
    /// Wert-Seite auf der Wert-Fusion, `points` auf der Verkettung (Modulkopf).
    Towers,
}

/// Initializer-Praefixe des Akteur/Kritiker-ONNX (Attributnamen in `ActorCriticNet`,
/// tools/export_actor_critic_onnx.py).
const ACTOR_PREFIX: &str = "actor.";
const CRITIC_PREFIX: &str = "critic.";
/// Initializer-Praefix des Zwei-Tuerme-ONNX (`EXPORT_PREFIX` in tools/export_towers_onnx.py,
/// Attribut der Huelle `TowersExportWrapper`).
const TOWERS_PREFIX: &str = "towers.";
/// Arm D3 (par.4i-h-5, `tools/export_onnx.py`/`engine/py/tiling_module.py`): Gesamtnetz =
/// `CombinedTilingNet` mit den Attributen `base` (Basisnetz), `tiling_module` (MLP) und, bei
/// Zusatzkanaelen, `extra_proj`. Initializer-Namen sind die Parameterpfade (wie beim Tuerme-Netz).
const TILING_BASE_PREFIX: &str = "base.";
const TILING_MODULE_PREFIX: &str = "tiling_module.";
const TILING_EXTRA_PREFIX: &str = "extra_proj";

impl Head2 {
    /// Leerer Kopf (0 -> 0) als Platzhalter fuer `HeadSet::PolicyOnly`; wird nie gerechnet.
    fn placeholder() -> Head2 {
        Head2 { l1: Linear::from_in_out(&[], 0, 0, &[]), l2: Linear::from_in_out(&[], 0, 0, &[]) }
    }
}

/// Rohgewicht aus dem ONNX: Form und Werte.
struct RawTensor {
    dims: Vec<usize>,
    data: Vec<f32>,
}

fn tensor_to_f32(t: &tract_onnx::pb::TensorProto) -> Result<Vec<f32>, String> {
    // ONNX TensorProto.DataType FLOAT = 1.
    if t.data_type != 1 {
        return Err(format!("Initializer {:?}: Datentyp {} statt FLOAT", t.name, t.data_type));
    }
    if !t.raw_data.is_empty() {
        if t.raw_data.len() % 4 != 0 {
            return Err(format!("Initializer {:?}: raw_data-Laenge {} nicht durch 4 teilbar", t.name, t.raw_data.len()));
        }
        Ok(t.raw_data.chunks_exact(4).map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]])).collect())
    } else {
        Ok(t.float_data.clone())
    }
}

/// ONNX TensorProto.DataType BOOL.
const ONNX_BOOL: i32 = 9;
/// ONNX TensorProto.DataType INT32 / INT64.
const ONNX_INT32: i32 = 6;
const ONNX_INT64: i32 = 7;

/// Bool-Initializer (nur skalare Bedingungen, z.B. der gefaltete Vergleich
/// `margin_leaf_mode == 0` des Margin-Kopfs).
fn tensor_to_bool(t: &tract_onnx::pb::TensorProto) -> Vec<bool> {
    if !t.raw_data.is_empty() {
        t.raw_data.iter().map(|&b| b != 0).collect()
    } else {
        t.int32_data.iter().map(|&v| v != 0).collect()
    }
}

/// Graph-Fakten des Margin-Kopfs (Ast M), beim Laden aus Knoten und gefalteten
/// Puffern gelesen. Bauform `Mosaic2DNet._margin_value` (neural_net.py), geprueft am
/// ONNX von mixsub4, rblocksleaf und marginend (2026-12-02):
/// `x = Add(k_init[1, K], Mul(Cast(m_now), r_init[]))`, `value = 2 Where(c_init, value_p,
/// value_eu) - 1`.
#[derive(Clone, Debug, Default)]
struct MarginGraph {
    /// (k-Werte, Faktor r) je gefundenem `Add`; alle muessen gleich sein.
    k_and_residual: Vec<(Vec<f32>, f32)>,
    /// Bedingung des `Where(c, value_p, value_eu)`: true = P, false = E[u].
    leaf_is_p: Option<bool>,
    /// Ausgangsnamen des Graphen.
    outputs: Vec<String>,
}

/// Liest Initializer und Knoten des ONNX und loest die Rollen der Gewichte auf.
struct OnnxWeights {
    named: HashMap<String, RawTensor>,
    /// Rolle "<praefix>.weight" -> Gewicht im Layout [in][out].
    in_out: HashMap<String, RawTensor>,
    bn_eps: HashMap<String, f32>,
    attn_scale: Option<f32>,
    margin_graph: MarginGraph,
    /// Eingangsfassung aus `metadata_props` (g2-b13).
    input_scaling: crate::input_rescale::InputScaling,
    /// g2-b51: Wert von `mosaic.value_head_param` aus `metadata_props`, `None` ohne Eintrag.
    value_head_param: Option<String>,
    /// par.10: Wert von `mosaic.round_block_param` aus `metadata_props`, `None` ohne Eintrag.
    round_block_param: Option<String>,
    /// g2-b45: Wert von `mosaic.value_block` aus `metadata_props`, `None` ohne Eintrag.
    value_block: Option<String>,
    /// Schritt B (par.4i-h-8): Wert von `mosaic.entity_row_info` aus `metadata_props`, `None` ohne Eintrag.
    row_info: Option<String>,
}

/// Knoten-Scope zu einem Initializer-Praefix: "" -> "" (kein Filter), "actor." ->
/// "/actor/". torch benennt die Knoten eines Untermoduls `/<attribut>/...`
/// (im g2-b30s1-ONNX gesehen: `/actor/conv/blocks.0/attn/Softmax`,
/// `/critic/Where`, `/critic/Add_3`; 2026-12-04, per grep auf die Datei).
fn node_scope(prefix: &str) -> String {
    if prefix.is_empty() {
        String::new()
    } else {
        format!("/{}/", prefix.trim_end_matches('.'))
    }
}

fn read_onnx_proto(path: &str) -> Result<tract_onnx::pb::ModelProto, String> {
    tract_onnx::onnx()
        .proto_model_for_path(path)
        .map_err(|e| format!("{path}: ONNX-Protobuf nicht lesbar: {e}"))
}

impl OnnxWeights {
    fn load(path: &str) -> Result<OnnxWeights, String> {
        let proto = read_onnx_proto(path)?;
        OnnxWeights::from_proto(&proto, path, "")
    }

    /// Wie `load`, aber aus einem schon gelesenen Protobuf und fuer die Gewichte unter
    /// `prefix` (Akteur/Kritiker-ONNX, `actor.` / `critic.`). Initializer-Namen tragen
    /// den Praefix selbst, die Rollen der MatMul-Gewichte und die BN-eps erben ihn ueber
    /// die benannten Bias-/BN-Initializer. Graph-Fakten OHNE Namen (Attention-Skala,
    /// Bereichswerte des Margin-Kopfs) werden bei nichtleerem Praefix nur aus Knoten im
    /// Scope `/<praefix>/` gelesen, sonst mischten sich Akteur und Kritiker. Bei
    /// `prefix == ""` laeuft exakt der Bestandsweg (kein Filter).
    fn from_proto(proto: &tract_onnx::pb::ModelProto, path: &str, prefix: &str) -> Result<OnnxWeights, String> {
        OnnxWeights::from_proto_with_scope(proto, path, &node_scope(prefix))
    }

    /// Rumpf von `from_proto` mit ausdruecklichem Knoten-Scope (`""` = kein Filter). Das
    /// Zwei-Tuerme-ONNX traegt nur ein Netz und liest ohne Filter, obwohl seine Initializer
    /// einen Praefix haben (`load_towers`).
    fn from_proto_with_scope(
        proto: &tract_onnx::pb::ModelProto,
        path: &str,
        scope: &str,
    ) -> Result<OnnxWeights, String> {
        let in_scope = |n: &tract_onnx::pb::NodeProto| scope.is_empty() || n.name.starts_with(scope);
        let graph = proto.graph.as_ref().ok_or_else(|| format!("{path}: ONNX ohne Graph"))?;
        let mut named: HashMap<String, RawTensor> = HashMap::new();
        // Bool-Initializer gibt es nur im Margin-Kopf (WDL-/tanh-Netze tragen keine;
        // fuer sie aendert sich nichts, jeder andere Nicht-FLOAT-Typ bleibt ein Fehler).
        let mut bools: HashMap<String, Vec<bool>> = HashMap::new();
        for t in &graph.initializer {
            if t.data_type == ONNX_BOOL {
                bools.insert(t.name.clone(), tensor_to_bool(t));
                continue;
            }
            // D3: der Gesamtnetz-Export traegt Indexlisten (INT32/INT64, `Gather` der Einsetzung) als
            // Initializer; sie sind keine Gewichte. Die Einsetzstellen kommen aus
            // `features::SOLVER_INPUT_INDICES`, nicht aus dem ONNX (die Selbstpruefung gegen tract
            // beim Laden faengt eine Abweichung).
            if t.data_type == ONNX_INT32 || t.data_type == ONNX_INT64 {
                continue;
            }
            let dims: Vec<usize> = t.dims.iter().map(|&d| d as usize).collect();
            let data = tensor_to_f32(t)?;
            if dims.iter().product::<usize>() != data.len() {
                return Err(format!("Initializer {:?}: Form {:?} passt nicht zu {} Werten", t.name, dims, data.len()));
            }
            named.insert(t.name.clone(), RawTensor { dims, data });
        }
        // Aliase: torch legt identische Initializer zusammen und gibt die
        // uebrigen Namen ueber `Identity`-Knoten aus (gesehen am untrainierten
        // Fixture `net_k7_nomoon.onnx`: LN- und BN-Parameter mit gleichen
        // Werten). Der Ausgangsname traegt dann den urspruenglichen Namen.
        for n in &graph.node {
            if n.op_type == "Identity" && n.input.len() == 1 && n.output.len() == 1 {
                if let Some(src) = named.get(&n.input[0]) {
                    let alias = RawTensor { dims: src.dims.clone(), data: src.data.clone() };
                    named.entry(n.output[0].clone()).or_insert(alias);
                }
            }
        }
        // Konstanten-Knoten (Skalare), fuer die Attention-Skala.
        let mut const_scalar: HashMap<String, f32> = HashMap::new();
        for n in &graph.node {
            if n.op_type == "Constant" {
                if let Some(a) = n.attribute.iter().find(|a| a.name == "value") {
                    if let Some(t) = a.t.as_ref() {
                        if let Ok(v) = tensor_to_f32(t) {
                            if v.len() == 1 {
                                if let Some(out) = n.output.first() {
                                    const_scalar.insert(out.clone(), v[0]);
                                }
                            }
                        }
                    }
                }
            }
        }
        let producer: HashMap<&str, &tract_onnx::pb::NodeProto> =
            graph.node.iter().flat_map(|n| n.output.iter().map(move |o| (o.as_str(), n))).collect();
        let mut in_out: HashMap<String, RawTensor> = HashMap::new();
        let mut bn_eps: HashMap<String, f32> = HashMap::new();
        let mut attn_scale: Option<f32> = None;
        for n in &graph.node {
            match n.op_type.as_str() {
                "MatMul" if n.input.len() == 2 && named.contains_key(&n.input[1]) => {
                    // Rolle ueber das nachfolgende Add mit benanntem Bias.
                    let out = &n.output[0];
                    let add = graph.node.iter().find(|m| m.op_type == "Add" && m.input.iter().any(|i| i == out));
                    let bias = add.and_then(|m| {
                        m.input.iter().find(|i| *i != out && i.ends_with(".bias") && named.contains_key(*i))
                    });
                    if let Some(bias) = bias {
                        let role = format!("{}.weight", bias.trim_end_matches(".bias"));
                        let w = &named[&n.input[1]];
                        in_out.insert(role, RawTensor { dims: w.dims.clone(), data: w.data.clone() });
                    }
                }
                "BatchNormalization" if n.input.len() == 5 => {
                    let eps = n.attribute.iter().find(|a| a.name == "epsilon").map(|a| a.f).unwrap_or(1e-5);
                    let prefix = n.input[1].trim_end_matches(".weight").to_string();
                    bn_eps.insert(prefix, eps);
                }
                "Softmax" if in_scope(n) => {
                    // Attention-Softmax: Eingang ist Mul(MatMul(q, k^T), Konstante).
                    if let Some(mul) = n.input.first().and_then(|i| producer.get(i.as_str())) {
                        if mul.op_type == "Mul" {
                            if let Some(s) = mul.input.iter().find_map(|i| const_scalar.get(i)) {
                                if let Some(prev) = attn_scale {
                                    if (prev - *s).abs() > 1e-7 {
                                        return Err(format!("uneinheitliche Attention-Skala {prev} / {s}"));
                                    }
                                }
                                attn_scale = Some(*s);
                            }
                        }
                    }
                }
                _ => {}
            }
        }
        // Margin-Kopf (Ast M): nur Lesen, Pruefung in `MarginHead::from_weights`.
        let mut margin_graph = MarginGraph {
            outputs: graph.output.iter().map(|o| o.name.clone()).collect(),
            ..Default::default()
        };
        for n in &graph.node {
            match n.op_type.as_str() {
                "Where" if n.input.len() == 3 && n.input[1] == "value_p" && n.input[2] == "value_eu" => {
                    if let Some(c) = bools.get(&n.input[0]) {
                        if c.len() == 1 {
                            margin_graph.leaf_is_p = Some(c[0]);
                        }
                    }
                }
                "Add" if n.input.len() == 2 && in_scope(n) => {
                    for (ki, other) in [(0usize, 1usize), (1, 0)] {
                        let Some(k) = named.get(&n.input[ki]) else { continue };
                        if k.dims.len() != 2 || k.dims[0] != 1 || k.dims[1] < 3 {
                            continue;
                        }
                        let Some(mul) = producer.get(n.input[other].as_str()) else { continue };
                        if mul.op_type != "Mul" {
                            continue;
                        }
                        let r = mul
                            .input
                            .iter()
                            .find_map(|i| named.get(i).filter(|t| t.data.len() == 1 && t.dims.is_empty()));
                        if let Some(r) = r {
                            margin_graph.k_and_residual.push((k.data.clone(), r.data[0]));
                        }
                    }
                }
                _ => {}
            }
        }
        // g2-b13: Eingangsfassung aus demselben Protobuf (`input_rescale.rs`).
        let input_scaling = crate::input_rescale::scaling_from_proto(proto).map_err(|e| format!("{path}: {e}"))?;
        // g2-b51: Kennung der Kopfform; doppelt = Ladefehler (wie `mosaic.input_rescale`).
        let mut value_head_param: Option<String> = None;
        for p in proto.metadata_props.iter().filter(|p| p.key == VALUE_HEAD_PARAM_META_KEY) {
            if value_head_param.is_some() {
                return Err(format!("{path}: {VALUE_HEAD_PARAM_META_KEY} doppelt in metadata_props"));
            }
            value_head_param = Some(p.value.clone());
        }
        // par.10: Kennung der Blockform; doppelt = Ladefehler.
        let mut round_block_param: Option<String> = None;
        for p in proto.metadata_props.iter().filter(|p| p.key == ROUND_BLOCK_PARAM_META_KEY) {
            if round_block_param.is_some() {
                return Err(format!("{path}: {ROUND_BLOCK_PARAM_META_KEY} doppelt in metadata_props"));
            }
            round_block_param = Some(p.value.clone());
        }
        // g2-b45: Kennung des Wert-Blocks; doppelt = Ladefehler.
        let mut value_block: Option<String> = None;
        for p in proto.metadata_props.iter().filter(|p| p.key == VALUE_BLOCK_META_KEY) {
            if value_block.is_some() {
                return Err(format!("{path}: {VALUE_BLOCK_META_KEY} doppelt in metadata_props"));
            }
            value_block = Some(p.value.clone());
        }
        // Schritt B: Kennung der Reihen-Info am Zell-Token; doppelt = Ladefehler.
        let mut row_info: Option<String> = None;
        for p in proto.metadata_props.iter().filter(|p| p.key == crate::entity_row_info::ROW_INFO_META_KEY) {
            if row_info.is_some() {
                return Err(format!("{path}: {} doppelt in metadata_props", crate::entity_row_info::ROW_INFO_META_KEY));
            }
            row_info = Some(p.value.clone());
        }
        Ok(OnnxWeights {
            named,
            in_out,
            bn_eps,
            attn_scale,
            margin_graph,
            input_scaling,
            value_head_param,
            round_block_param,
            value_block,
            row_info,
        })
    }

    fn vec(&self, name: &str, len: usize) -> Result<Vec<f32>, String> {
        let t = self.named.get(name).ok_or_else(|| format!("Initializer {name:?} fehlt"))?;
        if t.data.len() != len {
            return Err(format!("Initializer {name:?}: {} Werte statt {len}", t.data.len()));
        }
        Ok(t.data.clone())
    }

    /// Torch-Linear (Gemm, transB=1): Gewicht [out][in], Bias [out].
    fn gemm(&self, prefix: &str) -> Result<(usize, usize, Vec<f32>, Vec<f32>), String> {
        let w = self.named.get(&format!("{prefix}.weight")).ok_or_else(|| format!("{prefix}.weight fehlt"))?;
        if w.dims.len() != 2 {
            return Err(format!("{prefix}.weight: Rang {} statt 2", w.dims.len()));
        }
        let (n_out, k) = (w.dims[0], w.dims[1]);
        let b = self.vec(&format!("{prefix}.bias"), n_out)?;
        Ok((n_out, k, w.data.clone(), b))
    }

    fn linear_gemm(&self, prefix: &str) -> Result<Linear, String> {
        let (n_out, k, w, b) = self.gemm(prefix)?;
        Ok(Linear::from_out_in(&w, n_out, k, &b))
    }

    /// Gemm gefolgt von BatchNorm (eval), BN in Gewicht und Bias eingefaltet.
    fn linear_gemm_bn(&self, prefix: &str, bn: &str) -> Result<Linear, String> {
        self.linear_gemm_bn_ext(prefix, bn, None)
    }

    /// Wie `linear_gemm_bn`; mit `extra = Some(name)` kommen die Spalten der Zusatzkanaele hinten
    /// an (D3): `<name>.weight` [out][k_extra] (Gemm, transB=1) und optional `<name>.bias`, im
    /// Graphen VOR der BN addiert, also hier mit demselben Faktor `s` eingefaltet wie `W` und `b`.
    /// Ohne `extra` dieselbe Arithmetik wie zuvor (Bestand bitgleich).
    fn linear_gemm_bn_ext(&self, prefix: &str, bn: &str, extra: Option<&str>) -> Result<Linear, String> {
        let (n_out, k, mut w, mut b) = self.gemm(prefix)?;
        let g = self.vec(&format!("{bn}.weight"), n_out)?;
        let beta = self.vec(&format!("{bn}.bias"), n_out)?;
        let mean = self.vec(&format!("{bn}.running_mean"), n_out)?;
        let var = self.vec(&format!("{bn}.running_var"), n_out)?;
        let eps = *self.bn_eps.get(bn).ok_or_else(|| format!("BatchNormalization {bn} nicht im Graphen"))?;
        let mut scale = vec![0.0f32; n_out];
        for o in 0..n_out {
            let s = g[o] / (var[o] + eps).sqrt();
            scale[o] = s;
            for i in 0..k {
                w[o * k + i] *= s;
            }
            b[o] = (b[o] - mean[o]) * s + beta[o];
        }
        let Some(ename) = extra else {
            return Ok(Linear::from_out_in(&w, n_out, k, &b));
        };
        let ew = self.named.get(&format!("{ename}.weight")).ok_or_else(|| format!("{ename}.weight fehlt"))?;
        if ew.dims.len() != 2 || ew.dims[0] != n_out {
            return Err(format!("{ename}.weight: Form {:?} statt [{n_out}, k]", ew.dims));
        }
        let ke = ew.dims[1];
        let kt = k + ke;
        let mut wt = vec![0.0f32; n_out * kt];
        for o in 0..n_out {
            wt[o * kt..o * kt + k].copy_from_slice(&w[o * k..(o + 1) * k]);
            for j in 0..ke {
                wt[o * kt + k + j] = scale[o] * ew.data[o * ke + j];
            }
        }
        if let Some(eb) = self.named.get(&format!("{ename}.bias")) {
            if eb.data.len() != n_out {
                return Err(format!("{ename}.bias: {} Werte statt {n_out}", eb.data.len()));
            }
            for o in 0..n_out {
                b[o] += scale[o] * eb.data[o];
            }
        }
        Ok(Linear::from_out_in(&wt, n_out, kt, &b))
    }

    /// Token-Linearschicht (MatMul, Gewicht [in][out] ueber die Rolle aufgeloest).
    fn linear_matmul(&self, prefix: &str, k: usize, n_out: usize) -> Result<Linear, String> {
        let role = format!("{prefix}.weight");
        let w = self.in_out.get(&role).ok_or_else(|| format!("MatMul-Gewicht der Rolle {role:?} nicht gefunden"))?;
        if w.dims != [k, n_out] {
            return Err(format!("{role}: Form {:?} statt [{k}, {n_out}]", w.dims));
        }
        let b = self.vec(&format!("{prefix}.bias"), n_out)?;
        Ok(Linear::from_in_out(&w.data, k, n_out, &b))
    }

    fn head2(&self, prefix: &str) -> Result<Head2, String> {
        Ok(Head2 { l1: self.linear_gemm(&format!("{prefix}.0"))?, l2: self.linear_gemm(&format!("{prefix}.2"))? })
    }

    /// Ein Pre-LN-Block unter `bp` (z.B. "conv.blocks.1", g2-b45 "towers.value_conv_block") mit
    /// Breite `d`; die FFN-Breite kommt aus dem Gewicht. 2026-12-08 aus der Rumpf-Schleife von
    /// `EntityNet::from_weights` herausgezogen (dieselben Lesezugriffe in derselben Folge).
    fn block(&self, bp: &str, d: usize) -> Result<Block, String> {
        let ffn_w = self
            .in_out
            .get(&format!("{bp}.ffn.0.weight"))
            .ok_or_else(|| format!("{bp}.ffn.0.weight nicht gefunden"))?;
        let hidden = ffn_w.dims.get(1).copied().unwrap_or(0);
        Ok(Block {
            ln1_g: self.vec(&format!("{bp}.norm1.weight"), d)?,
            ln1_b: self.vec(&format!("{bp}.norm1.bias"), d)?,
            qkv: self.linear_matmul(&format!("{bp}.attn.qkv"), d, 3 * d)?,
            out: self.linear_matmul(&format!("{bp}.attn.out"), d, d)?,
            ln2_g: self.vec(&format!("{bp}.norm2.weight"), d)?,
            ln2_b: self.vec(&format!("{bp}.norm2.bias"), d)?,
            ffn1: self.linear_matmul(&format!("{bp}.ffn.0"), d, hidden)?,
            ffn2: self.linear_matmul(&format!("{bp}.ffn.2"), hidden, d)?,
        })
    }
}

impl MarginHead {
    /// Liest den Margin-Kopf: `k_bins` Bereiche (`value_head.2`), `shared` = Breite der
    /// Rumpf-Features, `value_in` = Eingangsbreite von `value_head.0`. `prefix` ist der
    /// Initializer-Praefix (`""` beim Einzelnetz, `critic.` beim Akteur/Kritiker-ONNX);
    /// die Ausgangsnamen (`margin_logits`, `margin_leaf_logits`) sind Graph-Ausgaenge
    /// und tragen keinen Praefix.
    ///
    /// g2-b51: `out_width` ist die Ausgangsbreite von `value_head.2`; bei `Free` gleich K,
    /// beim parametrischen Kopf die Parameterzahl P, K kommt dann aus den Bereichswerten.
    fn from_weights(
        w: &OnnxWeights,
        prefix: &str,
        out_width: usize,
        shared: usize,
        value_in: usize,
        form: ValueHeadForm,
    ) -> Result<MarginHead, String> {
        let g = &w.margin_graph;
        if !g.outputs.iter().any(|o| o == "margin_logits") {
            return Err(format!("value_head.2: {out_width} Ausgaenge, aber kein Ausgang `margin_logits` (erwartet 1, 2 oder Margin-Kopf)"));
        }
        let leaf = match g.leaf_is_p {
            Some(true) => MarginLeaf::P,
            Some(false) => MarginLeaf::Eu,
            None => return Err("Margin-Kopf: Blattwert-Bedingung Where(c, value_p, value_eu) nicht gefunden".into()),
        };
        let Some((k_values, residual)) = g.k_and_residual.first().cloned() else {
            return Err("Margin-Kopf: Bereichswerte Add(k[1,K], Mul(m_now, r)) nicht gefunden".into());
        };
        if g.k_and_residual.iter().any(|(k, r)| *k != k_values || *r != residual) {
            return Err("Margin-Kopf: uneinheitliche Bereichswerte im Graphen".into());
        }
        let k_bins = k_values.len();
        // Bereichswerte lueckenlos ganzzahlig: Voraussetzung jeder parametrischen Form (torch
        // rechnet ueber `arange(k_min, k_max + 1)`; dieselben Kanten nur dann).
        let contiguous = k_bins >= 2 && k_values.iter().enumerate().all(|(i, &k)| k == k_values[0] + i as f32);
        match form.n_params() {
            None => {
                if k_bins != out_width {
                    return Err(format!("Margin-Kopf: {k_bins} Bereichswerte, value_head.2 hat {out_width} Ausgaenge"));
                }
            }
            Some(p) => {
                if out_width != p {
                    return Err(format!(
                        "Margin-Kopf {}: value_head.2 hat {out_width} Ausgaenge statt {p} Parameter",
                        form.as_str()
                    ));
                }
                if !contiguous {
                    return Err(format!("Margin-Kopf {}: Bereichswerte nicht lueckenlos ganzzahlig", form.as_str()));
                }
            }
        }
        if !(residual == 0.0 || residual == 1.0) {
            return Err(format!("Margin-Kopf: Faktor margin_residual {residual} (erwartet 0 oder 1)"));
        }
        let has_blocks = w.named.contains_key(&format!("{prefix}margin_round_heads.0.0.weight"));
        let (round_blocks, block_form) = if has_blocks {
            // A2 ("feed", Hauptausgang liest die Bloecke) ist nicht gebaut: lauter Fehler
            // statt einer Auslesung, die nicht der des Graphen entspricht.
            if value_in != shared || !g.outputs.iter().any(|o| o == "margin_leaf_logits") {
                return Err("Margin-Kopf mit Rundenbloecken ohne `margin_leaf_logits` (A2/feed) -- nativ nicht unterstuetzt".into());
            }
            let mut blocks = Vec::with_capacity(MARGIN_ROUND_BLOCKS);
            for r in 0..MARGIN_ROUND_BLOCKS {
                blocks.push(w.head2(&format!("{prefix}margin_round_heads.{r}"))?);
            }
            if w.named.contains_key(&format!("{prefix}margin_round_heads.{MARGIN_ROUND_BLOCKS}.0.weight")) {
                return Err(format!("mehr als {MARGIN_ROUND_BLOCKS} Rundenbloecke"));
            }
            // par.10: Blockform aus Kennung bzw. Ausgangsbreite des ersten Blocks; alle Bloecke
            // muessen dieselbe Breite haben (P bzw. K).
            let block_form = round_block_form(w, blocks[0].l2.n_out, k_bins)?;
            let want = block_form.n_params().unwrap_or(k_bins);
            for (r, h) in blocks.iter().enumerate() {
                if h.l1.k != shared || h.l2.n_out != want {
                    return Err(format!("margin_round_heads.{r}: Form {}->{} statt {shared}->{want}", h.l1.k, h.l2.n_out));
                }
            }
            if block_form != ValueHeadForm::Free && !contiguous {
                return Err(format!("Rundenbloecke {}: Bereichswerte nicht lueckenlos ganzzahlig", block_form.as_str()));
            }
            (Some(blocks), block_form)
        } else {
            if value_in != shared {
                return Err(format!("value_head.0: Eingang {value_in} statt {shared}"));
            }
            if let Some(s) = w.round_block_param.as_deref() {
                if s != "free" {
                    return Err(format!("{ROUND_BLOCK_PARAM_META_KEY}={s}, aber keine Rundenbloecke im Graphen"));
                }
            }
            (None, ValueHeadForm::Free)
        };
        // par.5d: Momente nur als Paar (wie `net::output_core_indices`).
        let has = |name: &str| g.outputs.iter().any(|o| o == name);
        let moments = match (has("value_m1"), has("value_m2")) {
            (false, false) => false,
            (true, true) => true,
            _ => return Err("Margin-Kopf: Ausgang `value_m1` oder `value_m2` allein -- beide oder keiner".into()),
        };
        Ok(MarginHead { k_values, form, block_form, residual, leaf, round_blocks, moments })
    }

    /// Logits des Hauptausgangs [n][K] aus der Rohausgabe von `value_head.2`: bei `Free`
    /// unveraendert dieselbe Scheibe (Bestand bitgleich), sonst je Zeile aus den P Parametern
    /// gerechnet (`parametric_margin_logits`).
    fn main_logits<'a>(&self, raw: &'a [f32], n: usize) -> std::borrow::Cow<'a, [f32]> {
        let Some(p) = self.form.n_params() else {
            return std::borrow::Cow::Borrowed(raw);
        };
        let k = self.k_values.len();
        debug_assert_eq!(raw.len(), n * p);
        let mut out = vec![0.0f32; n * k];
        for s in 0..n {
            parametric_margin_logits(&raw[s * p..(s + 1) * p], self.form, &self.k_values, &mut out[s * k..(s + 1) * k]);
        }
        std::borrow::Cow::Owned(out)
    }
}

/// g2-b51: Form des Margin-Hauptausgangs aus Metadaten und Graph. `out_width` ist die
/// Ausgangsbreite von `value_head.2`.
/// - Kennung `mosaic.value_head_param` vorhanden: massgeblich; sie muss zu einem Graphen mit
///   `margin_logits` und zur Parameterzahl passen, sonst Ladefehler (Rueckfall auf tract).
/// - Ohne Kennung (jedes Bestands-ONNX, auch ein g2-b51-Export von vor der Kennung): Graph mit
///   `margin_logits`, `out_width` 2 oder 3 und gefundenen Bereichswerten K != `out_width` ->
///   parametrisch nach `out_width` (ein freier Margin-Kopf hat `out_width` == K >= 3). Alles
///   andere -> `Free`, also exakt der Bestandsweg.
fn value_head_form(w: &OnnxWeights, out_width: usize) -> Result<ValueHeadForm, String> {
    let g = &w.margin_graph;
    let has_margin_out = g.outputs.iter().any(|o| o == "margin_logits");
    match w.value_head_param.as_deref() {
        Some(s) => {
            let form = ValueHeadForm::from_meta(s)
                .ok_or_else(|| format!("{VALUE_HEAD_PARAM_META_KEY}={s:?} unbekannt (erlaubt logistic, logistic2)"))?;
            if !has_margin_out {
                return Err(format!("{VALUE_HEAD_PARAM_META_KEY}={s}, aber kein Ausgang `margin_logits`"));
            }
            if form.n_params() != Some(out_width) {
                return Err(format!("{VALUE_HEAD_PARAM_META_KEY}={s}, aber value_head.2 hat {out_width} Ausgaenge"));
            }
            Ok(form)
        }
        None => {
            let k_len = g.k_and_residual.first().map(|(k, _)| k.len());
            Ok(match (has_margin_out, out_width, k_len) {
                (true, 2, Some(k)) if k != 2 => ValueHeadForm::Logistic,
                (true, 3, Some(k)) if k != 3 => ValueHeadForm::Logistic2,
                _ => ValueHeadForm::Free,
            })
        }
    }
}

/// par.10: Form der A1-Rundenbloecke. `out_width` ist die Ausgangsbreite von
/// `margin_round_heads.0.2`, `k_bins` die Zahl der Bereichswerte des Graphen.
/// - Kennung `mosaic.round_block_param` vorhanden: massgeblich ("free", "logistic",
///   "logistic2"); sie muss zur Ausgangsbreite passen (P bzw. K), sonst Ladefehler.
/// - Ohne Kennung (jedes Bestands-ONNX): `out_width` 2 oder 3 und K != `out_width` ->
///   parametrisch nach `out_width` (ein freier Block hat `out_width` == K); sonst `Free`,
///   also exakt der Bestandsweg.
fn round_block_form(w: &OnnxWeights, out_width: usize, k_bins: usize) -> Result<ValueHeadForm, String> {
    match w.round_block_param.as_deref() {
        Some(s) => {
            let form = ValueHeadForm::from_block_meta(s)
                .ok_or_else(|| format!("{ROUND_BLOCK_PARAM_META_KEY}={s:?} unbekannt (erlaubt free, logistic, logistic2)"))?;
            if form.n_params().unwrap_or(k_bins) != out_width {
                return Err(format!("{ROUND_BLOCK_PARAM_META_KEY}={s}, aber margin_round_heads.0.2 hat {out_width} Ausgaenge"));
            }
            Ok(form)
        }
        None => Ok(match out_width {
            2 if k_bins != 2 => ValueHeadForm::Logistic,
            3 if k_bins != 3 => ValueHeadForm::Logistic2,
            _ => ValueHeadForm::Free,
        }),
    }
}

/// Ganzzahl-Rundung wie ONNX `Round` / `torch.round` (Gleichstand zur geraden Zahl).
fn round_half_even(x: f32) -> f32 {
    x.round_ties_even()
}

/// Verbuchte Margin m_now = Punktestand Ego minus Gegner aus dem Flachvektor
/// (`Mosaic2DNet.margin_now_from_flat`). An den Buchungs-Breiten
/// (`margin_booked::margin_booked_wanted(flat_in)`, par.6c) kommt die offene
/// Rundenabrechnung dazu: die beiden letzten Flachwerte `[d_ego/100, d_opp/100]`,
/// je fuer sich gerundet wie die Punkte-Spalten. `flat_in` ist die Flach-Breite
/// des Modells (der Puffer kann laenger sein, `forward` schneidet auf `flat_in`).
/// g2-b13 (`input_rescale.rs`): gelesen werden IMMER die rohen Werte, vor der
/// Umrechnung des Netzeingangs; die Skala ist darum auch unter `v1` 100.
fn margin_now_from_flat(flat: &[f32], flat_in: usize) -> f32 {
    let mut ego = round_half_even(flat[MARGIN_FLAT_EGO_SCORE_INDEX] * MARGIN_FLAT_SCORE_SCALE);
    // S4-Variante ohne Loeser-Werte: `estimated_score` des Ego-Blocks fehlt, der
    // Gegner-Block beginnt einen Wert frueher (`features::solver_free_legacy_width`).
    // S3: der Chip-Stufen-Block steht ganz hinten, die Indizes davor bleiben; die Variante
    // wird an der Breite OHNE ihn erkannt (`chip_stage::chip_stage_base_width`).
    let base_in = crate::chip_stage::chip_stage_base_width(flat_in).unwrap_or(flat_in);
    let opp_index = if crate::features::solver_free_legacy_width(base_in).is_some() {
        MARGIN_FLAT_OPP_SCORE_INDEX - 1
    } else {
        MARGIN_FLAT_OPP_SCORE_INDEX
    };
    let mut opp = round_half_even(flat[opp_index] * MARGIN_FLAT_SCORE_SCALE);
    if crate::margin_booked::margin_booked_wanted_for_model(flat_in) {
        let off = flat_in - crate::margin_booked::MARGIN_BOOKED_VALUES;
        ego += round_half_even(flat[off] * MARGIN_FLAT_SCORE_SCALE);
        opp += round_half_even(flat[off + 1] * MARGIN_FLAT_SCORE_SCALE);
    }
    ego - opp
}

/// Runde aus dem Flachvektor (`Mosaic2DNet.round_from_flat`).
fn round_from_flat(flat: &[f32]) -> f32 {
    round_half_even(flat[MARGIN_FLAT_ROUND_INDEX] * MARGIN_FLAT_ROUND_SCALE)
}

/// (V_P, V_EU) aus Logits je Bereich (`Mosaic2DNet._margin_value`):
/// x_k = k + m_now * r; V_P = Summe p_k (1[x_k > 0] + 0,5 1[x_k = 0]);
/// V_EU = Summe p_k sigmoid(0,25 x_k) = 0,5 + E[u].
fn margin_values(logits: &[f32], k_values: &[f32], m_now: f32, residual: f32) -> (f32, f32) {
    let mx = logits.iter().copied().fold(f32::NEG_INFINITY, f32::max);
    let mut total = 0.0f32;
    let mut sum_p = 0.0f32;
    let mut sum_eu = 0.0f32;
    let shift = m_now * residual;
    for (&l, &k) in logits.iter().zip(k_values.iter()) {
        let e = (l - mx).exp();
        total += e;
        let x = k + shift;
        let win = if x > 0.0 { 1.0 } else if x == 0.0 { 0.5 } else { 0.0 };
        sum_p += e * win;
        sum_eu += e * (1.0 / (1.0 + (-(x * MARGIN_UTILITY_K)).exp()));
    }
    (sum_p / total, sum_eu / total)
}

/// (E[x], E[x^2]) aus denselben Logits und Bereichswerten wie [`margin_values`]
/// (x_k = k + m_now * r, Softmax wie dort). Eigene Funktion, damit
/// `margin_values` und damit `value`/`value_p` jedes Bestandsnetzes bitgleich
/// bleiben (par.5d, Form-Feld).
fn margin_moments(logits: &[f32], k_values: &[f32], m_now: f32, residual: f32) -> (f32, f32) {
    let mx = logits.iter().copied().fold(f32::NEG_INFINITY, f32::max);
    let mut total = 0.0f32;
    let mut sum_m1 = 0.0f32;
    let mut sum_m2 = 0.0f32;
    let shift = m_now * residual;
    for (&l, &k) in logits.iter().zip(k_values.iter()) {
        let e = (l - mx).exp();
        total += e;
        let x = k + shift;
        sum_m1 += e * x;
        sum_m2 += e * x * x;
    }
    (sum_m1 / total, sum_m2 / total)
}

impl EntityNet {
    /// `true`, wenn das ONNX die Kennzeichen des Entity-Trunks traegt
    /// (Positions-Einbettung `conv.pos`). Liest nur die Initializer-Namen.
    pub fn onnx_is_entity(path: &str) -> bool {
        match tract_onnx::onnx().proto_model_for_path(path) {
            Ok(p) => p.graph.as_ref().map(|g| g.initializer.iter().any(|t| t.name == "conv.pos")).unwrap_or(false),
            Err(_) => false,
        }
    }

    /// `true`, wenn das ONNX ein Akteur/Kritiker-Netz ist (g2-b30,
    /// tools/export_actor_critic_onnx.py): Initializer `actor.conv.pos` UND
    /// `critic.conv.pos`. Liest nur die Initializer-Namen.
    pub fn onnx_is_actor_critic(path: &str) -> bool {
        match tract_onnx::onnx().proto_model_for_path(path) {
            Ok(p) => p
                .graph
                .as_ref()
                .map(|g| {
                    let has = |name: &str| g.initializer.iter().any(|t| t.name == name);
                    has(format!("{ACTOR_PREFIX}conv.pos").as_str()) && has(format!("{CRITIC_PREFIX}conv.pos").as_str())
                })
                .unwrap_or(false),
            Err(_) => false,
        }
    }

    /// `true`, wenn das ONNX ein Zwei-Tuerme-Netz ist (g2-b35, tools/export_towers_onnx.py):
    /// Initializer `towers.conv.pos`. Liest nur die Initializer-Namen. Ob die Bauform
    /// wirklich passt (`value_fusion.*`, kein `opp_points`), prueft erst `load_towers` und
    /// bricht sonst mit Fehler ab, statt still zu rechnen.
    pub fn onnx_is_towers(path: &str) -> bool {
        match tract_onnx::onnx().proto_model_for_path(path) {
            Ok(p) => p
                .graph
                .as_ref()
                .map(|g| {
                    let name = format!("{TOWERS_PREFIX}conv.pos");
                    g.initializer.iter().any(|t| t.name == name)
                })
                .unwrap_or(false),
            Err(_) => false,
        }
    }

    /// Laedt ein Zwei-Tuerme-ONNX (`onnx_is_towers`). Gewichte unter `towers.*`, Graph-Fakten
    /// ohne Knoten-Filter (ein Netz im Graphen). Eingangsbreiten wie bei `load`.
    pub fn load_towers(path: &str, channels: usize, flat_in: usize) -> Result<EntityNet, String> {
        let proto = read_onnx_proto(path)?;
        let w = OnnxWeights::from_proto_with_scope(&proto, path, "")?;
        EntityNet::from_weights(&w, TOWERS_PREFIX, channels, flat_in, HeadSet::Towers)
            .map_err(|e| format!("Tuerme: {e}"))
    }

    /// `true`, wenn das ONNX ein Gesamtnetz mit Tiling-Modul ist (Arm D3, `CombinedTilingNet`):
    /// Initializer `base.conv.pos` UND `tiling_module.out.weight`. Liest nur die Namen.
    pub fn onnx_is_tiling_module(path: &str) -> bool {
        match tract_onnx::onnx().proto_model_for_path(path) {
            Ok(p) => p
                .graph
                .as_ref()
                .map(|g| {
                    let has = |name: String| g.initializer.iter().any(|t| t.name == name);
                    has(format!("{TILING_BASE_PREFIX}conv.pos")) && has(format!("{TILING_MODULE_PREFIX}out.weight"))
                })
                .unwrap_or(false),
            Err(_) => false,
        }
    }

    /// Laedt ein Gesamtnetz mit Tiling-Modul (`onnx_is_tiling_module`). `flat_in` ist der
    /// Engine-Eingang (Flach-Breite OHNE Loeser-Werte, z.B. 828); das Basisnetz hat `flat_in + 92`.
    /// Gewichte des Basisnetzes unter `base.*`, des Moduls unter `tiling_module.*`, der Zusatzkanaele
    /// unter `extra_proj.*`; Graph-Fakten ohne Knoten-Filter (ein Netz im Graphen, wie beim Tuerme-Netz).
    pub fn load_tiling_module(path: &str, channels: usize, flat_in: usize) -> Result<EntityNet, String> {
        let proto = read_onnx_proto(path)?;
        let w = OnnxWeights::from_proto_with_scope(&proto, path, "")?;
        let tiling = TilingModuleNet::from_weights(&w, flat_in).map_err(|e| format!("Tiling-Modul: {e}"))?;
        EntityNet::from_weights_ex(&w, TILING_BASE_PREFIX, channels, flat_in, HeadSet::All, Some(tiling))
            .map_err(|e| format!("Gesamtnetz: {e}"))
    }

    /// Laedt das Netz aus der ONNX-Datei. `channels`/`flat_in` sind die
    /// Eingangsbreiten, die tract fuer dasselbe ONNX erkannt hat
    /// (`InputLayout::PlanesPlusFlat`), und werden gegen die Gewichte geprueft.
    pub fn load(path: &str, channels: usize, flat_in: usize) -> Result<EntityNet, String> {
        let w = OnnxWeights::load(path)?;
        EntityNet::from_weights(&w, "", channels, flat_in, HeadSet::All)
    }

    /// Laedt ein Akteur/Kritiker-ONNX (`onnx_is_actor_critic`): der Kritiker
    /// (`critic.*`) liefert value, value_p/value_eu, Margin, points, opp_points; die
    /// Policy kommt aus dem Akteur (`actor.*`), wie im Graphen von `ActorCriticNet`.
    /// Beide Netze muessen dieselben Eingangsbreiten und dieselbe Eingangsfassung
    /// haben, sonst Ladefehler (`combine_actor_critic`).
    pub fn load_actor_critic(path: &str, channels: usize, flat_in: usize) -> Result<EntityNet, String> {
        let proto = read_onnx_proto(path)?;
        let wa = OnnxWeights::from_proto(&proto, path, ACTOR_PREFIX)?;
        let actor = EntityNet::from_weights(&wa, ACTOR_PREFIX, channels, flat_in, HeadSet::PolicyOnly)
            .map_err(|e| format!("Akteur: {e}"))?;
        drop(wa);
        let wc = OnnxWeights::from_proto(&proto, path, CRITIC_PREFIX)?;
        let critic = EntityNet::from_weights(&wc, CRITIC_PREFIX, channels, flat_in, HeadSet::NoPolicy)
            .map_err(|e| format!("Kritiker: {e}"))?;
        EntityNet::combine_actor_critic(actor, critic)
    }

    /// Steckt Akteur (Policy) und Kritiker (alles andere) zusammen und prueft, dass
    /// beide dieselbe Eingabe gleich lesen. Kein stiller Rueckfall.
    fn combine_actor_critic(actor: EntityNet, mut critic: EntityNet) -> Result<EntityNet, String> {
        if actor.channels != critic.channels || actor.flat_in != critic.flat_in {
            return Err(format!(
                "Akteur/Kritiker: Eingangsform C={} flach={} gegen C={} flach={}",
                actor.channels, actor.flat_in, critic.channels, critic.flat_in
            ));
        }
        if actor.input_scaling != critic.input_scaling {
            return Err(format!(
                "Akteur/Kritiker: Eingangsfassung {} gegen {}",
                actor.input_scaling.as_str(),
                critic.input_scaling.as_str()
            ));
        }
        if actor.policy.is_empty() {
            return Err("Akteur/Kritiker: Akteur ohne Policy-Kopf".into());
        }
        if !critic.policy.is_empty() {
            // Der Graph von `ActorCriticNet` liest die Policy des Kritikers nicht; ein
            // geladener Kopf hiesse, dass das ONNX anders gebaut ist als angenommen.
            return Err("Akteur/Kritiker: Kritiker traegt einen eigenen Policy-Kopf".into());
        }
        if actor.policy_net.is_some()
            || critic.policy_net.is_some()
            || critic.policy_only
            || !actor.policy_only
            || actor.value_tower.is_some()
            || critic.value_tower.is_some()
        {
            return Err("Akteur/Kritiker: Rollen falsch zusammengesteckt".into());
        }
        critic.policy_net = Some(Box::new(actor));
        Ok(critic)
    }

    /// Baut das Netz aus gelesenen Gewichten. `prefix` ist der Initializer-Praefix
    /// (`""` = Einzelnetz, Bestand), `heads_set` die zu ladenden Koepfe.
    fn from_weights(w: &OnnxWeights, prefix: &str, channels: usize, flat_in: usize, heads_set: HeadSet) -> Result<EntityNet, String> {
        EntityNet::from_weights_ex(w, prefix, channels, flat_in, heads_set, None)
    }

    /// Rumpf von `from_weights`. `tiling = Some` (nur `HeadSet::All`): Gesamtnetz mit Tiling-Modul;
    /// `flat_in` ist dann der Engine-Eingang, die Breite des Basisnetzes ist `flat_in + 92`.
    fn from_weights_ex(
        w: &OnnxWeights,
        prefix: &str,
        channels: usize,
        flat_in: usize,
        heads_set: HeadSet,
        tiling: Option<TilingModuleNet>,
    ) -> Result<EntityNet, String> {
        let p = |name: &str| format!("{prefix}{name}");
        if tiling.is_some() && heads_set != HeadSet::All {
            return Err("Tiling-Modul nur beim Einzelnetz (HeadSet::All) vorgesehen".into());
        }
        let moon_prefix = p("moon_order_head.");
        if w.named.keys().any(|k| k.starts_with(moon_prefix.as_str())) {
            return Err("Mondkopf vorhanden -- vom nativen Pfad nicht unterstuetzt".into());
        }
        let pos = w.named.get(&p("conv.pos")).ok_or_else(|| format!("{} fehlt (kein Entity-Netz)", p("conv.pos")))?;
        if pos.dims.len() != 3 || pos.dims[1] != TOKENS {
            return Err(format!("{}: Form {:?} statt [1, 36, d]", p("conv.pos"), pos.dims));
        }
        let d = pos.dims[2];
        let scale = w.attn_scale.ok_or("Attention-Skala nicht im Graphen gefunden")?;
        let dk_f = 1.0 / (scale * scale);
        let dk = dk_f.round() as usize;
        if dk == 0 || (dk_f - dk as f32).abs() > 1e-3 || d % dk != 0 {
            return Err(format!("Attention-Skala {scale} ergibt kein ganzzahliges dk fuer d={d}"));
        }
        let heads = d / dk;
        // Schritt B: Kennung der Reihen-Info (ONNX metadata_props). Erkannt wird bewusst ueber die Kennung und
        // nicht ueber die Einbettungsbreite C+16: ein Netz ohne Kennung, dessen Einbettung doch C+16 hat,
        // scheitert unten laut an der Form statt still mit falschen Eingaengen zu laufen.
        let row_info = match w.row_info.as_deref() {
            None => false,
            Some(crate::entity_row_info::ROW_INFO_META_VALUE) => true,
            Some(other) => {
                return Err(format!(
                    "{}={other:?} unbekannt (erlaubt {:?})",
                    crate::entity_row_info::ROW_INFO_META_KEY,
                    crate::entity_row_info::ROW_INFO_META_VALUE
                ));
            }
        };
        if row_info && (heads_set != HeadSet::All || tiling.is_some() || !prefix.is_empty()) {
            return Err("Reihen-Info (mosaic.entity_row_info) nur beim Einzelnetz ohne Tiling-Modul vorgesehen".into());
        }
        let embed_in = channels + if row_info { crate::entity_row_info::ROW_INFO_CHANNELS } else { 0 };
        let embed = w.linear_matmul(&p("conv.embed"), embed_in, d)?;
        let mut n_blocks = 0;
        while w.named.contains_key(&p(format!("conv.blocks.{n_blocks}.norm1.weight").as_str())) {
            n_blocks += 1;
        }
        if n_blocks == 0 {
            return Err(format!("keine {prefix}conv.blocks.* gefunden"));
        }
        let mut blocks = Vec::with_capacity(n_blocks);
        for bi in 0..n_blocks {
            blocks.push(w.block(&p(format!("conv.blocks.{bi}").as_str()), d)?);
        }
        // D3: mit Modul liest das Basisnetz `flat_in + 92` Werte (+ k Zusatzspalten, BN-gefaltet).
        let extra_k = tiling.as_ref().map_or(0, |t| t.extra);
        let model_flat = match &tiling {
            None => flat_in,
            Some(t) => tiling_model_width(t.in_width, flat_in)?,
        };
        let flat0 = w.linear_gemm_bn_ext(
            &p("flat_branch.0"),
            &p("flat_branch.1"),
            if extra_k > 0 { Some(TILING_EXTRA_PREFIX) } else { None },
        )?;
        if flat0.k != model_flat + extra_k {
            return Err(format!("{}: Eingang {} statt {}", p("flat_branch.0"), flat0.k, model_flat + extra_k));
        }
        let fusion0 = w.linear_gemm_bn(&p("fusion.0"), &p("fusion.1"))?;
        if fusion0.k != TOKENS * d + flat0.n_out {
            return Err(format!("{}: Eingang {} statt {}", p("fusion.0"), fusion0.k, TOKENS * d + flat0.n_out));
        }
        let fusion3 = w.linear_gemm(&p("fusion.3"))?;
        // Zwei-Tuerme-Netz (g2-b35): Wert-Fusion auf der Verkettung, Breiten aus dem ONNX.
        // Jede andere Bauform darf keine `value_fusion.*` tragen: sie laese den Wert sonst
        // still ueber `fusion` (den Policy-Turm). Fuer Bestandsnetze ohne `value_fusion.*`
        // aendert sich nichts.
        let base_width = TOKENS * d + flat0.n_out;
        // g2-b45: Initializer des Wert-Blocks (Block oder Abschluss-Norm) unter diesem Praefix.
        let vb_prefix = p(&format!("{VALUE_BLOCK_NAME}."));
        let vn_prefix = p(&format!("{VALUE_BLOCK_NORM_NAME}."));
        let has_value_block_init =
            w.named.keys().any(|k| k.starts_with(vb_prefix.as_str()) || k.starts_with(vn_prefix.as_str()));
        let value_tower = if heads_set == HeadSet::Towers {
            let vf0 = w.linear_gemm_bn(&p("value_fusion.0"), &p("value_fusion.1"))?;
            if vf0.k != base_width {
                return Err(format!("{}: Eingang {} statt {base_width}", p("value_fusion.0"), vf0.k));
            }
            let vf3 = w.linear_gemm(&p("value_fusion.3"))?;
            if vf3.k != vf0.n_out {
                return Err(format!("{}: Eingang {} statt {}", p("value_fusion.3"), vf3.k, vf0.n_out));
            }
            if w.named.contains_key(&p("value_fusion.5.weight")) {
                return Err(format!("{}: unerwartete weitere Schicht", p("value_fusion.5")));
            }
            // g2-b45: Kennung und Initializer nur zusammen; ein teilweise vorhandener Block
            // scheitert beim Lesen (`OnnxWeights::block` bzw. `vec`), nie still ohne Block.
            let block = match (w.value_block.as_deref(), has_value_block_init) {
                (None, false) => None,
                (Some(VALUE_BLOCK_META_VALUE), true) => {
                    let block = w.block(vb_prefix.trim_end_matches('.'), d)?;
                    if block.ffn2.n_out != d {
                        return Err(format!("{}: Ausgang {} statt d={d}", p(VALUE_BLOCK_NAME), block.ffn2.n_out));
                    }
                    Some(ValueBlock {
                        block,
                        norm_g: w.vec(&format!("{vn_prefix}weight"), d)?,
                        norm_b: w.vec(&format!("{vn_prefix}bias"), d)?,
                    })
                }
                (Some(VALUE_BLOCK_META_VALUE), false) => {
                    return Err(format!(
                        "{VALUE_BLOCK_META_KEY}={VALUE_BLOCK_META_VALUE}, aber keine Initializer {vb_prefix}* / {vn_prefix}*"
                    ));
                }
                (Some(other), _) => {
                    return Err(format!("{VALUE_BLOCK_META_KEY}={other:?} unbekannt (erlaubt {VALUE_BLOCK_META_VALUE:?})"));
                }
                (None, true) => {
                    return Err(format!(
                        "Initializer {vb_prefix}* / {vn_prefix}* ohne Kennung {VALUE_BLOCK_META_KEY} \
                         (Export vor dem nativen Wert-Block? neu exportieren)"
                    ));
                }
            };
            Some(ValueTower { fusion0: vf0, fusion3: vf3, block })
        } else {
            if w.named.contains_key(&p("value_fusion.0.weight")) {
                return Err(format!(
                    "{} vorhanden: Zwei-Tuerme-Bauform, aber nicht als solche erkannt (erwartet Initializer-Praefix {TOWERS_PREFIX})",
                    p("value_fusion.0.weight")
                ));
            }
            // g2-b45: der Wert-Block gibt es nur im Tuerme-Netz.
            if has_value_block_init || w.value_block.is_some() {
                return Err(format!(
                    "Wert-Block ({vb_prefix}* / {VALUE_BLOCK_META_KEY}) ausserhalb des Tuerme-Netzes nicht vorgesehen"
                ));
            }
            None
        };
        // Breite der Features, die Wertkopf und Rundenbloecke lesen.
        let value_feature_width = value_tower.as_ref().map(|vt| vt.fusion3.n_out).unwrap_or(fusion3.n_out);
        let policy = if heads_set == HeadSet::NoPolicy {
            // Kritiker im Akteur/Kritiker-ONNX: Policy kommt aus dem Akteur.
            Vec::new()
        } else if w.named.contains_key(&p("policy_head.2.weight")) {
            vec![w.linear_gemm(&p("policy_head.0"))?, w.linear_gemm(&p("policy_head.2"))?]
        } else {
            vec![w.linear_gemm(&p("policy_head.0"))?]
        };
        let (value, value_kind, margin, points, opp_points) = if heads_set == HeadSet::PolicyOnly {
            // Akteur: Wertkoepfe sind im ONNX weggeschnitten; Platzhalter, nie gerechnet.
            (Head2::placeholder(), ValueKind::Tanh, None, Head2::placeholder(), None)
        } else {
            let value = w.head2(&p("value_head"))?;
            // g2-b51: parametrischer Kopf vor der Breiten-Weiche (P = 2 waere sonst WDL).
            let form = value_head_form(w, value.l2.n_out)?;
            let (value_kind, margin) = match (form, value.l2.n_out) {
                (ValueHeadForm::Free, 2) => (ValueKind::Wdl, None),
                (ValueHeadForm::Free, 1) => (ValueKind::Tanh, None),
                (form, n) => (
                    ValueKind::Margin,
                    Some(MarginHead::from_weights(w, prefix, n, value_feature_width, value.l1.k, form)?),
                ),
            };
            let points = w.head2(&p("points_head"))?;
            if points.l2.n_out != 1 {
                return Err(format!(
                    "{}: {} Ausgaenge -- nur der tanh-Kopf (1) wird unterstuetzt",
                    p("points_head.2"),
                    points.l2.n_out
                ));
            }
            if heads_set == HeadSet::Towers {
                // Leser der Tuerme gegen ihre Quellen pruefen (Wertkopf auf der Wert-Fusion,
                // points auf der Verkettung); beim Einzelnetz bleibt es beim Bestand.
                if value.l1.k != value_feature_width {
                    return Err(format!("{}: Eingang {} statt {value_feature_width}", p("value_head.0"), value.l1.k));
                }
                if points.l1.k != base_width {
                    return Err(format!("{}: Eingang {} statt {base_width} (Verkettung)", p("points_head.0"), points.l1.k));
                }
                if w.named.contains_key(&p("opp_points_head.0.weight")) {
                    return Err(format!("{} vorhanden: im Tuerme-Netz nicht vorgesehen", p("opp_points_head")));
                }
            }
            let opp_points = if w.named.contains_key(&p("opp_points_head.0.weight")) {
                Some(w.head2(&p("opp_points_head"))?)
            } else {
                None
            };
            (value, value_kind, margin, points, opp_points)
        };
        if w.input_scaling.is_rescaled() && channels <= crate::features::SPECIAL_UNLOCK_DISTANCE_CHANNEL {
            return Err(format!("Kennung v1 (g2-b13), aber nur {channels} Ebenen-Kanaele: 77/78 fehlen"));
        }
        Ok(EntityNet {
            channels,
            d,
            heads,
            dk,
            scale,
            flat_in: model_flat,
            embed,
            pos: pos.data.clone(),
            blocks,
            norm_g: w.vec(&p("conv.norm.weight"), d)?,
            norm_b: w.vec(&p("conv.norm.bias"), d)?,
            flat0,
            fusion0,
            fusion3,
            policy,
            value,
            value_kind,
            margin,
            points,
            opp_points,
            input_scaling: w.input_scaling,
            policy_net: None,
            policy_only: heads_set == HeadSet::PolicyOnly,
            value_tower,
            tiling,
            row_info,
        })
    }

    /// Eingangsfassung dieses Netzes (g2-b13).
    pub fn input_scaling(&self) -> crate::input_rescale::InputScaling {
        self.input_scaling
    }

    pub fn has_opp_head(&self) -> bool {
        self.opp_points.is_some()
    }

    /// `true` beim Margin-Kopf (Ast M).
    pub fn has_margin_head(&self) -> bool {
        self.margin.is_some()
    }

    /// g2-b51: Form des Margin-Hauptausgangs (`None` ohne Margin-Kopf).
    pub fn value_head_form(&self) -> Option<ValueHeadForm> {
        self.margin.as_ref().map(|m| m.form)
    }

    /// `true`, wenn der Margin-Kopf Rundenbloecke traegt (A1).
    /// par.10: Form der A1-Rundenbloecke; `None` ohne Margin-Kopf oder ohne Bloecke.
    pub fn round_block_form(&self) -> Option<ValueHeadForm> {
        self.margin.as_ref().filter(|m| m.round_blocks.is_some()).map(|m| m.block_form)
    }

    pub fn has_round_blocks(&self) -> bool {
        self.margin.as_ref().is_some_and(|m| m.round_blocks.is_some())
    }

    /// Eingebackener Blattwert des Margin-Kopfs (`None` ohne Margin-Kopf).
    pub fn margin_leaf(&self) -> Option<MarginLeaf> {
        self.margin.as_ref().map(|m| m.leaf)
    }

    /// `true` beim Akteur/Kritiker-Netz (Policy aus dem Akteur).
    pub fn is_actor_critic(&self) -> bool {
        self.policy_net.is_some()
    }

    /// `true` beim Zwei-Tuerme-Netz (g2-b35).
    pub fn is_towers(&self) -> bool {
        self.value_tower.is_some()
    }

    /// Breite des Policy-Ausgangs (beim Akteur/Kritiker die des Akteurs).
    fn policy_width(&self) -> usize {
        match &self.policy_net {
            Some(a) => a.policy_width(),
            None => self.policy.last().map(|l| l.n_out).unwrap_or(0),
        }
    }

    /// Kurzbeschreibung fuer Logs. Ohne Margin-Kopf unveraendert. Beim
    /// Akteur/Kritiker-Netz beschreibt der Hauptteil den Kritiker (policy= nennt die
    /// Breite des Akteurs), angehaengt folgt der Rumpf des Akteurs.
    pub fn describe(&self) -> String {
        let base = format!(
            "Entity C={} d={} Bloecke={} Koepfe={} dk={} flach={} policy={} value={:?} opp={}",
            self.channels,
            self.d,
            self.blocks.len(),
            self.heads,
            self.dk,
            self.flat_in,
            self.policy_width(),
            self.value_kind,
            self.opp_points.is_some()
        );
        let base = if self.row_info { format!("{base} reihen_info=v1") } else { base };
        let base = match &self.policy_net {
            None => base,
            Some(a) => format!(
                "Akteur/Kritiker: Kritiker[{base}] Akteur[d={} Bloecke={} Koepfe={} dk={} policy={} policy_schichten={}]",
                a.d,
                a.blocks.len(),
                a.heads,
                a.dk,
                a.policy_width(),
                a.policy.len()
            ),
        };
        // g2-b35: nur beim Tuerme-Netz ein Rahmen (Bestand unveraendert).
        let base = match &self.value_tower {
            None => base,
            Some(vt) => format!(
                "Tuerme[{base}] wert_fusion={}->{}->{} points_auf_basis={}{}",
                vt.fusion0.k,
                vt.fusion0.n_out,
                vt.fusion3.n_out,
                self.points.l1.k,
                // g2-b45: nur bei Netzen mit Wert-Block ein Zusatz (Bestand unveraendert).
                match &vt.block {
                    None => String::new(),
                    Some(vb) => format!(" wert_block=ffn{}", vb.block.ffn1.n_out),
                }
            ),
        };
        // D3: nur beim Gesamtnetz mit Tiling-Modul ein Rahmen (Bestand unveraendert).
        let base = match &self.tiling {
            None => base,
            Some(t) => format!(
                "Tiling[{base}] modul={}->{} schichten={} zusatz={}",
                t.in_width,
                t.in_width + crate::features::SOLVER_INPUT_VALUES,
                t.body.len() + 1,
                t.extra
            ),
        };
        // g2-b13: nur bei umskalierten Eingaengen ein Zusatz (Bestand unveraendert).
        let base = if self.input_scaling.is_rescaled() {
            format!("{base} eingang={}", self.input_scaling.as_str())
        } else {
            base
        };
        match &self.margin {
            None => base,
            Some(m) => format!(
                "{base} margin(K={} k={}..{} {} blatt={:?} rundenbloecke={}{})",
                m.k_values.len(),
                m.k_values.first().copied().unwrap_or(0.0),
                m.k_values.last().copied().unwrap_or(0.0),
                if m.residual != 0.0 { "rest" } else { "end" },
                m.leaf,
                m.round_blocks.is_some(),
                // g2-b51 / par.10: nur bei parametrischem Kopf bzw. parametrischen Bloecken ein
                // Zusatz (Bestand unveraendert).
                match (m.form, m.block_form) {
                    (ValueHeadForm::Free, ValueHeadForm::Free) => String::new(),
                    (f, ValueHeadForm::Free) => format!(" kopf={}", f.as_str()),
                    (ValueHeadForm::Free, b) => format!(" bloecke={}", b.as_str()),
                    (f, b) => format!(" kopf={} bloecke={}", f.as_str(), b.as_str()),
                }
            ),
        }
    }

    /// Vorwaertslauf fuer `planes.len()` Stichproben. `planes[i]` hat
    /// `channels*36` Werte (Kanal-major wie das ONNX), `flats[i]` `flat_in` Werte.
    ///
    /// Akteur/Kritiker (`policy_net` gesetzt): Rumpf und alle Wertkoepfe aus diesem
    /// (Kritiker-)Netz, `policy` aus dem Akteur (`policy_forward`, eigener Rumpf auf
    /// denselben Eingaben).
    ///
    /// Gesamtnetz mit Tiling-Modul (D3): `flats[i]` ist der Engine-Eingang (ohne Loeser-Werte);
    /// das Modul setzt die 92 Werte ein, danach laeuft der Bestandspfad auf dem Basisnetz-Vektor.
    pub fn forward(&self, planes: &[&[f32]], flats: &[&[f32]]) -> Vec<EntityOutput> {
        match &self.tiling {
            None => self.forward_rows(planes, flats),
            Some(t) => {
                assert_eq!(planes.len(), flats.len());
                let rows = t.assemble_rows(flats, self.flat_in);
                let stride = self.flat_in + t.extra;
                let refs: Vec<&[f32]> = rows.chunks_exact(stride).collect();
                self.forward_rows(planes, &refs)
            }
        }
    }

    /// Bestandspfad von `forward` auf Zeilen in der Breite des Basisnetzes (`flat0.k`).
    fn forward_rows(&self, planes: &[&[f32]], flats: &[&[f32]]) -> Vec<EntityOutput> {
        assert!(!self.policy_only, "forward auf einem reinen Policy-Netz (Akteur ohne Wertkoepfe)");
        let n = planes.len();
        assert_eq!(n, flats.len());
        if n == 0 {
            return Vec::new();
        }
        // g2-b35: Tuerme-Netz eigener Weg; beim Einzelnetz und Akteur/Kritiker `None`.
        if let Some(vt) = &self.value_tower {
            return self.towers_forward(vt, planes, flats);
        }
        let shared = self.shared_features(planes, flats);
        // 5. Koepfe
        let policy = match &self.policy_net {
            None => self.policy_logits(&shared, n),
            Some(actor) => actor.policy_forward(planes, flats),
        };
        let n_pol = self.policy_width();
        debug_assert_eq!(policy.len(), n * n_pol);
        let head = |h: &Head2| -> Vec<f32> {
            let mut a = vec![0.0f32; n * h.l1.n_out];
            h.l1.forward(&shared, n, &mut a, Act::Relu);
            let mut o = vec![0.0f32; n * h.l2.n_out];
            h.l2.forward(&a, n, &mut o, Act::None);
            o
        };
        let v_raw = head(&self.value);
        let p_raw = head(&self.points);
        let o_raw = self.opp_points.as_ref().map(head);
        let margin = self
            .margin
            .as_ref()
            .map(|m| self.margin_forward(m, &shared, self.fusion3.n_out, &m.main_logits(&v_raw, n), flats));
        (0..n)
            .map(|s| {
                let (value, margin_s) = match self.value_kind {
                    ValueKind::Wdl => {
                        let (a, b) = (v_raw[2 * s], v_raw[2 * s + 1]);
                        let m = a.max(b);
                        let (ea, eb) = ((a - m).exp(), (b - m).exp());
                        (2.0 * (eb / (ea + eb)) - 1.0, None)
                    }
                    ValueKind::Tanh => (v_raw[s].tanh(), None),
                    ValueKind::Margin => {
                        let (v, mv) = margin.as_ref().expect("Margin-Kopf")[s];
                        (v, Some(mv))
                    }
                };
                EntityOutput {
                    policy: policy[s * n_pol..(s + 1) * n_pol].to_vec(),
                    value,
                    points: p_raw[s].tanh(),
                    opp_points: o_raw.as_ref().map(|o| o[s].tanh()),
                    margin: margin_s,
                }
            })
            .collect()
    }

    /// Vorwaertslauf des Zwei-Tuerme-Netzes (g2-b35, `MosaicEntityTowersNet.forward`): Basis
    /// (Verkettung Rumpf + Flach-Zweig) EINMAL, darauf Policy-Fusion -> Policy-Kopf,
    /// Wert-Fusion -> Wertkopf / Margin-Kopf / Rundenbloecke, und `points` direkt auf der
    /// Basis. Die Zeilen-Auslesung (WDL, tanh, Margin) ist dieselbe wie in `forward`. `n >= 1`.
    fn towers_forward(&self, vt: &ValueTower, planes: &[&[f32]], flats: &[&[f32]]) -> Vec<EntityOutput> {
        let n = planes.len();
        let (base, prefix) = self.base_features_with_prefix(planes, flats, vt.block.is_some());
        let shared = fusion_forward(&self.fusion0, &self.fusion3, &base, n);
        // g2-b45: mit Wert-Block liest die Wert-Fusion dessen normierte Tokens plus den geteilten
        // Flach-Teil der Basis; ohne Block die Basis selbst (Bestand, derselbe Puffer).
        let value_in: std::borrow::Cow<[f32]> = match (&vt.block, prefix) {
            (Some(vb), Some(x)) => std::borrow::Cow::Owned(self.value_block_input(vb, x, &base, n)),
            (None, None) => std::borrow::Cow::Borrowed(&base),
            _ => unreachable!("Prefix genau dann, wenn ein Wert-Block da ist"),
        };
        let value_shared = fusion_forward(&vt.fusion0, &vt.fusion3, &value_in, n);
        let policy = self.policy_logits(&shared, n);
        let n_pol = self.policy_width();
        debug_assert_eq!(policy.len(), n * n_pol);
        let head = |h: &Head2, x: &[f32]| -> Vec<f32> {
            let mut a = vec![0.0f32; n * h.l1.n_out];
            h.l1.forward(x, n, &mut a, Act::Relu);
            let mut o = vec![0.0f32; n * h.l2.n_out];
            h.l2.forward(&a, n, &mut o, Act::None);
            o
        };
        let v_raw = head(&self.value, &value_shared);
        let p_raw = head(&self.points, &base);
        let margin = self
            .margin
            .as_ref()
            .map(|m| self.margin_forward(m, &value_shared, vt.fusion3.n_out, &m.main_logits(&v_raw, n), flats));
        (0..n)
            .map(|s| {
                let (value, margin_s) = match self.value_kind {
                    ValueKind::Wdl => {
                        let (a, b) = (v_raw[2 * s], v_raw[2 * s + 1]);
                        let m = a.max(b);
                        let (ea, eb) = ((a - m).exp(), (b - m).exp());
                        (2.0 * (eb / (ea + eb)) - 1.0, None)
                    }
                    ValueKind::Tanh => (v_raw[s].tanh(), None),
                    ValueKind::Margin => {
                        let (v, mv) = margin.as_ref().expect("Margin-Kopf")[s];
                        (v, Some(mv))
                    }
                };
                EntityOutput {
                    policy: policy[s * n_pol..(s + 1) * n_pol].to_vec(),
                    value,
                    points: p_raw[s].tanh(),
                    opp_points: None,
                    margin: margin_s,
                }
            })
            .collect()
    }

    /// Nur die Policy-Logits [n][policy_width] (Rumpf plus Policy-Kopf). Fuer den
    /// Akteur im Akteur/Kritiker-Netz; dieselbe Arithmetik wie die Policy in `forward`.
    fn policy_forward(&self, planes: &[&[f32]], flats: &[&[f32]]) -> Vec<f32> {
        let n = planes.len();
        assert_eq!(n, flats.len());
        if n == 0 {
            return Vec::new();
        }
        let shared = self.shared_features(planes, flats);
        self.policy_logits(&shared, n)
    }

    /// Policy-Kopf auf den Rumpf-Features `shared` [n][fusion3.n_out].
    fn policy_logits(&self, shared: &[f32], n: usize) -> Vec<f32> {
        let mut cur = shared.to_vec();
        for (li, l) in self.policy.iter().enumerate() {
            let mut nxt = vec![0.0f32; n * l.n_out];
            let act = if li + 1 < self.policy.len() { Act::Relu } else { Act::None };
            l.forward(&cur, n, &mut nxt, act);
            cur = nxt;
        }
        cur
    }

    /// Schritte 1-4 des Rechenwegs (Modulkopf): Rumpf-Features [n][fusion3.n_out]
    /// nach Fusion und ReLU, Eingang der Koepfe. `n >= 1`.
    ///
    /// 2026-12-04 (g2-b35) in `base_features` (bis zur Verkettung) und die Fusion hier
    /// zerlegt; dieselben Rechenschritte in derselben Reihenfolge auf denselben Puffern.
    fn shared_features(&self, planes: &[&[f32]], flats: &[&[f32]]) -> Vec<f32> {
        let n = planes.len();
        let fusion_in = self.base_features(planes, flats);
        let hs = self.fusion0.n_out;
        let mut h1 = vec![0.0f32; n * hs];
        self.fusion0.forward(&fusion_in, n, &mut h1, Act::Relu);
        let mut shared = vec![0.0f32; n * self.fusion3.n_out];
        self.fusion3.forward(&h1, n, &mut shared, Act::Relu);
        shared
    }

    /// Schritte 1-4 bis VOR die Fusion: Verkettung [n][36 d + flat_hidden] aus Abschluss-LN
    /// des Token-Rumpfs (Token-major) und Flach-Zweig nach ReLU. Eingang der Fusion, beim
    /// Zwei-Tuerme-Netz auch der Wert-Fusion und des points-Kopfs. `n >= 1`.
    fn base_features(&self, planes: &[&[f32]], flats: &[&[f32]]) -> Vec<f32> {
        self.base_features_with_prefix(planes, flats, false).0
    }

    /// Ein Pre-LN-Block auf `x` [n*36][d] an Ort und Stelle: x += Attn(LN1(x)); x += FFN(LN2(x)).
    /// 2026-12-08 (g2-b45) aus der Block-Schleife von `base_features` herausgezogen; dieselben
    /// Rechenschritte in derselben Reihenfolge.
    fn block_forward(&self, b: &Block, x: &mut [f32], n: usize, s: &mut BlockScratch) {
        let (d, rows) = (self.d, n * TOKENS);
        layer_norm(x, rows, d, &b.ln1_g, &b.ln1_b, &mut s.z);
        b.qkv.forward(&s.z, rows, &mut s.qkv, Act::None);
        for smp in 0..n {
            let q = &s.qkv[smp * TOKENS * 3 * d..(smp + 1) * TOKENS * 3 * d];
            let o = &mut s.att[smp * TOKENS * d..(smp + 1) * TOKENS * d];
            for h in 0..self.heads {
                attention_head(q, d, h, self.dk, self.scale, o);
            }
        }
        b.out.forward(&s.att, rows, &mut s.tmp, Act::None);
        x.iter_mut().zip(s.tmp.iter()).for_each(|(a, t)| *a += *t);
        layer_norm(x, rows, d, &b.ln2_g, &b.ln2_b, &mut s.z);
        let fh = b.ffn1.n_out;
        b.ffn1.forward(&s.z, rows, &mut s.hid[..rows * fh], Act::Relu);
        b.ffn2.forward(&s.hid[..rows * fh], rows, &mut s.tmp, Act::None);
        x.iter_mut().zip(s.tmp.iter()).for_each(|(a, t)| *a += *t);
    }

    /// g2-b45: Eingang der Wert-Fusion bei einem Netz mit Wert-Block: Wert-Block und seine
    /// Abschluss-Norm auf den Tokens `x` vor dem letzten Rumpf-Block [n*36][d], Token-Teil
    /// [36 d] je Zeile daraus, Flach-Teil aus der Basis `base` [n][36 d + flat_hidden]
    /// (`MosaicEntityTowersNet._base_and_value_input`).
    fn value_block_input(&self, vb: &ValueBlock, mut x: Vec<f32>, base: &[f32], n: usize) -> Vec<f32> {
        let (d, rows) = (self.d, n * TOKENS);
        let mut s = BlockScratch::new(rows, d, vb.block.ffn1.n_out);
        self.block_forward(&vb.block, &mut x, n, &mut s);
        layer_norm(&x, rows, d, &vb.norm_g, &vb.norm_b, &mut s.z);
        let fin = TOKENS * d + self.flat0.n_out;
        debug_assert_eq!(base.len(), n * fin);
        let mut out = base.to_vec();
        for smp in 0..n {
            out[smp * fin..smp * fin + TOKENS * d].copy_from_slice(&s.z[smp * TOKENS * d..(smp + 1) * TOKENS * d]);
        }
        out
    }

    /// `base_features` plus, mit `keep_prefix`, die Tokens VOR dem letzten Rumpf-Block
    /// [n*36][d] (Eingang des Wert-Blocks, g2-b45). Ohne `keep_prefix` `None` und dieselbe
    /// Arithmetik wie zuvor.
    fn base_features_with_prefix(
        &self,
        planes: &[&[f32]],
        flats: &[&[f32]],
        keep_prefix: bool,
    ) -> (Vec<f32>, Option<Vec<f32>>) {
        let n = planes.len();
        let (c, d) = (self.channels, self.d);
        let rows = n * TOKENS;
        // 1. Tokens [n*36][C]
        let mut tok = vec![0.0f32; rows * c];
        for (s, pl) in planes.iter().enumerate() {
            assert!(pl.len() >= c * TOKENS);
            for ch in 0..c {
                let src = &pl[ch * TOKENS..(ch + 1) * TOKENS];
                for t in 0..TOKENS {
                    tok[(s * TOKENS + t) * c + ch] = src[t];
                }
            }
        }
        // g2-b13: Spiegel der Umrechnung am Anfang des Python-`forward`
        // (Kanal 77 /6, Kanal 78 /3); bei `Legacy` ohne Wirkung.
        crate::input_rescale::rescale_entity_tokens(&mut tok, c, self.input_scaling);
        // Schritt B: die 16 Reihen-Kanaele aus ROHEN Planes/Flach hinter die C Kanaele jedes Tokens
        // (die Skalierung oben beruehrt nur Kanal 77/78 und die Buchungsspalten, keine Eingaenge der Rechnung).
        if self.row_info {
            let tc = c + crate::entity_row_info::ROW_INFO_CHANNELS;
            let mut ext = vec![0.0f32; rows * tc];
            for s in 0..n {
                for t in 0..TOKENS {
                    let (src, dst) = ((s * TOKENS + t) * c, (s * TOKENS + t) * tc);
                    ext[dst..dst + c].copy_from_slice(&tok[src..src + c]);
                }
                crate::entity_row_info::write_row_info(
                    planes[s],
                    flats[s],
                    self.flat_in,
                    &mut ext[s * TOKENS * tc..(s + 1) * TOKENS * tc],
                    tc,
                    c,
                );
            }
            tok = ext;
        }
        // 2. Einbettung + Position
        let mut x = vec![0.0f32; rows * d];
        self.embed.forward(&tok, rows, &mut x, Act::None);
        for s in 0..n {
            for (xv, pv) in x[s * TOKENS * d..(s + 1) * TOKENS * d].iter_mut().zip(self.pos.iter()) {
                *xv += *pv;
            }
        }
        // 3. Bloecke (g2-b45: mit `keep_prefix` vor dem letzten Block eine Kopie der Tokens)
        let ffn_hidden = self.blocks.iter().map(|b| b.ffn1.n_out).max().unwrap_or(0);
        let mut scratch = BlockScratch::new(rows, d, ffn_hidden);
        let mut prefix: Option<Vec<f32>> = None;
        let last = self.blocks.len().saturating_sub(1);
        for (bi, b) in self.blocks.iter().enumerate() {
            if keep_prefix && bi == last {
                prefix = Some(x.clone());
            }
            self.block_forward(b, &mut x, n, &mut scratch);
        }
        // 4. Abschluss-LN, direkt in den Fusions-Eingang [n][36d + flat_hidden]
        let fh = self.flat0.n_out;
        let fin = TOKENS * d + fh;
        let z = &mut scratch.z;
        layer_norm(&x, rows, d, &self.norm_g, &self.norm_b, z);
        // `fk` = Eingangsbreite von `flat0`: ohne Tiling-Modul gleich `flat_in`; mit Zusatzkanaelen
        // (D3) stehen die k Zusatzwerte HINTER den `flat_in` Werten und werden nicht umgerechnet.
        let fk = self.flat0.k;
        let mut flat_in = vec![0.0f32; n * fk];
        for (s, f) in flats.iter().enumerate() {
            let row = &mut flat_in[s * fk..(s + 1) * fk];
            row.copy_from_slice(&f[..fk]);
            // g2-b13: Buchungsspalten mal 100/12, nur in dieser Kopie; der
            // Margin-Kopf liest m_now aus den rohen `flats`.
            crate::input_rescale::rescale_entity_flat(&mut row[..self.flat_in], self.flat_in, self.input_scaling);
        }
        let mut fh_out = vec![0.0f32; n * fh];
        self.flat0.forward(&flat_in, n, &mut fh_out, Act::Relu);
        let mut fusion_in = vec![0.0f32; n * fin];
        for s in 0..n {
            fusion_in[s * fin..s * fin + TOKENS * d].copy_from_slice(&z[s * TOKENS * d..(s + 1) * TOKENS * d]);
            fusion_in[s * fin + TOKENS * d..(s + 1) * fin].copy_from_slice(&fh_out[s * fh..(s + 1) * fh]);
        }
        (fusion_in, prefix)
    }

    /// Margin-Kopf je Stichprobe: (`value`, Wertgroessen). `main_logits` [n][K] sind
    /// die Logits des Hauptausgangs. A1: Zeilen der Runde r = 1..4 lesen Block r (nur
    /// diese Zeilen werden durch den Block gerechnet), alle anderen den Hauptausgang
    /// (`Mosaic2DNet.margin_leaf_logits`). `shared` [n][hs] sind die Features, die die
    /// Rundenbloecke lesen (Einzelnetz: Fusions-Ausgang, hs = fusion3.n_out; Tuerme:
    /// Wert-Fusion).
    fn margin_forward(
        &self,
        m: &MarginHead,
        shared: &[f32],
        hs: usize,
        main_logits: &[f32],
        flats: &[&[f32]],
    ) -> Vec<(f32, MarginValues)> {
        let n = flats.len();
        let k = m.k_values.len();
        debug_assert_eq!(shared.len(), n * hs);
        // Block-Logits je Zeile (nur fuer Zeilen mit Block), sonst leer.
        let mut block_of_row: Vec<Option<u8>> = vec![None; n];
        let mut block_logits: Vec<f32> = Vec::new();
        if let Some(blocks) = &m.round_blocks {
            let rounds: Vec<f32> = flats.iter().map(|f| round_from_flat(f)).collect();
            block_logits = vec![0.0f32; n * k];
            for (bi, blk) in blocks.iter().enumerate() {
                let r = (bi + 1) as f32;
                let rows: Vec<usize> = (0..n).filter(|&s| rounds[s] == r).collect();
                if rows.is_empty() {
                    continue;
                }
                let mut sub = vec![0.0f32; rows.len() * hs];
                for (j, &s) in rows.iter().enumerate() {
                    sub[j * hs..(j + 1) * hs].copy_from_slice(&shared[s * hs..(s + 1) * hs]);
                }
                let mut a = vec![0.0f32; rows.len() * blk.l1.n_out];
                blk.l1.forward(&sub, rows.len(), &mut a, Act::Relu);
                // Rohausgabe: K Logits (frei) bzw. P Parameter je Zeile (par.10).
                let width = blk.l2.n_out;
                let mut o = vec![0.0f32; rows.len() * width];
                blk.l2.forward(&a, rows.len(), &mut o, Act::None);
                for (j, &s) in rows.iter().enumerate() {
                    block_of_row[s] = Some((bi + 1) as u8);
                    let dst = &mut block_logits[s * k..(s + 1) * k];
                    match m.block_form.n_params() {
                        None => dst.copy_from_slice(&o[j * k..(j + 1) * k]),
                        Some(p) => parametric_margin_logits(&o[j * p..(j + 1) * p], m.block_form, &m.k_values, dst),
                    }
                }
            }
        }
        (0..n)
            .map(|s| {
                // Rohe Flachwerte (`flats`, nicht die umgerechnete Kopie aus `forward`).
                let m_now = margin_now_from_flat(flats[s], self.flat_in);
                let main = &main_logits[s * k..(s + 1) * k];
                let (p_main, eu_main) = margin_values(main, &m.k_values, m_now, m.residual);
                let (p_leaf, eu_leaf) = match block_of_row[s] {
                    Some(_) => margin_values(&block_logits[s * k..(s + 1) * k], &m.k_values, m_now, m.residual),
                    None => (p_main, eu_main),
                };
                // par.5d: Momente aus genau den Logits, die `value_p` liest (A1:
                // Block der Runde, sonst Hauptausgang). Ohne die Ausgaenge im
                // Graphen keine Rechnung.
                let moments = m.moments.then(|| {
                    let leaf_logits = match block_of_row[s] {
                        Some(_) => &block_logits[s * k..(s + 1) * k],
                        None => main,
                    };
                    margin_moments(leaf_logits, &m.k_values, m_now, m.residual)
                });
                let v = match m.leaf {
                    MarginLeaf::P => p_leaf,
                    MarginLeaf::Eu => eu_leaf,
                };
                (
                    2.0 * v - 1.0,
                    MarginValues {
                        value_p: p_leaf,
                        value_eu: eu_leaf,
                        value_p_main: p_main,
                        value_eu_main: eu_main,
                        round_block: block_of_row[s],
                        moments,
                    },
                )
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Kleiner deterministischer Zufall (xorshift), ohne Abhaengigkeit von rand-Versionen.
    fn rnd(seed: &mut u64) -> f32 {
        *seed ^= *seed << 13;
        *seed ^= *seed >> 7;
        *seed ^= *seed << 17;
        ((*seed >> 40) as f32 / (1u64 << 24) as f32) * 2.0 - 1.0
    }

    fn naive_linear(x: &[f32], m: usize, k: usize, w_in_out: &[f32], n: usize, b: &[f32], relu: bool) -> Vec<f32> {
        let mut y = vec![0.0f32; m * n];
        for r in 0..m {
            for o in 0..n {
                let mut acc = b[o] as f64;
                for i in 0..k {
                    acc += x[r * k + i] as f64 * w_in_out[i * n + o] as f64;
                }
                let v = acc as f32;
                y[r * n + o] = if relu { v.max(0.0) } else { v };
            }
        }
        y
    }

    #[test]
    fn linear_kernel_matches_naive_for_odd_shapes() {
        let mut seed = 0x1234_5678_9abc_def1u64;
        for &(m, k, n) in &[(1usize, 7usize, 5usize), (3, 79, 48), (36, 48, 144), (5, 33, 415), (8, 512, 64), (37, 96, 48)] {
            let x: Vec<f32> = (0..m * k).map(|_| rnd(&mut seed)).collect();
            let w: Vec<f32> = (0..k * n).map(|_| rnd(&mut seed)).collect();
            let b: Vec<f32> = (0..n).map(|_| rnd(&mut seed)).collect();
            let lin = Linear::from_in_out(&w, k, n, &b);
            for relu in [false, true] {
                let want = naive_linear(&x, m, k, &w, n, &b, relu);
                let act = if relu { Act::Relu } else { Act::None };
                let mut got = vec![0.0f32; m * n];
                lin.forward(&x, m, &mut got, act);
                let mut got_s = vec![0.0f32; m * n];
                lin.forward_scalar(&x, m, &mut got_s, act);
                for i in 0..m * n {
                    assert!((got[i] - want[i]).abs() < 1e-4 * (1.0 + want[i].abs()), "{m}x{k}x{n} [{i}] {} vs {}", got[i], want[i]);
                    assert!((got_s[i] - want[i]).abs() < 1e-4 * (1.0 + want[i].abs()));
                }
            }
        }
    }

    #[test]
    fn from_out_in_is_the_transpose_of_from_in_out() {
        let mut seed = 99u64;
        let (k, n) = (11usize, 19usize);
        let w_io: Vec<f32> = (0..k * n).map(|_| rnd(&mut seed)).collect();
        let mut w_oi = vec![0.0f32; k * n];
        for i in 0..k {
            for o in 0..n {
                w_oi[o * k + i] = w_io[i * n + o];
            }
        }
        let b = vec![0.5f32; n];
        let a = Linear::from_in_out(&w_io, k, n, &b);
        let c = Linear::from_out_in(&w_oi, n, k, &b);
        assert_eq!(a.packed, c.packed);
    }

    #[test]
    fn attention_kernel_matches_scalar_reference() {
        let mut seed = 0xfeed_beefu64;
        let (d, heads) = (48usize, 4usize);
        let dk = d / heads;
        let qkv: Vec<f32> = (0..TOKENS * 3 * d).map(|_| rnd(&mut seed) * 2.0).collect();
        let scale = (dk as f32).powf(-0.5);
        let mut a = vec![0.0f32; TOKENS * d];
        let mut b = vec![0.0f32; TOKENS * d];
        for h in 0..heads {
            attention_head(&qkv, d, h, dk, scale, &mut a);
            attention_head_scalar(&qkv, d, h, dk, scale, &mut b);
        }
        for i in 0..a.len() {
            assert!((a[i] - b[i]).abs() < 1e-5, "[{i}] {} vs {}", a[i], b[i]);
        }
    }

    #[cfg(target_arch = "x86_64")]
    #[test]
    fn exp_approximation_is_accurate_on_softmax_range() {
        if !avx2_available() {
            return;
        }
        let mut worst = 0.0f32;
        let mut x = -30.0f32;
        while x <= 0.0 {
            let xs = [x, x + 0.01, x + 0.02, x + 0.03, x + 0.04, x + 0.05, x + 0.06, x + 0.07];
            let got = avx2::exp256_for_test(xs);
            for (g, &xi) in got.iter().zip(xs.iter()) {
                let want = xi.exp();
                worst = worst.max((g - want).abs() / want.max(1e-30));
            }
            x += 0.08;
        }
        assert!(worst < 1e-6, "relativer Fehler {worst}");
    }

    /// Synthetische Merkmalszeilen (Planes-Teil mit `NUM_PLANES_VALUES` Werten, dann der
    /// Flachteil) in [0, 1), deterministisch; `rounds[i]` setzt, falls `Some`, den
    /// Rundenwert im Flachvektor (Index 0, `round_number / 6`, features.rs:1299).
    fn synthetic_rows(net: &crate::net::Net, seed: u64, rounds: &[Option<u32>]) -> Vec<Vec<f32>> {
        let crate::net::InputLayout::PlanesPlusFlat { flat, .. } = net.layout() else {
            panic!("kein Entity-Layout");
        };
        let src = crate::features::NUM_PLANES_VALUES;
        let mut s = seed;
        rounds
            .iter()
            .map(|r| {
                let mut row: Vec<f32> = (0..src + flat).map(|_| (rnd(&mut s) + 1.0) * 0.5).collect();
                if let Some(r) = r {
                    row[src + MARGIN_FLAT_ROUND_INDEX] = *r as f32 / MARGIN_FLAT_ROUND_SCALE;
                }
                row
            })
            .collect()
    }

    /// Werkzeug, kein Regressionstest (`--ignored`): schreibt die nativen Ausgaben
    /// (policy, value, points, opp_points) eines Modells BITGENAU (f32-Bits hex) in die
    /// Datei `MOSAIC_NATIVE_DUMP`, Modell `MOSAIC_NATIVE_DUMP_MODEL` (Default
    /// `alphazero_g1-b04_brierbest.onnx` unter models/). Zweck: Bitgleichheit des
    /// WDL-Pfads vor und nach einem Umbau belegen (M2, 2026-12-02: einmal vor, einmal
    /// nach dem Einbau des Margin-Kopfs gelaufen, Dateien verglichen). 64 Zeilen, je
    /// einzeln und in Bloecken zu 8.
    #[test]
    #[ignore]
    fn dump_native_outputs_for_bit_comparison() {
        let Ok(out_path) = std::env::var("MOSAIC_NATIVE_DUMP") else {
            panic!("MOSAIC_NATIVE_DUMP nicht gesetzt");
        };
        let model = std::env::var("MOSAIC_NATIVE_DUMP_MODEL")
            .unwrap_or_else(|_| "alphazero_g1-b04_brierbest.onnx".to_string());
        let path = crate::net::test_model_path(&model);
        let net = crate::net::Net::load_auto_forcing_native(path.to_str().unwrap()).expect("laden");
        let rows = synthetic_rows(&net, 0x5eed_0001, &[None; 64]);
        let refs: Vec<&[f32]> = rows.iter().map(|v| v.as_slice()).collect();
        let mut text = String::new();
        let mut emit = |r: &crate::net::ExRow| {
            for part in [&r.0, &r.1, &r.3, &r.4] {
                for v in part.iter() {
                    text.push_str(&format!("{:08x} ", v.to_bits()));
                }
                text.push('|');
            }
            text.push('\n');
        };
        for r in &refs {
            emit(&net.eval_batch_ex(&[r]).expect("eval").remove(0));
        }
        for chunk in refs.chunks(8) {
            for r in net.eval_batch_ex(chunk).expect("eval") {
                emit(&r);
            }
        }
        std::fs::write(&out_path, text).expect("schreiben");
    }

    // ── Ast M, Stufe M2: Margin-Kopf ────────────────────────────────────────

    #[test]
    fn margin_values_match_hand_computation() {
        // Drei Bereiche k = -1, 0, 1, Logits so, dass p = (0,2, 0,3, 0,5).
        let k = [-1.0f32, 0.0, 1.0];
        let p = [0.2f32, 0.3, 0.5];
        let logits: Vec<f32> = p.iter().map(|v| v.ln() + 3.0).collect();
        let sig = |x: f32| 1.0 / (1.0 + (-0.25 * x).exp());
        // Endmargin-Kopf (r = 0): x = k; Gleichstand x = 0 zaehlt halb.
        let (vp, veu) = margin_values(&logits, &k, 7.0, 0.0);
        assert!((vp - (0.5 + 0.5 * 0.3)).abs() < 1e-6, "{vp}");
        let want_eu: f32 = p.iter().zip(k.iter()).map(|(p, x)| p * sig(*x)).sum();
        assert!((veu - want_eu).abs() < 1e-6, "{veu} vs {want_eu}");
        // Rest-Kopf (r = 1): x = m_now + k, m_now = -1 -> x = -2, -1, 0.
        let (vp, veu) = margin_values(&logits, &k, -1.0, 1.0);
        assert!((vp - 0.5 * 0.5).abs() < 1e-6, "{vp}");
        let want_eu: f32 = p.iter().zip(k.iter()).map(|(p, x)| p * sig(*x - 1.0)).sum();
        assert!((veu - want_eu).abs() < 1e-6);
    }

    /// par.5d: E[x] und E[x^2] mit denselben x_k wie `margin_values` (Endmargin-
    /// und Rest-Kopf), von Hand nachgerechnet.
    #[test]
    fn margin_moments_match_hand_computation() {
        let k = [-1.0f32, 0.0, 1.0];
        let p = [0.2f32, 0.3, 0.5];
        let logits: Vec<f32> = p.iter().map(|v| v.ln() + 3.0).collect();
        // Endmargin-Kopf (r = 0): x = k, m_now wirkt nicht.
        let (m1, m2) = margin_moments(&logits, &k, 7.0, 0.0);
        assert!((m1 - 0.3).abs() < 1e-6, "{m1}");
        assert!((m2 - 0.7).abs() < 1e-6, "{m2}");
        // Rest-Kopf (r = 1): x = m_now + k = 9, 10, 11.
        let (m1, m2) = margin_moments(&logits, &k, 10.0, 1.0);
        assert!((m1 - (0.2 * 9.0 + 0.3 * 10.0 + 0.5 * 11.0)).abs() < 1e-5, "{m1}");
        assert!((m2 - (0.2 * 81.0 + 0.3 * 100.0 + 0.5 * 121.0)).abs() < 1e-4, "{m2}");
    }

    /// par.5d: mit `moments` traegt jede Zeile (E[x], E[x^2]) der Logits, die
    /// `value_p` liest; alle uebrigen Ausgaben bleiben BITGLEICH zum Lauf ohne
    /// Momente (Bestandsnetz). Gleiches Netz wie
    /// `towers_margin_blocks_read_the_value_tower` (Bloecke R1..R4 plus Hauptausgang).
    #[test]
    fn margin_moments_leave_other_outputs_bit_identical() {
        let flat_in = 150;
        let single = synthetic_entity_net_with_flat(0x70e5_0101, flat_in);
        let k_bins = 5;
        let mut t = towers_from(&single, 0x70e5_0102, 5, k_bins);
        let mut s = 0x70e5_0103u64;
        t.value_kind = ValueKind::Margin;
        t.margin = Some(MarginHead {
            k_values: vec![-2.0, -1.0, 0.0, 1.0, 2.0],
            form: ValueHeadForm::Free,
            block_form: ValueHeadForm::Free,
            residual: 1.0,
            leaf: MarginLeaf::P,
            round_blocks: Some((0..MARGIN_ROUND_BLOCKS).map(|_| rand_head2(&mut s, 5, 4, k_bins)).collect()),
            moments: false,
        });
        let mut with = t.clone();
        with.margin.as_mut().unwrap().moments = true;
        let rounds = [1u32, 2, 3, 4, 5, 0];
        let (planes, flats) = towers_rows(0x70e5_0105, rounds.len(), flat_in, &rounds);
        let pr: Vec<&[f32]> = planes.iter().map(|v| v.as_slice()).collect();
        let fr: Vec<&[f32]> = flats.iter().map(|v| v.as_slice()).collect();
        let base = t.forward(&pr, &fr);
        let got = with.forward(&pr, &fr);
        for i in 0..rounds.len() {
            let (mb, mg) = (base[i].margin.unwrap(), got[i].margin.unwrap());
            assert_eq!(mb.moments, None, "Zeile {i}: ohne Ausgaenge keine Momente");
            let (m1, m2) = mg.moments.expect("Momente");
            assert_eq!(MarginValues { moments: None, ..mg }, mb, "Zeile {i}: Wertgroessen bitgleich");
            assert_eq!(got[i].value.to_bits(), base[i].value.to_bits(), "Zeile {i}: value bitgleich");
            assert_eq!(got[i].policy, base[i].policy);
            assert_eq!(got[i].points.to_bits(), base[i].points.to_bits());
            // Varianz nicht negativ; E[x] liegt im Wertebereich m_now + [-2, 2].
            assert!(m2 + 1e-4 >= m1 * m1, "Zeile {i}: E[x^2] {m2} < E[x]^2 {}", m1 * m1);
            let m_now = margin_now_from_flat(fr[i], flat_in);
            assert!(m1 >= m_now - 2.0 - 1e-4 && m1 <= m_now + 2.0 + 1e-4, "Zeile {i}: E[x] {m1}, m_now {m_now}");
            // V_P = P(x > 0) + 0,5 P(x = 0) und E[x] aus derselben Verteilung: bei
            // x_k alle > 0 ist V_P = 1 und E[x] > 0, bei allen < 0 umgekehrt.
            if m_now - 2.0 > 0.0 {
                assert!(m1 > 0.0 && (mg.value_p - 1.0).abs() < 1e-6);
            } else if m_now + 2.0 < 0.0 {
                assert!(m1 < 0.0 && mg.value_p.abs() < 1e-6);
            }
        }
    }

    /// S4-Variante ohne Loeser-Werte: der Gegner-Punktestand steht eine Stelle frueher
    /// (139), der Ego-Punktestand bleibt bei 88; die Buchungsspalten liegen wie immer
    /// an den letzten zwei Stellen der Modellbreite (796 + 2 = 798).
    #[test]
    fn margin_now_reads_the_solver_free_layout() {
        let mut flat = vec![0.0f32; 798];
        flat[MARGIN_FLAT_EGO_SCORE_INDEX] = 0.17;
        flat[MARGIN_FLAT_OPP_SCORE_INDEX - 1] = 0.29;
        flat[MARGIN_FLAT_OPP_SCORE_INDEX] = 0.99; // Bestandsstelle: darf nicht gelesen werden
        flat[796] = -0.06;
        flat[797] = -0.02;
        assert_eq!(margin_now_from_flat(&flat, 796), -12.0, "796 ist keine Buchungs-Breite");
        assert_eq!(margin_now_from_flat(&flat, 798), -16.0, "798 = 796 + Buchung");
        // Bestandsbreite: unveraendert die Stelle 140.
        assert_eq!(margin_now_from_flat(&flat, 888), 17.0 - 99.0);
    }

    #[test]
    fn flat_readers_round_like_torch() {
        let mut flat = vec![0.0f32; 200];
        flat[MARGIN_FLAT_ROUND_INDEX] = 3.0 / 6.0;
        flat[MARGIN_FLAT_EGO_SCORE_INDEX] = 0.17;
        flat[MARGIN_FLAT_OPP_SCORE_INDEX] = 0.29;
        assert_eq!(round_from_flat(&flat), 3.0);
        assert_eq!(margin_now_from_flat(&flat, 888), -12.0);
        // Ohne Buchungs-Breite bleiben die letzten Werte ungelesen.
        let mut long = vec![0.0f32; 890];
        long[MARGIN_FLAT_EGO_SCORE_INDEX] = 0.17;
        long[MARGIN_FLAT_OPP_SCORE_INDEX] = 0.29;
        long[888] = -0.06;
        long[889] = -0.02;
        assert_eq!(margin_now_from_flat(&long, 888), -12.0);
        // Buchungs-Breite 890 (par.6c): (17 - 6) - (29 - 2) = -16.
        assert_eq!(margin_now_from_flat(&long, 890), -16.0);
        // 920 = Chip-Gedaechtnis + Buchung: die Buchung steht an 918/919.
        let mut chip = vec![0.0f32; 920];
        chip[MARGIN_FLAT_EGO_SCORE_INDEX] = 0.17;
        chip[MARGIN_FLAT_OPP_SCORE_INDEX] = 0.29;
        chip[918] = -0.12;
        assert_eq!(margin_now_from_flat(&chip, 920), -24.0);
        assert_eq!(margin_now_from_flat(&chip, 918), -12.0, "918 ist keine Buchungs-Breite");
        // Gleichstand zur geraden Zahl wie ONNX Round / torch.round.
        assert_eq!(round_half_even(2.5), 2.0);
        assert_eq!(round_half_even(-0.5), 0.0);
        assert_eq!(round_half_even(3.5), 4.0);
    }

    /// g2-b13: `forward` rechnet die Buchung nur in seiner Kopie des
    /// Flachvektors um (`input_rescale::rescale_entity_flat`), m_now liest die
    /// rohen `flats`. Unter `v1` bleibt m_now darum gleich dem Bestand; laese der
    /// Kopf die umgerechnete Kopie, kaeme ein falscher Wert heraus (hier -45).
    #[test]
    fn margin_now_reads_raw_flats_under_rescale_v1() {
        use crate::input_rescale::{rescale_entity_flat, InputScaling};
        let mut raw = vec![0.0f32; 890];
        raw[MARGIN_FLAT_EGO_SCORE_INDEX] = 0.17;
        raw[MARGIN_FLAT_OPP_SCORE_INDEX] = 0.29;
        raw[888] = -0.06;
        raw[889] = -0.02;
        let legacy = margin_now_from_flat(&raw, 890);
        assert_eq!(legacy, -16.0);
        // Kopie wie in `forward`: rohe Werte bleiben unberuehrt.
        let mut copy = raw.clone();
        rescale_entity_flat(&mut copy, 890, InputScaling::RescaleV1);
        assert_eq!(margin_now_from_flat(&raw, 890), legacy, "m_now unter v1 = Bestand");
        assert!((copy[888] - (-0.5)).abs() < 1e-6 && (copy[889] - (-2.0 / 12.0)).abs() < 1e-6);
        // Die Falle: (17 - 50) - (29 - 17) = -45.
        assert_eq!(margin_now_from_flat(&copy, 890), -45.0);
    }

    /// Margin-Netze im Baum (models/, nicht getrackt), Paritaet gegen tract. Ignoriert,
    /// weil die Dateien nicht zum Fixture-Bestand gehoeren; Aufruf mit `--ignored`
    /// (M2-Bau 2026-12-02 so gelaufen, siehe PREREG_entity_value_target.md "Bau M2").
    const MARGIN_TEST_NETS: [&str; 3] = [
        "alphazero_g1-b28.onnx",
        "alphazero_g1-b37.onnx",
        "alphazero_g1-b18.onnx",
    ];

    /// Zustand der Runde `r` mit Punktestaenden `scores` (Ego = Spieler 0 am Zug).
    fn state_in_round(r: u32, scores: [i32; 2], seed: u64) -> crate::state::GameState {
        use rand::SeedableRng;
        let mut rng = rand::rngs::StdRng::seed_from_u64(seed);
        let mut st = crate::state::setup_new_game(["A".into(), "B".into()], 0, &mut rng);
        st.round_number = r;
        st.players[0].score = scores[0];
        st.players[1].score = scores[1];
        st
    }

    /// Native Wertgroessen gegen die gleichnamigen tract-Ausgaenge (value, value_p,
    /// value_eu, bei A1 value_p_main/value_eu_main) auf synthetischen Zeilen (Runden 0..6)
    /// und auf Spielzustaenden der Runden 1..5. Toleranz 1e-3 absolut wie die
    /// Lade-Selbstpruefung (`ENTITY_NATIVE_SELFCHECK_TOL`, net.rs).
    #[test]
    #[ignore]
    fn margin_native_matches_tract_on_real_nets() {
        for name in MARGIN_TEST_NETS {
            let path = crate::net::test_model_path(name);
            let path = path.to_str().unwrap();
            let net = crate::net::Net::load_auto_forcing_native(path).expect("laden");
            let nat = net.native().expect("nativ");
            assert!(nat.has_margin_head(), "{name}: kein Margin-Kopf erkannt");
            let mut rows = synthetic_rows(&net, 0x5eed_0002, &[Some(0), Some(1), Some(2), Some(3), Some(4), Some(5), Some(6), None]);
            for (i, r) in (1..=5u32).enumerate() {
                let st = state_in_round(r, [12 + i as i32, 7], 40 + r as u64);
                rows.push(crate::features::features_for_net(&net, &st));
            }
            let refs: Vec<&[f32]> = rows.iter().map(|v| v.as_slice()).collect();
            let mut worst: Vec<(&str, f32)> = Vec::new();
            for chunk in refs.chunks(4) {
                let want = crate::net::tract_named_outputs_for_test(path, chunk).expect("tract");
                let get = |n: &str| want.iter().find(|(k, _)| k == n).map(|(_, v)| v.clone());
                let got = crate::net::native_outputs_for(nat, net.layout(), chunk).expect("nativ");
                let mut cmp = |field: &'static str, native: Vec<f32>| {
                    let t = get(field).unwrap_or_else(|| panic!("{name}: Ausgang {field} fehlt"));
                    assert_eq!(t.len(), native.len(), "{name} {field}");
                    for (a, b) in t.iter().zip(native.iter()) {
                        assert!((a - b).abs() <= 1e-3, "{name} {field}: tract {a} nativ {b}");
                        match worst.iter_mut().find(|(f, _)| *f == field) {
                            Some(w) => w.1 = w.1.max((a - b).abs()),
                            None => worst.push((field, (a - b).abs())),
                        }
                    }
                };
                cmp("value", got.iter().map(|o| o.value).collect());
                cmp("value_p", got.iter().map(|o| o.margin.unwrap().value_p).collect());
                cmp("value_eu", got.iter().map(|o| o.margin.unwrap().value_eu).collect());
                if nat.has_round_blocks() {
                    cmp("value_p_main", got.iter().map(|o| o.margin.unwrap().value_p_main).collect());
                    cmp("value_eu_main", got.iter().map(|o| o.margin.unwrap().value_eu_main).collect());
                }
            }
            eprintln!("[M2-Paritaet] {name}: {} -- max. Abweichung {worst:?}", nat.describe());
        }
    }

    /// S0 (par.4k (6), Pflichtpunkte M2): `value_select_win_prob` liest bei einem
    /// A1-Netz in Runde r = 1..4 Block r und in R5 den Hauptausgang, also dieselbe
    /// Groesse wie das Suchblatt (`(value + 1) / 2`, net_mcts.rs `value_to_win_prob`).
    #[test]
    #[ignore]
    fn s0_reads_the_round_block_of_the_leaf() {
        let path = crate::net::test_model_path("alphazero_g1-b37.onnx");
        let net = crate::net::Net::load_auto_forcing_native(path.to_str().unwrap()).expect("laden");
        let nat = net.native().expect("nativ");
        assert!(nat.has_round_blocks());
        let mut block_differs = false;
        for r in 1..=5u32 {
            let st = state_in_round(r, [15, 9], 70 + r as u64);
            let feats = crate::features::features_for_net(&net, &st);
            let o = crate::net::native_outputs_for(nat, net.layout(), &[&feats]).expect("nativ").remove(0);
            let m = o.margin.expect("Margin");
            assert_eq!(m.round_block, if r <= 4 { Some(r as u8) } else { None }, "Runde {r}");
            let leaf_v = match nat.margin_leaf().unwrap() {
                MarginLeaf::P => m.value_p,
                MarginLeaf::Eu => m.value_eu,
            } as f64;
            let s0 = crate::self_play::value_select_win_prob(&net, &st, st.current_player);
            assert!((s0 - leaf_v).abs() < 1e-6, "Runde {r}: S0 {s0} gegen Blatt {leaf_v}");
            if r <= 4 && (m.value_p - m.value_p_main).abs() > 1e-4 {
                block_differs = true;
            }
        }
        assert!(block_differs, "kein Block weicht vom Hauptausgang ab -- liest S0 wirklich den Block?");
    }

    #[test]
    fn layer_norm_normalizes_rows() {
        let x: Vec<f32> = (0..96).map(|i| i as f32 * 0.1).collect();
        let g = vec![1.0f32; 48];
        let b = vec![0.0f32; 48];
        let mut o = vec![0.0f32; 96];
        layer_norm(&x, 2, 48, &g, &b, &mut o);
        for r in 0..2 {
            let row = &o[r * 48..(r + 1) * 48];
            let mean: f32 = row.iter().sum::<f32>() / 48.0;
            let var: f32 = row.iter().map(|v| (v - mean) * (v - mean)).sum::<f32>() / 48.0;
            assert!(mean.abs() < 1e-5 && (var - 1.0).abs() < 1e-3, "mean {mean} var {var}");
        }
    }

    // ── Akteur/Kritiker (g2-b30) ────────────────────────────────────────────

    fn rand_vec(seed: &mut u64, len: usize, scale: f32, offset: f32) -> Vec<f32> {
        (0..len).map(|_| offset + scale * rnd(seed)).collect()
    }

    fn rand_linear(seed: &mut u64, k: usize, n: usize) -> Linear {
        let w = rand_vec(seed, k * n, 0.3, 0.0);
        let b = rand_vec(seed, n, 0.1, 0.0);
        Linear::from_in_out(&w, k, n, &b)
    }

    fn rand_head2(seed: &mut u64, k: usize, hidden: usize, n_out: usize) -> Head2 {
        Head2 { l1: rand_linear(seed, k, hidden), l2: rand_linear(seed, hidden, n_out) }
    }

    /// Zufaelliger Pre-LN-Block der Breite `d` (FFN 2 d); Ziehfolge wie frueher inline in
    /// `synthetic_entity_net_with_flat`.
    fn rand_block(s: &mut u64, d: usize) -> Block {
        Block {
            ln1_g: rand_vec(s, d, 0.1, 1.0),
            ln1_b: rand_vec(s, d, 0.1, 0.0),
            qkv: rand_linear(s, d, 3 * d),
            out: rand_linear(s, d, d),
            ln2_g: rand_vec(s, d, 0.1, 1.0),
            ln2_b: rand_vec(s, d, 0.1, 0.0),
            ffn1: rand_linear(s, d, 2 * d),
            ffn2: rand_linear(s, 2 * d, d),
        }
    }

    /// Kleines synthetisches Entity-Netz (C=3, d=8, 2 Koepfe, 1 Block, flach 5,
    /// Policy 11, tanh-Wertkopf, opp_points-Kopf), ohne Modelldatei.
    fn synthetic_entity_net(seed: u64) -> EntityNet {
        synthetic_entity_net_with_flat(seed, 5)
    }

    /// Wie `synthetic_entity_net`, mit Flach-Breite `flat_in` (der Margin-Kopf liest
    /// Flachindex 140, braucht also `flat_in > 140`).
    fn synthetic_entity_net_with_flat(seed: u64, flat_in: usize) -> EntityNet {
        let mut s = seed;
        let (c, d, heads, fh, hs, n_pol) = (3usize, 8usize, 2usize, 6usize, 7usize, 11usize);
        let dk = d / heads;
        let block = rand_block(&mut s, d);
        EntityNet {
            channels: c,
            d,
            heads,
            dk,
            scale: (dk as f32).powf(-0.5),
            flat_in,
            embed: rand_linear(&mut s, c, d),
            pos: rand_vec(&mut s, TOKENS * d, 0.1, 0.0),
            blocks: vec![block],
            norm_g: rand_vec(&mut s, d, 0.1, 1.0),
            norm_b: rand_vec(&mut s, d, 0.1, 0.0),
            flat0: rand_linear(&mut s, flat_in, fh),
            fusion0: rand_linear(&mut s, TOKENS * d + fh, hs),
            fusion3: rand_linear(&mut s, hs, hs),
            policy: vec![rand_linear(&mut s, hs, 9), rand_linear(&mut s, 9, n_pol)],
            value: rand_head2(&mut s, hs, 4, 1),
            value_kind: ValueKind::Tanh,
            margin: None,
            points: rand_head2(&mut s, hs, 4, 1),
            opp_points: Some(rand_head2(&mut s, hs, 4, 1)),
            input_scaling: crate::input_rescale::InputScaling::Legacy,
            policy_net: None,
            policy_only: false,
            value_tower: None,
            tiling: None,
            row_info: false,
        }
    }

    /// Akteur so, wie `load_actor_critic` ihn baut: nur Rumpf und Policy.
    fn as_policy_only(mut net: EntityNet) -> EntityNet {
        net.value = Head2::placeholder();
        net.points = Head2::placeholder();
        net.opp_points = None;
        net.policy_only = true;
        net
    }

    /// Kritiker so, wie `load_actor_critic` ihn baut: ohne eigenen Policy-Kopf.
    fn without_policy(mut net: EntityNet) -> EntityNet {
        net.policy = Vec::new();
        net
    }

    #[test]
    fn node_scope_maps_prefix_to_torch_module_scope() {
        assert_eq!(node_scope(""), "");
        assert_eq!(node_scope(ACTOR_PREFIX), "/actor/");
        assert_eq!(node_scope(CRITIC_PREFIX), "/critic/");
    }

    /// Policy bitgleich zum Akteur allein, value/points/opp_points bitgleich zum
    /// Kritiker allein (dieselbe Arithmetik, nur anders zusammengesteckt).
    #[test]
    fn actor_critic_forward_takes_policy_from_actor_and_rest_from_critic() {
        let actor = synthetic_entity_net(0xa11c_e001);
        let critic = synthetic_entity_net(0xc0de_c002);
        let ac = EntityNet::combine_actor_critic(as_policy_only(actor.clone()), without_policy(critic.clone()))
            .expect("zusammenstecken");
        assert!(ac.is_actor_critic());
        assert!(ac.has_opp_head());
        assert!(ac.describe().starts_with("Akteur/Kritiker"), "{}", ac.describe());
        let mut s = 0x5eed_ac01u64;
        let planes: Vec<Vec<f32>> = (0..3).map(|_| rand_vec(&mut s, 3 * TOKENS, 0.5, 0.5)).collect();
        let flats: Vec<Vec<f32>> = (0..3).map(|_| rand_vec(&mut s, 5, 0.5, 0.5)).collect();
        let pr: Vec<&[f32]> = planes.iter().map(|v| v.as_slice()).collect();
        let fr: Vec<&[f32]> = flats.iter().map(|v| v.as_slice()).collect();
        let got = ac.forward(&pr, &fr);
        let want_a = actor.forward(&pr, &fr);
        let want_c = critic.forward(&pr, &fr);
        assert_eq!(got.len(), 3);
        let mut policy_differs = false;
        for i in 0..3 {
            assert_eq!(got[i].policy, want_a[i].policy, "Zeile {i}: Policy nicht die des Akteurs");
            assert_eq!(got[i].value.to_bits(), want_c[i].value.to_bits(), "Zeile {i}: value");
            assert_eq!(got[i].points.to_bits(), want_c[i].points.to_bits(), "Zeile {i}: points");
            assert_eq!(got[i].opp_points.map(f32::to_bits), want_c[i].opp_points.map(f32::to_bits), "Zeile {i}: opp_points");
            assert_eq!(got[i].margin, None);
            if got[i].policy != want_c[i].policy {
                policy_differs = true;
            }
        }
        assert!(policy_differs, "Akteur und Kritiker liefern dieselbe Policy -- Test ohne Aussage");
        // Batch und Einzelzeile geben dieselbe Policy (Batch = Zeilen nebeneinander).
        let one = ac.forward(&pr[1..2], &fr[1..2]);
        for (a, b) in one[0].policy.iter().zip(got[1].policy.iter()) {
            assert!((a - b).abs() < 1e-5, "{a} vs {b}");
        }
    }

    #[test]
    fn combine_actor_critic_rejects_mismatches() {
        let actor = synthetic_entity_net(1);
        let critic = synthetic_entity_net(2);
        // Eingangsfassung verschieden.
        let mut a = as_policy_only(actor.clone());
        a.input_scaling = crate::input_rescale::InputScaling::RescaleV1;
        assert!(EntityNet::combine_actor_critic(a, without_policy(critic.clone())).is_err());
        // Flachbreite verschieden.
        let mut a = as_policy_only(actor.clone());
        a.flat_in += 1;
        assert!(EntityNet::combine_actor_critic(a, without_policy(critic.clone())).is_err());
        // Kritiker mit eigener Policy.
        assert!(EntityNet::combine_actor_critic(as_policy_only(actor.clone()), critic.clone()).is_err());
        // Akteur ohne Policy.
        let a = without_policy(as_policy_only(actor.clone()));
        assert!(EntityNet::combine_actor_critic(a, without_policy(critic.clone())).is_err());
        // Rollen vertauscht (Akteur nicht als reines Policy-Netz geladen).
        assert!(EntityNet::combine_actor_critic(actor.clone(), without_policy(critic.clone())).is_err());
        // Passend.
        assert!(EntityNet::combine_actor_critic(as_policy_only(actor), without_policy(critic)).is_ok());
    }

    #[test]
    #[should_panic(expected = "reinen Policy-Netz")]
    fn forward_on_policy_only_net_panics() {
        let a = as_policy_only(synthetic_entity_net(3));
        let planes = vec![0.5f32; 3 * TOKENS];
        let flats = vec![0.5f32; 5];
        let _ = a.forward(&[planes.as_slice()], &[flats.as_slice()]);
    }

    // ── Zwei-Tuerme-Netz (g2-b35) ───────────────────────────────────────────

    /// Tuerme-Netz aus einem synthetischen Einzelnetz: Rumpf, Flach-Zweig, Policy-Fusion und
    /// Policy-Kopf von `single`; eigene Wert-Fusion der Breite `vw` (absichtlich ungleich der
    /// Policy-Fusion, 7), Wertkopf auf `vw` mit `value_out` Ausgaengen, points-Kopf auf der
    /// Verkettung, kein opp_points.
    fn towers_from(single: &EntityNet, seed: u64, vw: usize, value_out: usize) -> EntityNet {
        let mut s = seed;
        let bw = TOKENS * single.d + single.flat0.n_out;
        let mut t = single.clone();
        t.value_tower =
            Some(ValueTower { fusion0: rand_linear(&mut s, bw, vw), fusion3: rand_linear(&mut s, vw, vw), block: None });
        t.value = rand_head2(&mut s, vw, 4, value_out);
        t.points = rand_head2(&mut s, bw, 4, 1);
        t.opp_points = None;
        t
    }

    /// Einzelnetz, das den Wert-Turm von `t` als seine Fusion traegt (Policy- und points-Kopf
    /// nur passend verbreitert, nicht verglichen): seine Wert-Seite (value, Margin, Bloecke)
    /// muss bitgleich zu der des Tuerme-Netzes sein.
    fn value_reference(t: &EntityNet, seed: u64) -> EntityNet {
        let vt = t.value_tower.clone().expect("Tuerme");
        let vw = vt.fusion3.n_out;
        let mut s = seed;
        let mut r = t.clone();
        let n_pol = r.policy_width();
        r.fusion0 = vt.fusion0;
        r.fusion3 = vt.fusion3;
        r.policy = vec![rand_linear(&mut s, vw, n_pol)];
        r.points = rand_head2(&mut s, vw, 4, 1);
        r.value_tower = None;
        r
    }

    fn towers_rows(seed: u64, n: usize, flat_in: usize, rounds: &[u32]) -> (Vec<Vec<f32>>, Vec<Vec<f32>>) {
        let mut s = seed;
        let planes: Vec<Vec<f32>> = (0..n).map(|_| rand_vec(&mut s, 3 * TOKENS, 0.5, 0.5)).collect();
        let mut flats: Vec<Vec<f32>> = (0..n).map(|_| rand_vec(&mut s, flat_in, 0.5, 0.5)).collect();
        for (f, &r) in flats.iter_mut().zip(rounds.iter()) {
            f[MARGIN_FLAT_ROUND_INDEX] = r as f32 / MARGIN_FLAT_ROUND_SCALE;
        }
        (planes, flats)
    }

    /// points-Kopf von `t` von Hand auf der Verkettung des Einzelnetzes `single`.
    fn points_on_base(single: &EntityNet, t: &EntityNet, pr: &[&[f32]], fr: &[&[f32]]) -> Vec<f32> {
        let n = pr.len();
        let base = single.base_features(pr, fr);
        let mut a = vec![0.0f32; n * t.points.l1.n_out];
        t.points.l1.forward(&base, n, &mut a, Act::Relu);
        let mut o = vec![0.0f32; n];
        t.points.l2.forward(&a, n, &mut o, Act::None);
        o.iter().map(|v| v.tanh()).collect()
    }

    /// Policy bitgleich zum Einzelnetz mit derselben Policy-Fusion, value bitgleich zum
    /// Einzelnetz mit der Wert-Fusion als Fusion, points bitgleich zum Kopf auf der
    /// Verkettung; opp_points fehlt.
    #[test]
    fn towers_forward_takes_each_head_from_its_tower() {
        let single = synthetic_entity_net(0x70e5_0001);
        let t = towers_from(&single, 0x70e5_0002, 5, 1);
        assert!(t.is_towers() && !t.has_opp_head() && !single.is_towers());
        assert!(t.describe().starts_with("Tuerme["), "{}", t.describe());
        let vref = value_reference(&t, 0x70e5_0003);
        let (planes, flats) = towers_rows(0x70e5_0004, 3, 5, &[]);
        let pr: Vec<&[f32]> = planes.iter().map(|v| v.as_slice()).collect();
        let fr: Vec<&[f32]> = flats.iter().map(|v| v.as_slice()).collect();
        let got = t.forward(&pr, &fr);
        let want_p = single.forward(&pr, &fr);
        let want_v = vref.forward(&pr, &fr);
        let want_pts = points_on_base(&single, &t, &pr, &fr);
        assert_eq!(got.len(), 3);
        for i in 0..3 {
            assert_eq!(got[i].policy, want_p[i].policy, "Zeile {i}: Policy nicht aus dem Policy-Turm");
            assert_eq!(got[i].value.to_bits(), want_v[i].value.to_bits(), "Zeile {i}: value nicht aus dem Wert-Turm");
            assert_eq!(got[i].points.to_bits(), want_pts[i].to_bits(), "Zeile {i}: points nicht auf der Verkettung");
            assert_eq!(got[i].opp_points, None);
            assert_eq!(got[i].margin, None);
        }
        // Batch und Einzelzeile (Batch = Zeilen nebeneinander).
        let one = t.forward(&pr[2..3], &fr[2..3]);
        assert!((one[0].value - got[2].value).abs() < 1e-5 && (one[0].points - got[2].points).abs() < 1e-5);
    }

    /// Margin-Kopf mit A1-Rundenbloecken im Wert-Turm: Bloecke und Hauptausgang lesen die
    /// Wert-Fusion (Breite 5), nicht die Policy-Fusion (Breite 7).
    #[test]
    fn towers_margin_blocks_read_the_value_tower() {
        let flat_in = 150;
        let single = synthetic_entity_net_with_flat(0x70e5_0101, flat_in);
        let k_bins = 5;
        let mut t = towers_from(&single, 0x70e5_0102, 5, k_bins);
        let mut s = 0x70e5_0103u64;
        t.value_kind = ValueKind::Margin;
        t.margin = Some(MarginHead {
            k_values: vec![-2.0, -1.0, 0.0, 1.0, 2.0],
            form: ValueHeadForm::Free,
            block_form: ValueHeadForm::Free,
            residual: 1.0,
            leaf: MarginLeaf::Eu,
            round_blocks: Some((0..MARGIN_ROUND_BLOCKS).map(|_| rand_head2(&mut s, 5, 4, k_bins)).collect()),
            moments: false,
        });
        let vref = value_reference(&t, 0x70e5_0104);
        let rounds = [1u32, 2, 3, 4, 5, 0];
        let (planes, flats) = towers_rows(0x70e5_0105, rounds.len(), flat_in, &rounds);
        let pr: Vec<&[f32]> = planes.iter().map(|v| v.as_slice()).collect();
        let fr: Vec<&[f32]> = flats.iter().map(|v| v.as_slice()).collect();
        let got = t.forward(&pr, &fr);
        let want_v = vref.forward(&pr, &fr);
        let want_p = single.forward(&pr, &fr);
        for (i, &r) in rounds.iter().enumerate() {
            let m = got[i].margin.expect("Margin");
            assert_eq!(m.round_block, if (1..=4).contains(&r) { Some(r as u8) } else { None }, "Zeile {i}");
            assert_eq!(got[i].margin, want_v[i].margin, "Zeile {i}: Margin nicht aus dem Wert-Turm");
            assert_eq!(got[i].value.to_bits(), want_v[i].value.to_bits(), "Zeile {i}: value");
            assert_eq!(got[i].policy, want_p[i].policy, "Zeile {i}: Policy");
        }
    }

    /// Das Akteur/Kritiker-Zusammenstecken nimmt kein Tuerme-Netz an.
    #[test]
    fn combine_actor_critic_rejects_towers_parts() {
        let single = synthetic_entity_net(0x70e5_0201);
        let t = towers_from(&single, 0x70e5_0202, 5, 1);
        let actor = as_policy_only(synthetic_entity_net(0x70e5_0203));
        assert!(EntityNet::combine_actor_critic(actor, without_policy(t)).is_err());
    }

    // ── Wert-Block des Wert-Turms (g2-b45) ──────────────────────────────────

    /// Einzelnetz mit ZWEI Rumpf-Bloecken (der Wert-Block liest dann Tokens nach einem echten
    /// Block, nicht die Einbettung).
    fn two_block_single(seed: u64, flat_in: usize) -> EntityNet {
        let mut single = synthetic_entity_net_with_flat(seed, flat_in);
        let mut s = seed ^ 0x5eed_b10c;
        let d = single.d;
        single.blocks.push(rand_block(&mut s, d));
        single
    }

    fn rand_value_block(seed: u64, d: usize) -> ValueBlock {
        let mut s = seed;
        ValueBlock { block: rand_block(&mut s, d), norm_g: rand_vec(&mut s, d, 0.1, 1.0), norm_b: rand_vec(&mut s, d, 0.1, 0.0) }
    }

    /// Wert-Block gleich dem letzten Rumpf-Block samt gleicher Abschluss-Norm: alle Ausgaben
    /// bitgleich zum Tuerme-Netz ohne Block (die Wert-Fusion liest dieselben Zahlen).
    #[test]
    fn towers_value_block_equal_to_last_block_is_bit_identical() {
        let single = two_block_single(0x0b45_0001, 5);
        let t = towers_from(&single, 0x0b45_0002, 5, 1);
        let mut tb = t.clone();
        tb.value_tower.as_mut().unwrap().block = Some(ValueBlock {
            block: single.blocks.last().unwrap().clone(),
            norm_g: single.norm_g.clone(),
            norm_b: single.norm_b.clone(),
        });
        assert!(!t.describe().contains("wert_block"), "{}", t.describe());
        assert!(tb.describe().contains("wert_block=ffn16"), "{}", tb.describe());
        let (planes, flats) = towers_rows(0x0b45_0003, 4, 5, &[]);
        let pr: Vec<&[f32]> = planes.iter().map(|v| v.as_slice()).collect();
        let fr: Vec<&[f32]> = flats.iter().map(|v| v.as_slice()).collect();
        let (a, b) = (t.forward(&pr, &fr), tb.forward(&pr, &fr));
        for i in 0..4 {
            assert_eq!(a[i].policy, b[i].policy, "Zeile {i}: Policy");
            assert_eq!(a[i].value.to_bits(), b[i].value.to_bits(), "Zeile {i}: value");
            assert_eq!(a[i].points.to_bits(), b[i].points.to_bits(), "Zeile {i}: points");
        }
    }

    /// Abweichender Wert-Block: value (samt Margin, A1-Bloecke) gleich dem Tuerme-Netz, dessen
    /// LETZTER Rumpf-Block und Abschluss-Norm durch den Wert-Block ersetzt sind; Policy und
    /// points gleich dem Netz ohne Block. Alles bitgleich.
    #[test]
    fn towers_value_block_replaces_last_block_for_value_only() {
        let flat_in = 150;
        let single = two_block_single(0x0b45_0101, flat_in);
        let k_bins = 5;
        let mut t = towers_from(&single, 0x0b45_0102, 5, k_bins);
        let mut s = 0x0b45_0103u64;
        t.value_kind = ValueKind::Margin;
        t.margin = Some(MarginHead {
            k_values: vec![-2.0, -1.0, 0.0, 1.0, 2.0],
            form: ValueHeadForm::Free,
            block_form: ValueHeadForm::Free,
            residual: 1.0,
            leaf: MarginLeaf::Eu,
            round_blocks: Some((0..MARGIN_ROUND_BLOCKS).map(|_| rand_head2(&mut s, 5, 4, k_bins)).collect()),
            moments: false,
        });
        let vb = rand_value_block(0x0b45_0104, single.d);
        let mut tb = t.clone();
        tb.value_tower.as_mut().unwrap().block = Some(vb.clone());
        // Referenz: Rumpf-Ende durch den Wert-Block ersetzt, ohne Block.
        let mut tref = t.clone();
        *tref.blocks.last_mut().unwrap() = vb.block.clone();
        tref.norm_g = vb.norm_g.clone();
        tref.norm_b = vb.norm_b.clone();
        let rounds = [1u32, 2, 3, 4, 5, 0];
        let (planes, flats) = towers_rows(0x0b45_0105, rounds.len(), flat_in, &rounds);
        let pr: Vec<&[f32]> = planes.iter().map(|v| v.as_slice()).collect();
        let fr: Vec<&[f32]> = flats.iter().map(|v| v.as_slice()).collect();
        let got = tb.forward(&pr, &fr);
        let want_v = tref.forward(&pr, &fr);
        let want_p = t.forward(&pr, &fr);
        let mut value_moved = 0;
        for i in 0..rounds.len() {
            assert_eq!(got[i].value.to_bits(), want_v[i].value.to_bits(), "Zeile {i}: value");
            assert_eq!(got[i].margin, want_v[i].margin, "Zeile {i}: Margin");
            assert_eq!(got[i].policy, want_p[i].policy, "Zeile {i}: Policy");
            assert_eq!(got[i].points.to_bits(), want_p[i].points.to_bits(), "Zeile {i}: points");
            value_moved += usize::from(got[i].value.to_bits() != want_p[i].value.to_bits());
        }
        assert!(value_moved > 0, "Wert-Block ohne Wirkung auf value -- Test ohne Aussage");
    }

    /// Kleines exportiertes Tuerme-ONNX mit Wert-Block (tools/build_towers_value_block_test_onnx.py).
    fn value_block_fixture() -> String {
        let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests")
            .join("fixtures")
            .join("towers_value_block_mini.onnx");
        assert!(
            p.exists(),
            "Fixture {} fehlt (Erzeuger: python -X utf8 tools/build_towers_value_block_test_onnx.py)",
            p.display()
        );
        p.to_string_lossy().into_owned()
    }

    fn value_block_fixture_weights() -> (OnnxWeights, usize, usize) {
        let path = value_block_fixture();
        let proto = read_onnx_proto(&path).expect("Protobuf");
        let w = OnnxWeights::from_proto_with_scope(&proto, &path, "").expect("Gewichte");
        let c = w.in_out.get("towers.conv.embed.weight").expect("Einbettung").dims[0];
        let flat = w.named.get("towers.flat_branch.0.weight").expect("Flach-Zweig").dims[1];
        (w, c, flat)
    }

    /// Fixture laedt mit Wert-Block; jede unvollstaendige oder widerspruechliche Lage ist ein
    /// harter Ladefehler.
    #[test]
    fn value_block_load_errors_are_hard() {
        let (w, c, flat) = value_block_fixture_weights();
        let net = EntityNet::from_weights(&w, TOWERS_PREFIX, c, flat, HeadSet::Towers).expect("Fixture laedt");
        assert!(net.value_tower.as_ref().unwrap().block.is_some());
        let load = |w: &OnnxWeights, hs: HeadSet| EntityNet::from_weights(w, TOWERS_PREFIX, c, flat, hs).err();
        // Initializer ohne Kennung.
        let mut w1 = value_block_fixture_weights().0;
        w1.value_block = None;
        assert!(load(&w1, HeadSet::Towers).expect("Fehler erwartet").contains("ohne Kennung"));
        // Unbekannter Kennungswert.
        let mut w2 = value_block_fixture_weights().0;
        w2.value_block = Some("2".into());
        assert!(load(&w2, HeadSet::Towers).expect("Fehler erwartet").contains("unbekannt"));
        // Kennung ohne Initializer.
        let mut w3 = value_block_fixture_weights().0;
        w3.named.retain(|k, _| !k.starts_with("towers.value_conv_"));
        assert!(load(&w3, HeadSet::Towers).expect("Fehler erwartet").contains("keine Initializer"));
        // Block nur teilweise: je ein fehlender Teil (Norm des Blocks, Abschluss-Norm, FFN-Bias).
        for missing in [
            "towers.value_conv_block.norm2.weight",
            "towers.value_conv_norm.bias",
            "towers.value_conv_block.ffn.2.bias",
        ] {
            let mut wp = value_block_fixture_weights().0;
            assert!(wp.named.remove(missing).is_some(), "{missing} nicht im Fixture");
            assert!(load(&wp, HeadSet::Towers).is_some(), "{missing} fehlt, trotzdem geladen");
        }
        // Wert-Block ausserhalb des Tuerme-Pfads (value_fusion entfernt, damit die eigene
        // Pruefung greift und nicht die der Wert-Fusion).
        let mut w4 = value_block_fixture_weights().0;
        w4.named.retain(|k, _| !k.starts_with("towers.value_fusion."));
        assert!(load(&w4, HeadSet::All).expect("Fehler erwartet").contains("ausserhalb des Tuerme-Netzes"));
    }

    /// Fixture nativ gegen tract: Laden erzwungen nativ samt Lade-Selbstpruefung, dann policy,
    /// value, value_p, value_eu und points auf 10 Zeilen (Runden 1..5) gegen tract. Gegenprobe:
    /// dasselbe Netz OHNE Wert-Block weicht im value von tract ab (der Block wirkt).
    #[test]
    fn value_block_onnx_native_matches_tract() {
        let path = value_block_fixture();
        let net = crate::net::Net::load_auto_forcing_native(&path).expect("nativ laden samt Selbstpruefung");
        let nat = net.native().expect("nativ");
        let desc = nat.describe();
        assert!(desc.starts_with("Tuerme[") && desc.contains("wert_block="), "{desc}");
        let mut no_block = nat.clone();
        no_block.value_tower.as_mut().unwrap().block = None;
        let crate::net::InputLayout::PlanesPlusFlat { flat, .. } = net.layout() else { panic!("Layout") };
        let src = crate::features::NUM_PLANES_VALUES;
        let mut seed = 0x0b45_0201u64;
        let rows: Vec<Vec<f32>> = (0..10)
            .map(|i| {
                let mut r: Vec<f32> = (0..src + flat).map(|_| 0.5 + 0.5 * rnd(&mut seed)).collect();
                r[src + MARGIN_FLAT_ROUND_INDEX] = (1 + i % 5) as f32 / MARGIN_FLAT_ROUND_SCALE;
                r[src + MARGIN_FLAT_EGO_SCORE_INDEX] = 0.30;
                r[src + MARGIN_FLAT_OPP_SCORE_INDEX] = 0.30 - (i as f32 - 5.0) / MARGIN_FLAT_SCORE_SCALE;
                r
            })
            .collect();
        let refs: Vec<&[f32]> = rows.iter().map(|v| v.as_slice()).collect();
        let (mut worst, mut worst_no_block, mut n_values) = (0.0f32, 0.0f32, 0usize);
        for chunk in refs.chunks(5) {
            let want = crate::net::tract_named_outputs_for_test(&path, chunk).expect("tract");
            let got = crate::net::native_outputs_for(nat, net.layout(), chunk).expect("nativ");
            let got_nb = crate::net::native_outputs_for(&no_block, net.layout(), chunk).expect("nativ ohne Block");
            let get = |n: &str| want.iter().find(|(k, _)| k == n).map(|(_, v)| v.clone()).expect(n);
            let fields: [(&str, Vec<f32>); 5] = [
                ("policy", got.iter().flat_map(|o| o.policy.clone()).collect()),
                ("value", got.iter().map(|o| o.value).collect()),
                ("value_p", got.iter().map(|o| o.margin.unwrap().value_p).collect()),
                ("value_eu", got.iter().map(|o| o.margin.unwrap().value_eu).collect()),
                ("points", got.iter().map(|o| o.points).collect()),
            ];
            for (field, native) in fields {
                let t = get(field);
                assert_eq!(t.len(), native.len(), "{field}: Laenge");
                for (a, b) in t.iter().zip(native.iter()) {
                    assert!((a - b).abs() <= 1e-3, "{field}: tract {a} nativ {b}");
                    worst = worst.max((a - b).abs());
                    n_values += 1;
                }
            }
            for (a, o) in get("value").iter().zip(got_nb.iter()) {
                worst_no_block = worst_no_block.max((a - o.value).abs());
            }
        }
        eprintln!(
            "Wert-Block-Fixture: max. Abweichung nativ gegen tract {worst:.2e} ueber {n_values} Ausgabewerte \
             (policy, value, value_p, value_eu, points; 10 Zeilen); ohne Block value bis {worst_no_block:.2e}"
        );
        assert!(worst_no_block > 1e-2, "Gegenprobe: ohne Wert-Block weicht value nur {worst_no_block} ab -- Block ohne Wirkung?");
        eprintln!("{desc}");
    }

    // ── Reihen-Info auf dem Zell-Token (Schritt B, par.4i-h-8) ──────────────

    /// Kleines exportiertes Entity-Netz mit Reihen-Info (tools/build_entity_row_info_test_onnx.py).
    fn row_info_fixture() -> String {
        let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests")
            .join("fixtures")
            .join("entity_row_info_mini.onnx");
        assert!(
            p.exists(),
            "Fixture {} fehlt (Erzeuger: python -X utf8 tools/build_entity_row_info_test_onnx.py)",
            p.display()
        );
        p.to_string_lossy().into_owned()
    }

    /// Zeilen mit binaeren Brettkanaelen 0-31 (damit "Farbe passt" beide Faelle trifft), Reihenwerten in den
    /// Reihenspalten (ein Teil exakt 1,0 = volle Reihe) und gueltiger Runde.
    fn row_info_rows(n: usize, flat: usize, seed: u64) -> Vec<Vec<f32>> {
        let src = crate::features::NUM_PLANES_VALUES;
        let mut s = seed;
        (0..n)
            .map(|i| {
                let mut r: Vec<f32> = (0..src + flat).map(|_| (rnd(&mut s) + 1.0) * 0.5).collect();
                for v in &mut r[..32 * TOKENS] {
                    *v = if *v > 0.5 { 1.0 } else { 0.0 };
                }
                for pl in 0..2 {
                    let base = crate::entity_row_info::pattern_row_base(flat)[pl];
                    for row in 0..6 {
                        let at = src + base + 6 * row;
                        if (i + row + pl) % 3 == 0 {
                            r[at] = 1.0;
                        }
                        // eine Reihenfarbe hart 0/1, damit die Farbwahl nicht nur Zwischenwerte sieht
                        for k in 0..5 {
                            r[at + 1 + k] = if (i + row + k) % 5 == 0 { 1.0 } else { 0.0 };
                        }
                    }
                }
                r[src + MARGIN_FLAT_ROUND_INDEX] = (1 + i % 5) as f32 / MARGIN_FLAT_ROUND_SCALE;
                r
            })
            .collect()
    }

    /// Fixture nativ gegen tract: Laden erzwungen nativ samt Lade-Selbstpruefung, policy, value, points auf
    /// 20 Zeilen gegen den Graphen. tract rechnet das exportierte Torch-Netz, der Vergleich ist damit ein
    /// Vergleich des nativen Nachbaus der 16 Kanaele mit dem Graphen (Torch gegen ONNX: Erzeuger und
    /// `tools/tests/test_entity_row_info.py`).
    #[test]
    fn row_info_onnx_native_matches_tract() {
        let path = row_info_fixture();
        let net = crate::net::Net::load_auto_forcing_native(&path).expect("nativ laden samt Selbstpruefung");
        let nat = net.native().expect("nativ");
        let desc = nat.describe();
        assert!(desc.contains("reihen_info=v1"), "{desc}");
        let crate::net::InputLayout::PlanesPlusFlat { flat, .. } = net.layout() else { panic!("Layout") };
        assert_eq!(flat, 828);
        let rows = row_info_rows(20, flat, 0x0b30_0001);
        let refs: Vec<&[f32]> = rows.iter().map(|v| v.as_slice()).collect();
        let (mut worst, mut n_values) = (0.0f32, 0usize);
        for chunk in refs.chunks(5) {
            let want = crate::net::tract_named_outputs_for_test(&path, chunk).expect("tract");
            let got = crate::net::native_outputs_for(nat, net.layout(), chunk).expect("nativ");
            let get = |n: &str| want.iter().find(|(k, _)| k == n).map(|(_, v)| v.clone()).expect(n);
            let fields: [(&str, Vec<f32>); 3] = [
                ("policy", got.iter().flat_map(|o| o.policy.clone()).collect()),
                ("value", got.iter().map(|o| o.value).collect()),
                ("points", got.iter().map(|o| o.points).collect()),
            ];
            for (field, native) in fields {
                let t = get(field);
                assert_eq!(t.len(), native.len(), "{field}: Laenge");
                for (a, b) in t.iter().zip(native.iter()) {
                    assert!((a - b).abs() <= 1e-3, "{field}: tract {a} nativ {b}");
                    worst = worst.max((a - b).abs());
                    n_values += 1;
                }
            }
        }
        eprintln!("Reihen-Info-Fixture: max. Abweichung nativ gegen tract {worst:.2e} ueber {n_values} Ausgabewerte (20 Zeilen); {desc}");
    }

    /// Ladefehler sind hart: unbekannter Kennungswert, Kennung ohne passende Einbettungsbreite (Kennung weg
    /// bei C+16-Einbettung), Kennung beim Tuerme-Satz.
    #[test]
    fn row_info_load_errors_are_hard() {
        let path = row_info_fixture();
        let proto = read_onnx_proto(&path).expect("Protobuf");
        let load = |w: &OnnxWeights, hs: HeadSet| EntityNet::from_weights(w, "", 79, 828, hs).err();
        let w0 = OnnxWeights::from_proto_with_scope(&proto, &path, "").expect("Gewichte");
        assert_eq!(w0.row_info.as_deref(), Some("v1"));
        assert!(EntityNet::from_weights(&w0, "", 79, 828, HeadSet::All).is_ok());
        let mut w1 = OnnxWeights::from_proto_with_scope(&proto, &path, "").unwrap();
        w1.row_info = Some("v2".into());
        assert!(load(&w1, HeadSet::All).expect("Fehler erwartet").contains("unbekannt"));
        let mut w2 = OnnxWeights::from_proto_with_scope(&proto, &path, "").unwrap();
        w2.row_info = None;
        let e2 = load(&w2, HeadSet::All).expect("Fehler erwartet");
        assert!(e2.contains("Form"), "{e2}");
        let w3 = OnnxWeights::from_proto_with_scope(&proto, &path, "").unwrap();
        assert!(load(&w3, HeadSet::Towers).expect("Fehler erwartet").contains("nur beim Einzelnetz"));
    }

    /// Werkzeug, kein Regressionstest (`--ignored`): rechnet ein Reihen-Info-ONNX nativ auf Zeilen aus einer
    /// Rohdatei (f32 little endian, je Zeile `NUM_PLANES_VALUES + flat` Werte, Modell `ROWINFO_DUMP_MODEL`,
    /// Zeilen `ROWINFO_DUMP_ROWS`) und schreibt policy, value, points je Zeile als f32 nach `ROWINFO_DUMP_OUT`.
    /// Gegenstueck: tools/probes/entity_row_info_parity.py (Torch gegen nativ, 1.000 Zeilen).
    #[test]
    #[ignore]
    fn dump_row_info_native_outputs_for_torch_parity() {
        let (Ok(model), Ok(rows_path), Ok(out_path)) =
            (std::env::var("ROWINFO_DUMP_MODEL"), std::env::var("ROWINFO_DUMP_ROWS"), std::env::var("ROWINFO_DUMP_OUT"))
        else {
            panic!("ROWINFO_DUMP_MODEL, ROWINFO_DUMP_ROWS, ROWINFO_DUMP_OUT nicht gesetzt");
        };
        let net = crate::net::Net::load_auto_forcing_native(&model).expect("laden");
        let nat = net.native().expect("nativ");
        assert!(nat.describe().contains("reihen_info=v1"));
        let crate::net::InputLayout::PlanesPlusFlat { flat, .. } = net.layout() else { panic!("Layout") };
        let width = crate::features::NUM_PLANES_VALUES + flat;
        let raw = std::fs::read(&rows_path).expect("Zeilen lesen");
        let vals: Vec<f32> = raw.chunks_exact(4).map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]])).collect();
        assert_eq!(vals.len() % width, 0, "Zeilenbreite {width} passt nicht zur Datei");
        let rows: Vec<&[f32]> = vals.chunks_exact(width).collect();
        let mut out: Vec<u8> = Vec::new();
        for chunk in rows.chunks(8) {
            for o in crate::net::native_outputs_for(nat, net.layout(), chunk).expect("nativ") {
                for v in o.policy.iter().chain([o.value, o.points].iter()) {
                    out.extend_from_slice(&v.to_le_bytes());
                }
            }
        }
        std::fs::write(&out_path, out).expect("schreiben");
    }

    // ── Parametrischer Wertkopf (g2-b51, par.5e) ────────────────────────────

    /// Referenzfaelle (Name, Parameter, k_min, k_max, Logits f32-Ref, Logits f64-Ref). Erzeugt mit
    /// einem numpy-Skript ohne Wheel: f32-Ref in der Operationsreihenfolge von
    /// `ParametricMarginLogits.forward`, f64-Ref direkt aus Verteilungs- bzw.
    /// Ueberlebensfunktion der (zweiteiligen) Logistik. Abdeckung: Startwert (mu 0,
    /// s = 20,8 sqrt(3)/pi), schmale Skala neben der Mitte, Skala am Boden 0,1 mit Gipfel im
    /// Bereich bzw. auf einer Kante, Skala 1000 (softplus-Schwelle), Lage weit jenseits beider
    /// Raender (Randbereiche offen, Rest an der Massen-Untergrenze), zweiteilig schief, zweiteilig
    /// mit Boden-Skala links und Riesen-Skala rechts, zweiteilig jenseits des Rands, K = 111.
    #[allow(clippy::type_complexity)]
    const PARAM_HEAD_CASES: &[(&str, &[f32], i32, i32, &[f32], &[f32])] = &[
        ("logistic_start", &[0.0000000e+00, 1.1367629e+01], -5, 5, &[-9.0847731e-01, -3.8562326e+00, -3.8430338e+00, -3.8335726e+00, -3.8278811e+00, -3.8259842e+00, -3.8278811e+00, -3.8335726e+00, -3.8430338e+00, -3.8562326e+00, -9.0847731e-01], &[-9.0847725e-01, -3.8562316e+00, -3.8430348e+00, -3.8335730e+00, -3.8278815e+00, -3.8259820e+00, -3.8278815e+00, -3.8335730e+00, -3.8430348e+00, -3.8562316e+00, -9.0847725e-01]),
        ("logistic_narrow_offcenter", &[3.7000000e+00, -1.0000000e+00], -5, 5, &[-1.9842150e+01, -1.7515524e+01, -1.5095750e+01, -1.2675978e+01, -1.0256242e+01, -7.8368988e+00, -5.4219494e+00, -3.0551100e+00, -1.1106369e+00, -7.0811170e-01, -2.0706177e+00], &[-1.9842149e+01, -1.7515523e+01, -1.5095749e+01, -1.2675978e+01, -1.0256242e+01, -7.8368982e+00, -5.4219491e+00, -3.0551099e+00, -1.1106368e+00, -7.0811166e-01, -2.0706177e+00]),
        ("logistic_tiny_scale_straddle", &[2.3000000e+00, -3.0000000e+01], -5, 5, &[-6.8000000e+01, -5.8000046e+01, -4.8000046e+01, -3.8000046e+01, -2.8000046e+01, -1.8000046e+01, -8.0003805e+00, -1.2730873e-01, -2.1269801e+00, -1.2000051e+01, -2.2000000e+01], &[-6.8000000e+01, -5.8000045e+01, -4.8000045e+01, -3.8000045e+01, -2.8000045e+01, -1.8000045e+01, -8.0003808e+00, -1.2730882e-01, -2.1269796e+00, -1.2000052e+01, -2.2000000e+01]),
        ("logistic_tiny_scale_on_edge", &[5.0000000e-01, -3.0000000e+01], -5, 5, &[-5.0000000e+01, -4.0000046e+01, -3.0000046e+01, -2.0000046e+01, -1.0000091e+01, -6.9323796e-01, -6.9323796e-01, -1.0000091e+01, -2.0000046e+01, -3.0000046e+01, -4.0000000e+01], &[-5.0000000e+01, -4.0000045e+01, -3.0000045e+01, -2.0000045e+01, -1.0000091e+01, -6.9323798e-01, -6.9323798e-01, -1.0000091e+01, -2.0000045e+01, -3.0000045e+01, -4.0000000e+01]),
        ("logistic_huge_scale", &[-2.0000000e+01, 1.0000000e+03], -5, 5, &[-6.8542796e-01, -8.2941217e+00, -8.2944803e+00, -8.2942410e+00, -8.2940025e+00, -8.2943602e+00, -8.2944803e+00, -8.2941217e+00, -8.2941217e+00, -8.2944803e+00, -7.0547098e-01], &[-6.8542798e-01, -8.2942136e+00, -8.2942219e+00, -8.2942306e+00, -8.2942399e+00, -8.2942496e+00, -8.2942599e+00, -8.2942706e+00, -8.2942819e+00, -8.2942936e+00, -7.0547097e-01]),
        ("logistic_mu_far_right", &[8.0000000e+01, 3.0000000e-01], -5, 5, &[-6.9077553e+01, -6.9077553e+01, -6.9077553e+01, -6.9077553e+01, -6.9077553e+01, -6.9077553e+01, -6.9077553e+01, -6.9077553e+01, -6.9077553e+01, -6.9077553e+01, 0.0000000e+00], &[-6.9077553e+01, -6.9077553e+01, -6.9077553e+01, -6.9077553e+01, -6.9077553e+01, -6.9077553e+01, -6.9077553e+01, -6.9077553e+01, -6.9077553e+01, -6.9077553e+01, 0.0000000e+00]),
        ("logistic_mu_far_left", &[-2.0000000e+02, 2.0000000e+00], -5, 5, &[0.0000000e+00, -6.9077553e+01, -6.9077553e+01, -6.9077553e+01, -6.9077553e+01, -6.9077553e+01, -6.9077553e+01, -6.9077553e+01, -6.9077553e+01, -6.9077553e+01, -6.9077553e+01], &[0.0000000e+00, -6.9077553e+01, -6.9077553e+01, -6.9077553e+01, -6.9077553e+01, -6.9077553e+01, -6.9077553e+01, -6.9077553e+01, -6.9077553e+01, -6.9077553e+01, -6.9077553e+01]),
        ("logistic2_skewed", &[-4.2000000e+00, 5.0000000e-01, 3.0000000e+00], -5, 5, &[-1.5183797e+00, -2.1384292e+00, -2.1715853e+00, -2.2546532e+00, -2.3821597e+00, -2.5488887e+00, -2.7489152e+00, -2.9762836e+00, -3.2254956e+00, -3.4917705e+00, -2.4246922e+00], &[-1.5183796e+00, -2.1384294e+00, -2.1715853e+00, -2.2546532e+00, -2.3821600e+00, -2.5488886e+00, -2.7489148e+00, -2.9762839e+00, -3.2254951e+00, -3.4917713e+00, -2.4246918e+00]),
        ("logistic2_tiny_left_huge_right", &[1.2000000e+00, -4.0000000e+01, 5.0000000e+01], -5, 5, &[-6.2525448e+01, -5.2525494e+01, -4.2525497e+01, -3.2525497e+01, -2.2525497e+01, -1.2526410e+01, -5.3030500e+00, -4.6092443e+00, -4.6094837e+00, -4.6099448e+00, -3.5470393e-02], &[-6.2525453e+01, -5.2525498e+01, -4.2525498e+01, -3.2525498e+01, -2.2525498e+01, -1.2526410e+01, -5.3030403e+00, -4.6092342e+00, -4.6094932e+00, -4.6099513e+00, -3.5470381e-02]),
        ("logistic2_mu_far_right", &[6.0000000e+01, 1.0000000e+00, -2.0000000e+00], -5, 5, &[-4.5094868e+01, -4.5066200e+01, -4.4358624e+01, -4.3651031e+01, -4.2943459e+01, -4.2235870e+01, -4.1528286e+01, -4.0820705e+01, -4.0113121e+01, -3.9405537e+01, 0.0000000e+00], &[-4.5094870e+01, -4.5066204e+01, -4.4358621e+01, -4.3651038e+01, -4.2943455e+01, -4.2235872e+01, -4.1528289e+01, -4.0820706e+01, -4.0113123e+01, -3.9405540e+01, 0.0000000e+00]),
        ("logistic2_k111", &[7.3000000e+00, 2.0000000e+00, 2.6000000e+00], -55, 55, &[-2.7866619e+01, -2.8434330e+01, -2.7985281e+01, -2.7536232e+01, -2.7087183e+01, -2.6638134e+01, -2.6189083e+01, -2.5740036e+01, -2.5290987e+01, -2.4841938e+01, -2.4392887e+01, -2.3943840e+01, -2.3494785e+01, -2.3045740e+01, -2.2596691e+01, -2.2147642e+01, -2.1698593e+01, -2.1249544e+01, -2.0800495e+01, -2.0351446e+01, -1.9902397e+01, -1.9453348e+01, -1.9004297e+01, -1.8555250e+01, -1.8106201e+01, -1.7657146e+01, -1.7208101e+01, -1.6759054e+01, -1.6310001e+01, -1.5860954e+01, -1.5411905e+01, -1.4962857e+01, -1.4513809e+01, -1.4064761e+01, -1.3615715e+01, -1.3166667e+01, -1.2717625e+01, -1.2268584e+01, -1.1819550e+01, -1.1370521e+01, -1.0921506e+01, -1.0472506e+01, -1.0023540e+01, -9.5746183e+00, -9.1257696e+00, -8.6770344e+00, -8.2284765e+00, -7.7801976e+00, -7.3323522e+00, -6.8851886e+00, -6.4390922e+00, -5.9946580e+00, -5.5528173e+00, -5.1150098e+00, -4.6834412e+00, -4.2614632e+00, -3.8540745e+00, -3.4685318e+00, -3.1149495e+00, -2.8065817e+00, -2.5592682e+00, -2.3894925e+00, -2.3109176e+00, -2.3207829e+00, -2.3969028e+00, -2.5317676e+00, -2.7181551e+00, -2.9474857e+00, -3.2111104e+00, -3.5011847e+00, -3.8111162e+00, -4.1356487e+00, -4.4707594e+00, -4.8134465e+00, -5.1615181e+00, -5.5133934e+00, -5.8679476e+00, -6.2243800e+00, -6.5821271e+00, -6.9407964e+00, -7.3001094e+00, -7.6598706e+00, -8.0199442e+00, -8.3802376e+00, -8.7406826e+00, -9.1012363e+00, -9.4618587e+00, -9.8225365e+00, -1.0183253e+01, -1.0543989e+01, -1.0904746e+01, -1.1265517e+01, -1.1626291e+01, -1.1987074e+01, -1.2347864e+01, -1.2708652e+01, -1.3069443e+01, -1.3430240e+01, -1.3791031e+01, -1.4151826e+01, -1.4512622e+01, -1.4873421e+01, -1.5234213e+01, -1.5595011e+01, -1.5955809e+01, -1.6316603e+01, -1.6677399e+01, -1.7038197e+01, -1.7398994e+01, -1.7759792e+01, -1.6926165e+01], &[-2.7866616e+01, -2.8434327e+01, -2.7985278e+01, -2.7536229e+01, -2.7087179e+01, -2.6638130e+01, -2.6189081e+01, -2.5740032e+01, -2.5290983e+01, -2.4841934e+01, -2.4392885e+01, -2.3943836e+01, -2.3494787e+01, -2.3045738e+01, -2.2596689e+01, -2.2147639e+01, -2.1698590e+01, -2.1249541e+01, -2.0800492e+01, -2.0351443e+01, -1.9902394e+01, -1.9453345e+01, -1.9004296e+01, -1.8555247e+01, -1.8106198e+01, -1.7657149e+01, -1.7208100e+01, -1.6759051e+01, -1.6310002e+01, -1.5860953e+01, -1.5411904e+01, -1.4962856e+01, -1.4513807e+01, -1.4064760e+01, -1.3615713e+01, -1.3166667e+01, -1.2717624e+01, -1.2268583e+01, -1.1819548e+01, -1.1370520e+01, -1.0921504e+01, -1.0472507e+01, -1.0023539e+01, -9.5746180e+00, -9.1257691e+00, -8.6770336e+00, -8.2284757e+00, -7.7801959e+00, -7.3323516e+00, -6.8851887e+00, -6.4390911e+00, -5.9946574e+00, -5.5528174e+00, -5.1150092e+00, -4.6834406e+00, -4.2614628e+00, -3.8540741e+00, -3.4685318e+00, -3.1149496e+00, -2.8065813e+00, -2.5592684e+00, -2.3894928e+00, -2.3109173e+00, -2.3207829e+00, -2.3969029e+00, -2.5317682e+00, -2.7181544e+00, -2.9474858e+00, -3.2111104e+00, -3.5011852e+00, -3.8111158e+00, -4.1356491e+00, -4.4707594e+00, -4.8134464e+00, -5.1615177e+00, -5.5133936e+00, -5.8679471e+00, -6.2243795e+00, -6.5821280e+00, -6.9407968e+00, -7.3001087e+00, -7.6598696e+00, -8.0199439e+00, -8.3802368e+00, -8.7406822e+00, -9.1012339e+00, -9.4618598e+00, -9.8225374e+00, -1.0183251e+01, -1.0543990e+01, -1.0904746e+01, -1.1265515e+01, -1.1626292e+01, -1.1987074e+01, -1.2347862e+01, -1.2708652e+01, -1.3069443e+01, -1.3430237e+01, -1.3791031e+01, -1.4151826e+01, -1.4512622e+01, -1.4873418e+01, -1.5234214e+01, -1.5595010e+01, -1.5955806e+01, -1.6316603e+01, -1.6677399e+01, -1.7038196e+01, -1.7398992e+01, -1.7759789e+01, -1.6926164e+01]),
    ];

    #[test]
    fn parametric_margin_logits_match_reference() {
        for &(name, params, kmin, kmax, want32, want64) in PARAM_HEAD_CASES {
            let form = if params.len() == 2 { ValueHeadForm::Logistic } else { ValueHeadForm::Logistic2 };
            let k: Vec<f32> = (kmin..=kmax).map(|v| v as f32).collect();
            assert_eq!(k.len(), want32.len(), "{name}");
            let mut got = vec![0.0f32; k.len()];
            parametric_margin_logits(params, form, &k, &mut got);
            // Skala 1000: Differenzen naher Sigmoidwerte in f32 (f32- gegen f64-Ref 2,6e-4).
            let s_max = params[1..].iter().map(|&r| softplus_torch(r) + PARAM_SCALE_MIN).fold(0.0f32, f32::max);
            let tol = if s_max > 100.0 { 1e-3 } else { 5e-5 };
            for i in 0..k.len() {
                assert!(got[i].is_finite(), "{name} k={}: {}", k[i], got[i]);
                assert!((got[i] - want32[i]).abs() <= tol, "{name} k={}: {} gegen f32-Ref {}", k[i], got[i], want32[i]);
                assert!((got[i] - want64[i]).abs() <= tol, "{name} k={}: {} gegen f64-Ref {}", k[i], got[i], want64[i]);
                assert!(got[i] >= PARAM_MASS_MIN.ln() - 1e-4, "{name}: unter der Massen-Untergrenze");
            }
            // Massen summieren zu 1 (offene Raender).
            let sum: f64 = got.iter().map(|&v| (v as f64).exp()).sum();
            assert!((sum - 1.0).abs() < 1e-5, "{name}: Summe {sum}");
        }
    }

    /// Randbereiche: Lage weit rechts -> oberster Bereich traegt alles (Logit 0), Lage weit
    /// links -> unterster; symmetrische Logistik um eine Bereichsmitte ist spiegelsymmetrisch;
    /// zweiteilig mit gleichen Skalen ist bitgleich zur symmetrischen.
    #[test]
    fn parametric_margin_logits_edges_and_symmetry() {
        let k: Vec<f32> = (-5..=5).map(|v| v as f32).collect();
        let mut o = vec![0.0f32; 11];
        parametric_margin_logits(&[1e4, 0.0], ValueHeadForm::Logistic, &k, &mut o);
        assert_eq!(o[10], 0.0);
        assert!(o[..10].iter().all(|&v| v == PARAM_MASS_MIN.ln()), "{o:?}");
        parametric_margin_logits(&[-1e4, 0.0], ValueHeadForm::Logistic, &k, &mut o);
        assert_eq!(o[0], 0.0);
        assert!(o[1..].iter().all(|&v| v == PARAM_MASS_MIN.ln()), "{o:?}");
        parametric_margin_logits(&[0.0, 1.3], ValueHeadForm::Logistic, &k, &mut o);
        for i in 0..11 {
            assert!((o[i] - o[10 - i]).abs() < 1e-6, "Spiegel {i}: {} {}", o[i], o[10 - i]);
        }
        let mut o2 = vec![0.0f32; 11];
        parametric_margin_logits(&[0.7, 1.3, 1.3], ValueHeadForm::Logistic2, &k, &mut o2);
        parametric_margin_logits(&[0.7, 1.3], ValueHeadForm::Logistic, &k, &mut o);
        assert_eq!(o, o2);
        // Schiefe: groessere rechte Skala -> mehr Masse rechts der Lage.
        parametric_margin_logits(&[0.0, 0.0, 3.0], ValueHeadForm::Logistic2, &k, &mut o2);
        let right: f32 = o2[6..].iter().map(|v| v.exp()).sum();
        let left: f32 = o2[..5].iter().map(|v| v.exp()).sum();
        assert!(right > left, "rechts {right} links {left}");
        // Extreme Rohwerte bleiben endlich.
        for raw in [-1e6f32, -80.0, 0.0, 19.9, 20.1, 1e6] {
            parametric_margin_logits(&[0.3, raw, -raw], ValueHeadForm::Logistic2, &k, &mut o2);
            assert!(o2.iter().all(|v| v.is_finite()), "roh {raw}: {o2:?}");
        }
    }

    /// Tuerme-Netz mit parametrischem Margin-Kopf: der Hauptausgang ist exakt das, was ein
    /// freier Kopf mit den GERECHNETEN Logits ausgaebe (Wertgroessen und value bitgleich), die
    /// A1-Bloecke bleiben freie Logits; ein freier Kopf rechnet bitgleich wie vor dem Umbau
    /// (`main_logits` gibt dieselbe Scheibe zurueck).
    #[test]
    fn towers_parametric_head_feeds_unchanged_margin_path() {
        let flat_in = 150;
        let single = synthetic_entity_net_with_flat(0x70e5_0301, flat_in);
        let k_values: Vec<f32> = (-5..=5).map(|v| v as f32).collect();
        let rounds = [1u32, 2, 3, 4, 5, 0];
        let (planes, flats) = towers_rows(0x70e5_0305, rounds.len(), flat_in, &rounds);
        let pr: Vec<&[f32]> = planes.iter().map(|v| v.as_slice()).collect();
        let fr: Vec<&[f32]> = flats.iter().map(|v| v.as_slice()).collect();
        for (form, p) in [(ValueHeadForm::Logistic, 2usize), (ValueHeadForm::Logistic2, 3)] {
            for with_blocks in [false, true] {
                let mut t = towers_from(&single, 0x70e5_0302, 5, p);
                let mut s = 0x70e5_0303u64;
                t.value_kind = ValueKind::Margin;
                t.margin = Some(MarginHead {
                    k_values: k_values.clone(),
                    form,
                    block_form: ValueHeadForm::Free,
                    residual: 1.0,
                    leaf: MarginLeaf::P,
                    round_blocks: with_blocks
                        .then(|| (0..MARGIN_ROUND_BLOCKS).map(|_| rand_head2(&mut s, 5, 4, k_values.len())).collect()),
                    moments: true,
                });
                assert!(t.describe().contains(&format!("kopf={}", form.as_str())), "{}", t.describe());
                assert_eq!(t.value_head_form(), Some(form));
                let got = t.forward(&pr, &fr);
                // Referenz: Parameter von Hand, Logits gerechnet, durch den FREIEN Margin-Weg.
                let vt = t.value_tower.clone().unwrap();
                let n = pr.len();
                let base = t.base_features(&pr, &fr);
                let vs = fusion_forward(&vt.fusion0, &vt.fusion3, &base, n);
                let mut a = vec![0.0f32; n * t.value.l1.n_out];
                t.value.l1.forward(&vs, n, &mut a, Act::Relu);
                let mut raw = vec![0.0f32; n * p];
                t.value.l2.forward(&a, n, &mut raw, Act::None);
                let mut logits = vec![0.0f32; n * k_values.len()];
                for r in 0..n {
                    parametric_margin_logits(&raw[r * p..(r + 1) * p], form, &k_values, &mut logits[r * 11..(r + 1) * 11]);
                }
                let mut free = t.clone();
                free.margin.as_mut().unwrap().form = ValueHeadForm::Free;
                assert!(!free.describe().contains("kopf="), "{}", free.describe());
                let want = free.margin_forward(free.margin.as_ref().unwrap(), &vs, vt.fusion3.n_out, &logits, &fr);
                for i in 0..n {
                    let (v, mv) = want[i];
                    assert_eq!(got[i].margin, Some(mv), "{form:?} Bloecke={with_blocks} Zeile {i}");
                    assert_eq!(got[i].value.to_bits(), v.to_bits(), "{form:?} Zeile {i}");
                    let b = if with_blocks && (1..=4).contains(&rounds[i]) { Some(rounds[i] as u8) } else { None };
                    assert_eq!(mv.round_block, b);
                }
                // Batch und Einzelzeile.
                let one = t.forward(&pr[4..5], &fr[4..5]);
                assert!((one[0].value - got[4].value).abs() < 1e-5);
            }
        }
        // Freier Kopf: `main_logits` ist dieselbe Scheibe (Bestand bitgleich).
        let m = MarginHead {
            k_values: k_values.clone(),
            form: ValueHeadForm::Free,
            block_form: ValueHeadForm::Free,
            residual: 1.0,
            leaf: MarginLeaf::P,
            round_blocks: None,
            moments: false,
        };
        let raw: Vec<f32> = (0..22).map(|i| i as f32 * 0.37 - 3.0).collect();
        match m.main_logits(&raw, 2) {
            std::borrow::Cow::Borrowed(b) => assert!(std::ptr::eq(b, raw.as_slice())),
            std::borrow::Cow::Owned(_) => panic!("freier Kopf kopiert/rechnet die Logits"),
        }
    }

    fn weights_for_form_test(outputs: &[&str], k_len: Option<usize>, meta: Option<&str>) -> OnnxWeights {
        OnnxWeights {
            named: HashMap::new(),
            in_out: HashMap::new(),
            bn_eps: HashMap::new(),
            attn_scale: None,
            margin_graph: MarginGraph {
                k_and_residual: k_len.map(|k| vec![((0..k).map(|v| v as f32).collect(), 1.0)]).unwrap_or_default(),
                leaf_is_p: Some(true),
                outputs: outputs.iter().map(|s| s.to_string()).collect(),
            },
            input_scaling: crate::input_rescale::InputScaling::Legacy,
            value_head_param: meta.map(|s| s.to_string()),
            round_block_param: None,
            value_block: None,
            row_info: None,
        }
    }

    /// Erkennung der Kopfform: Bestand (WDL, tanh, freier Margin-Kopf, auch K = 2/3) bleibt
    /// `Free`; Kennung massgeblich und gegen den Graphen geprueft; ohne Kennung parametrisch
    /// nur bei `margin_logits` und Parameterzahl != K.
    #[test]
    fn value_head_form_detection() {
        let margin = ["policy", "value", "points", "margin_logits", "value_p", "value_eu"];
        let wdl = ["policy", "value", "points"];
        let f = |o: &[&str], k: Option<usize>, meta: Option<&str>, n: usize| value_head_form(&weights_for_form_test(o, k, meta), n);
        // Bestand ohne Kennung.
        assert_eq!(f(&wdl, None, None, 2), Ok(ValueHeadForm::Free));
        assert_eq!(f(&wdl, None, None, 1), Ok(ValueHeadForm::Free));
        assert_eq!(f(&margin, Some(111), None, 111), Ok(ValueHeadForm::Free));
        assert_eq!(f(&margin, Some(3), None, 3), Ok(ValueHeadForm::Free));
        assert_eq!(f(&margin, None, None, 2), Ok(ValueHeadForm::Free));
        // g2-b51 ohne Kennung (Export von vor der Kennung).
        assert_eq!(f(&margin, Some(111), None, 2), Ok(ValueHeadForm::Logistic));
        assert_eq!(f(&margin, Some(111), None, 3), Ok(ValueHeadForm::Logistic2));
        // Mit Kennung.
        assert_eq!(f(&margin, Some(111), Some("logistic"), 2), Ok(ValueHeadForm::Logistic));
        assert_eq!(f(&margin, Some(111), Some("logistic2"), 3), Ok(ValueHeadForm::Logistic2));
        assert!(f(&margin, Some(111), Some("logistic"), 3).is_err());
        assert!(f(&margin, Some(111), Some("logistic2"), 111).is_err());
        assert!(f(&margin, Some(111), Some("gauss"), 2).is_err());
        assert!(f(&wdl, None, Some("logistic"), 2).is_err());
    }

    /// par.10: Erkennung der Blockform. Ohne Kennung frei bei Breite K (auch K = 2/3),
    /// parametrisch bei Breite 2/3 != K; Kennung massgeblich und gegen die Breite geprueft.
    #[test]
    fn round_block_form_detection() {
        let margin = ["policy", "value", "points", "margin_logits", "margin_leaf_logits", "value_p", "value_eu"];
        let f = |meta: Option<&str>, n: usize, k: usize| {
            let mut w = weights_for_form_test(&margin, Some(k), None);
            w.round_block_param = meta.map(|s| s.to_string());
            round_block_form(&w, n, k)
        };
        assert_eq!(f(None, 111, 111), Ok(ValueHeadForm::Free));
        assert_eq!(f(None, 3, 3), Ok(ValueHeadForm::Free));
        assert_eq!(f(None, 2, 2), Ok(ValueHeadForm::Free));
        assert_eq!(f(None, 2, 111), Ok(ValueHeadForm::Logistic));
        assert_eq!(f(None, 3, 111), Ok(ValueHeadForm::Logistic2));
        assert_eq!(f(Some("free"), 111, 111), Ok(ValueHeadForm::Free));
        assert_eq!(f(Some("logistic"), 2, 111), Ok(ValueHeadForm::Logistic));
        assert_eq!(f(Some("logistic2"), 3, 111), Ok(ValueHeadForm::Logistic2));
        assert!(f(Some("logistic"), 3, 111).is_err());
        assert!(f(Some("logistic2"), 111, 111).is_err());
        assert!(f(Some("free"), 2, 111).is_err());
        assert!(f(Some("gauss"), 2, 111).is_err());
    }

    /// par.10: Tuerme-Netz mit parametrischen Rundenbloecken, Hauptkopf frei oder parametrisch.
    /// Referenz von Hand: Blockparameter auf der Wert-Fusion (gleiche Zeilengruppen wie
    /// `margin_forward`), Logits mit `parametric_margin_logits`, Wertgroessen mit
    /// `margin_values` / `margin_moments`; Hauptausgang ebenso. Erwartet bitgleich.
    #[test]
    fn towers_parametric_blocks_match_hand_computation() {
        let flat_in = 150;
        let single = synthetic_entity_net_with_flat(0x70e5_0401, flat_in);
        let k_values: Vec<f32> = (-5..=5).map(|v| v as f32).collect();
        let kb = k_values.len();
        let rounds = [1u32, 2, 3, 4, 5, 0, 2, 4, 1];
        let (planes, flats) = towers_rows(0x70e5_0405, rounds.len(), flat_in, &rounds);
        let pr: Vec<&[f32]> = planes.iter().map(|v| v.as_slice()).collect();
        let fr: Vec<&[f32]> = flats.iter().map(|v| v.as_slice()).collect();
        let n = pr.len();
        let mains = [(ValueHeadForm::Free, kb), (ValueHeadForm::Logistic, 2), (ValueHeadForm::Logistic2, 3)];
        let blocks = [(ValueHeadForm::Logistic, 2usize), (ValueHeadForm::Logistic2, 3)];
        for &(main_form, main_out) in &mains {
            for &(block_form, bp) in &blocks {
                for leaf in [MarginLeaf::P, MarginLeaf::Eu] {
                    let mut t = towers_from(&single, 0x70e5_0402, 5, main_out);
                    let mut s = 0x70e5_0403u64;
                    t.value_kind = ValueKind::Margin;
                    t.margin = Some(MarginHead {
                        k_values: k_values.clone(),
                        form: main_form,
                        block_form,
                        residual: 1.0,
                        leaf,
                        round_blocks: Some((0..MARGIN_ROUND_BLOCKS).map(|_| rand_head2(&mut s, 5, 4, bp)).collect()),
                        moments: true,
                    });
                    assert_eq!(t.round_block_form(), Some(block_form));
                    let d = t.describe();
                    assert!(d.contains(&format!("bloecke={}", block_form.as_str())), "{d}");
                    assert_eq!(d.contains("kopf="), main_form != ValueHeadForm::Free, "{d}");
                    let got = t.forward(&pr, &fr);
                    let m = t.margin.clone().unwrap();
                    let vt = t.value_tower.clone().unwrap();
                    let vs = fusion_forward(&vt.fusion0, &vt.fusion3, &t.base_features(&pr, &fr), n);
                    let hs = vt.fusion3.n_out;
                    // Hauptausgang von Hand.
                    let mut a = vec![0.0f32; n * t.value.l1.n_out];
                    t.value.l1.forward(&vs, n, &mut a, Act::Relu);
                    let mut raw = vec![0.0f32; n * main_out];
                    t.value.l2.forward(&a, n, &mut raw, Act::None);
                    let mut main = vec![0.0f32; n * kb];
                    for r in 0..n {
                        match main_form.n_params() {
                            None => main[r * kb..(r + 1) * kb].copy_from_slice(&raw[r * kb..(r + 1) * kb]),
                            Some(p) => parametric_margin_logits(&raw[r * p..(r + 1) * p], main_form, &k_values, &mut main[r * kb..(r + 1) * kb]),
                        }
                    }
                    // Bloecke von Hand, je Block nur die Zeilen seiner Runde (wie `margin_forward`).
                    let mut blk_logits: Vec<Option<Vec<f32>>> = vec![None; n];
                    for (bi, blk) in m.round_blocks.as_ref().unwrap().iter().enumerate() {
                        let rows: Vec<usize> = (0..n).filter(|&i| rounds[i] == bi as u32 + 1).collect();
                        if rows.is_empty() {
                            continue;
                        }
                        let sub: Vec<f32> = rows.iter().flat_map(|&i| vs[i * hs..(i + 1) * hs].iter().copied()).collect();
                        let mut h = vec![0.0f32; rows.len() * blk.l1.n_out];
                        blk.l1.forward(&sub, rows.len(), &mut h, Act::Relu);
                        let mut o = vec![0.0f32; rows.len() * bp];
                        blk.l2.forward(&h, rows.len(), &mut o, Act::None);
                        for (j, &i) in rows.iter().enumerate() {
                            let mut lg = vec![0.0f32; kb];
                            parametric_margin_logits(&o[j * bp..(j + 1) * bp], block_form, &k_values, &mut lg);
                            blk_logits[i] = Some(lg);
                        }
                    }
                    for i in 0..n {
                        let m_now = margin_now_from_flat(fr[i], flat_in);
                        let mrow = &main[i * kb..(i + 1) * kb];
                        let (pm, em) = margin_values(mrow, &k_values, m_now, 1.0);
                        let leaf_logits: &[f32] = blk_logits[i].as_deref().unwrap_or(mrow);
                        let (pl, el) = margin_values(leaf_logits, &k_values, m_now, 1.0);
                        let mv = got[i].margin.expect("Margin");
                        let tag = format!("{main_form:?}/{block_form:?}/{leaf:?} Zeile {i}");
                        let want_block = if (1..=4).contains(&rounds[i]) { Some(rounds[i] as u8) } else { None };
                        assert_eq!(mv.round_block, want_block, "{tag}");
                        assert_eq!(mv.value_p.to_bits(), pl.to_bits(), "{tag}: value_p");
                        assert_eq!(mv.value_eu.to_bits(), el.to_bits(), "{tag}: value_eu");
                        assert_eq!(mv.value_p_main.to_bits(), pm.to_bits(), "{tag}: value_p_main");
                        assert_eq!(mv.value_eu_main.to_bits(), em.to_bits(), "{tag}: value_eu_main");
                        assert_eq!(mv.moments, Some(margin_moments(leaf_logits, &k_values, m_now, 1.0)), "{tag}: Momente");
                        let v = match leaf {
                            MarginLeaf::P => pl,
                            MarginLeaf::Eu => el,
                        };
                        assert_eq!(got[i].value.to_bits(), (2.0 * v - 1.0).to_bits(), "{tag}: value");
                    }
                    // Batch und Einzelzeile (andere Gruppengroesse im Kernel).
                    let one = t.forward(&pr[2..3], &fr[2..3]);
                    assert!((one[0].value - got[2].value).abs() < 1e-5);
                }
            }
        }
    }

    /// Optionaler End-zu-End-Test an einem exportierten Mini-g2-b51-ONNX (Pfad in
    /// `TEST_B51_MINI_ONNX`): Laden erzwungen nativ, also MIT der Lade-Selbstpruefung gegen
    /// tract (net.rs `build_entity_native`, Toleranz ENTITY_NATIVE_SELFCHECK_TOL), und die
    /// native Beschreibung nennt die Kopfform. Ohne Variable bricht der Test laut ab
    /// (2026-12-08: vorher stilles `return`, Regel 5 von tools/check_conventions.py).
    #[test]
    #[ignore = "braucht ein exportiertes Mini-ONNX (TEST_B51_MINI_ONNX)"]
    fn parametric_head_onnx_loads_native_with_selfcheck() {
        let path = std::env::var("TEST_B51_MINI_ONNX").expect("TEST_B51_MINI_ONNX nicht gesetzt");
        let want = std::env::var("TEST_B51_MINI_FORM").unwrap_or_else(|_| "logistic".into());
        let net = crate::net::Net::load_auto_forcing_native(&path).expect("nativ laden samt Selbstpruefung");
        let nat = net.native().expect("nativ");
        let desc = nat.describe();
        assert!(desc.contains(&format!("kopf={want}")), "{desc}");
        // Zusaetzlich zur Selbstpruefung (deren Zufallszeilen haben |m_now| bis 100, der Wert
        // ist dort meist gesaettigt): value/value_p/value_eu gegen tract auf 10 Zeilen mit
        // Runden 1..5 und verbuchter Margin m_now = -5..4 (Punktefelder fest gesetzt).
        let crate::net::InputLayout::PlanesPlusFlat { flat, .. } = net.layout() else { panic!("Layout") };
        let src = crate::features::NUM_PLANES_VALUES;
        let mut seed = 0x0b51_0001u64;
        let rows: Vec<Vec<f32>> = (0..10)
            .map(|i| {
                let mut r: Vec<f32> = (0..src + flat).map(|_| 0.5 + 0.5 * rnd(&mut seed)).collect();
                r[src + MARGIN_FLAT_ROUND_INDEX] = (1 + i % 5) as f32 / MARGIN_FLAT_ROUND_SCALE;
                r[src + MARGIN_FLAT_EGO_SCORE_INDEX] = 0.30;
                r[src + MARGIN_FLAT_OPP_SCORE_INDEX] = 0.30 - (i as f32 - 5.0) / MARGIN_FLAT_SCORE_SCALE;
                r
            })
            .collect();
        let refs: Vec<&[f32]> = rows.iter().map(|v| v.as_slice()).collect();
        let (mut worst, mut unsaturated) = (0.0f32, 0usize);
        for chunk in refs.chunks(5) {
            let want = crate::net::tract_named_outputs_for_test(&path, chunk).expect("tract");
            let got = crate::net::native_outputs_for(nat, net.layout(), chunk).expect("nativ");
            let get = |n: &str| want.iter().find(|(k, _)| k == n).map(|(_, v)| v.clone()).expect(n);
            let fields: [(&str, Vec<f32>); 3] = [
                ("value", got.iter().map(|o| o.value).collect()),
                ("value_p", got.iter().map(|o| o.margin.unwrap().value_p).collect()),
                ("value_eu", got.iter().map(|o| o.margin.unwrap().value_eu).collect()),
            ];
            for (field, native) in fields {
                for (a, b) in get(field).iter().zip(native.iter()) {
                    assert!((a - b).abs() <= 1e-3, "{field}: tract {a} nativ {b}");
                    worst = worst.max((a - b).abs());
                }
            }
            unsaturated += got.iter().filter(|o| (0.01..0.99).contains(&o.margin.unwrap().value_p)).count();
        }
        eprintln!("max. Abweichung value/value_p/value_eu nativ gegen tract: {worst:.2e}, ungesaettigt {unsaturated}/10");
        assert!(unsaturated > 0, "alle Zeilen gesaettigt -- Vergleich ohne Aussage");
        eprintln!("{desc}");
    }

    /// par.10: End-zu-End-Test an einem exportierten Mini-Tuerme-ONNX mit parametrischen
    /// Rundenbloecken (Pfad in `TEST_A1_PARAM_MINI_ONNX`, erwartete Teile der nativen
    /// Beschreibung kommagetrennt in `TEST_A1_PARAM_MINI_DESC`, z.B. "bloecke=logistic"): Laden
    /// erzwungen nativ samt Lade-Selbstpruefung gegen tract, dann value/value_p/value_eu gegen
    /// tract auf 10 Zeilen der Runden 1..5 (Runden 1..4 lesen den Block).
    #[test]
    #[ignore = "braucht ein exportiertes Mini-ONNX (TEST_A1_PARAM_MINI_ONNX)"]
    fn parametric_blocks_onnx_load_native_with_selfcheck() {
        let path = std::env::var("TEST_A1_PARAM_MINI_ONNX").expect("TEST_A1_PARAM_MINI_ONNX nicht gesetzt");
        let parts = std::env::var("TEST_A1_PARAM_MINI_DESC").unwrap_or_default();
        let net = crate::net::Net::load_auto_forcing_native(&path).expect("nativ laden samt Selbstpruefung");
        let nat = net.native().expect("nativ");
        let desc = nat.describe();
        for part in parts.split(',').filter(|p| !p.is_empty()) {
            assert!(desc.contains(part), "{part} fehlt in {desc}");
        }
        let crate::net::InputLayout::PlanesPlusFlat { flat, .. } = net.layout() else { panic!("Layout") };
        let src = crate::features::NUM_PLANES_VALUES;
        let mut seed = 0x0a1b_0001u64;
        let rows: Vec<Vec<f32>> = (0..10)
            .map(|i| {
                let mut r: Vec<f32> = (0..src + flat).map(|_| 0.5 + 0.5 * rnd(&mut seed)).collect();
                r[src + MARGIN_FLAT_ROUND_INDEX] = (1 + i % 5) as f32 / MARGIN_FLAT_ROUND_SCALE;
                r[src + MARGIN_FLAT_EGO_SCORE_INDEX] = 0.30;
                r[src + MARGIN_FLAT_OPP_SCORE_INDEX] = 0.30 - (i as f32 - 5.0) / MARGIN_FLAT_SCORE_SCALE;
                r
            })
            .collect();
        let refs: Vec<&[f32]> = rows.iter().map(|v| v.as_slice()).collect();
        let (mut worst, mut blocks_read) = (0.0f32, 0usize);
        for chunk in refs.chunks(5) {
            let want = crate::net::tract_named_outputs_for_test(&path, chunk).expect("tract");
            let got = crate::net::native_outputs_for(nat, net.layout(), chunk).expect("nativ");
            let get = |n: &str| want.iter().find(|(k, _)| k == n).map(|(_, v)| v.clone()).expect(n);
            let fields: [(&str, Vec<f32>); 3] = [
                ("value", got.iter().map(|o| o.value).collect()),
                ("value_p", got.iter().map(|o| o.margin.unwrap().value_p).collect()),
                ("value_eu", got.iter().map(|o| o.margin.unwrap().value_eu).collect()),
            ];
            for (field, native) in fields {
                for (a, b) in get(field).iter().zip(native.iter()) {
                    assert!((a - b).abs() <= 1e-3, "{field}: tract {a} nativ {b}");
                    worst = worst.max((a - b).abs());
                }
            }
            blocks_read += got.iter().filter(|o| o.margin.unwrap().round_block.is_some()).count();
        }
        eprintln!("max. Abweichung value/value_p/value_eu nativ gegen tract: {worst:.2e}, Blockzeilen {blocks_read}/10");
        assert_eq!(blocks_read, 8, "Runden 1..4 muessen den Block lesen");
        eprintln!("{desc}");
    }

    // ── Tiling-Modul (Arm D3, par.4i-h-5) ───────────────────────────────────

    const D3_FREE: usize = 828;
    const D3_FULL: usize = 920;

    /// Modul aus gegebenen Schichten (`in_out`-Layout), ohne ONNX.
    fn d3_module(body: Vec<Linear>, out: Linear, extra: usize) -> TilingModuleNet {
        let full = tiling_model_width(D3_FREE, D3_FREE).expect("Breite");
        let free_positions: Vec<usize> =
            (0..full).filter(|i| !crate::features::SOLVER_INPUT_INDICES.contains(i)).collect();
        TilingModuleNet { in_width: D3_FREE, body, out, extra, free_positions }
    }

    /// Einheits-Auswahl: Ausgang j (< 92) = Eingang j, Rest 0; Bias `bias` (Laenge `n_out`).
    fn d3_pick_first(k: usize, n_out: usize, bias: &[f32]) -> Linear {
        let mut w = vec![0.0f32; k * n_out];
        for j in 0..crate::features::SOLVER_INPUT_VALUES.min(n_out) {
            w[j * n_out + j] = 1.0;
        }
        Linear::from_in_out(&w, k, n_out, bias)
    }

    /// Engine-Zeile (828, positiv) und der Basisnetz-Vektor (920), dessen Loeser-Stellen dieselben
    /// Werte tragen, die ein Modul "nimm die ersten 92 Eingaenge" liefert.
    fn d3_rows(seed: u64, n: usize) -> (Vec<Vec<f32>>, Vec<Vec<f32>>, Vec<Vec<f32>>) {
        let mut s = seed;
        let planes: Vec<Vec<f32>> = (0..n).map(|_| rand_vec(&mut s, 3 * TOKENS, 0.5, 0.5)).collect();
        let free: Vec<Vec<f32>> = (0..n).map(|_| rand_vec(&mut s, D3_FREE, 0.45, 0.55)).collect();
        let full: Vec<Vec<f32>> = free
            .iter()
            .map(|x| {
                let mut r = vec![0.0f32; D3_FULL];
                let mut next = 0;
                for i in 0..D3_FULL {
                    if !crate::features::SOLVER_INPUT_INDICES.contains(&i) {
                        r[i] = x[next];
                        next += 1;
                    }
                }
                for (j, &i) in crate::features::SOLVER_INPUT_INDICES.iter().enumerate() {
                    r[i] = x[j];
                }
                r
            })
            .collect();
        (planes, free, full)
    }

    fn d3_close(a: &[EntityOutput], b: &[EntityOutput], tol: f32) {
        assert_eq!(a.len(), b.len());
        for (i, (x, y)) in a.iter().zip(b.iter()).enumerate() {
            assert_eq!(x.policy.len(), y.policy.len());
            for (u, v) in x.policy.iter().zip(y.policy.iter()) {
                assert!((u - v).abs() <= tol, "Zeile {i} policy {u} gegen {v}");
            }
            assert!((x.value - y.value).abs() <= tol, "Zeile {i} value {} gegen {}", x.value, y.value);
            assert!((x.points - y.points).abs() <= tol, "Zeile {i} points");
            assert!((x.opp_points.unwrap() - y.opp_points.unwrap()).abs() <= tol, "Zeile {i} opp_points");
        }
    }

    fn d3_max_gap(a: &[EntityOutput], b: &[EntityOutput]) -> f32 {
        a.iter()
            .zip(b.iter())
            .flat_map(|(x, y)| x.policy.iter().zip(y.policy.iter()).map(|(u, v)| (u - v).abs()))
            .fold(0.0f32, f32::max)
    }

    /// Liefert das Modul genau die Werte, die im 920er-Vektor an den Loeser-Stellen stehen, ist das
    /// Gesamtnetz gleich dem Basisnetz auf diesem Vektor (Tiling-Pfad = Bestandspfad), mit einer
    /// verborgenen Schicht und mit nur der Ausgabeschicht (layers = 1).
    #[test]
    fn tiling_module_giving_the_real_solver_values_equals_base_net() {
        let base = synthetic_entity_net_with_flat(0xd300_0001, D3_FULL);
        let (planes, free, full) = d3_rows(0xd300_0002, 4);
        let pl: Vec<&[f32]> = planes.iter().map(|v| v.as_slice()).collect();
        let fr: Vec<&[f32]> = free.iter().map(|v| v.as_slice()).collect();
        let fu: Vec<&[f32]> = full.iter().map(|v| v.as_slice()).collect();
        let want = base.forward(&pl, &fu);
        let zero = vec![0.0f32; 92];
        // (a) eine verborgene Schicht 828 -> 92 (ReLU, Eingaenge positiv), dann Einheit 92 -> 92.
        let mut net = base.clone();
        net.tiling = Some(d3_module(vec![d3_pick_first(D3_FREE, 92, &zero)], d3_pick_first(92, 92, &zero), 0));
        d3_close(&net.forward(&pl, &fr), &want, 1e-6);
        // (b) layers = 1: nur die Ausgabeschicht liest den Engine-Eingang.
        let mut net1 = base.clone();
        net1.tiling = Some(d3_module(Vec::new(), d3_pick_first(D3_FREE, 92, &zero), 0));
        d3_close(&net1.forward(&pl, &fr), &want, 1e-6);
        // Gegenprobe: ein Modul, das etwas anderes liefert, aendert die Ausgabe (der Test sieht etwas).
        let mut wrong = base.clone();
        wrong.tiling = Some(d3_module(Vec::new(), d3_pick_first(D3_FREE, 92, &vec![0.5f32; 92]), 0));
        assert!(d3_max_gap(&wrong.forward(&pl, &fr), &want) > 1e-4, "Gegenprobe zeigt keinen Unterschied");
        // Ohne Modul: `forward` ist der Bestandspfad (gleiche Zeilen -> gleiche Ausgabe wie vor D3).
        let again = base.forward(&pl, &fu);
        d3_close(&again, &want, 0.0);
    }

    /// Zusatzkanaele: die k Zusatzwerte gehen als Zusatzspalten durch `flat0` (BN eingefaltet) und
    /// wirken wie ein Zusatz-Bias des Basisnetzes `e^T W_extra`.
    #[test]
    fn tiling_extra_channels_equal_a_bias_shift_of_the_base_flat_layer() {
        let k = 3usize;
        let fh = 6usize;
        let mut base = synthetic_entity_net_with_flat(0xd300_0011, D3_FULL);
        let mut s = 0xd300_0012u64;
        let w_full = rand_vec(&mut s, (D3_FULL + k) * fh, 0.3, 0.0);
        let b = rand_vec(&mut s, fh, 0.1, 0.0);
        let e = [0.5f32, -1.0, 2.0];
        // Basisnetz mit Zusatzspalten (flat0.k = 920 + k)
        let mut with_extra = base.clone();
        with_extra.flat0 = Linear::from_in_out(&w_full, D3_FULL + k, fh, &b);
        let mut bias2 = b.clone();
        for o in 0..fh {
            for t in 0..k {
                bias2[o] += e[t] * w_full[(D3_FULL + t) * fh + o];
            }
        }
        // Referenz: gewoehnliches Basisnetz mit verschobenem Bias auf dem 920er-Vektor.
        base.flat0 = Linear::from_in_out(&w_full[..D3_FULL * fh], D3_FULL, fh, &bias2);
        let mut bias_ext = vec![0.0f32; 92 + k];
        bias_ext[92..].copy_from_slice(&e);
        with_extra.tiling = Some(d3_module(Vec::new(), d3_pick_first(D3_FREE, 92 + k, &bias_ext), k));
        let (planes, free, full) = d3_rows(0xd300_0013, 3);
        let pl: Vec<&[f32]> = planes.iter().map(|v| v.as_slice()).collect();
        let fr: Vec<&[f32]> = free.iter().map(|v| v.as_slice()).collect();
        let fu: Vec<&[f32]> = full.iter().map(|v| v.as_slice()).collect();
        let want = base.forward(&pl, &fu);
        let got = with_extra.forward(&pl, &fr);
        d3_close(&got, &want, 1e-5);
        // Die Zusatzwerte wirken wirklich (ohne sie weicht die Ausgabe ab).
        let mut no_e = with_extra.clone();
        no_e.tiling = Some(d3_module(Vec::new(), d3_pick_first(D3_FREE, 92 + k, &vec![0.0f32; 92 + k]), k));
        assert!(d3_max_gap(&no_e.forward(&pl, &fr), &want) > 1e-5, "Zusatzkanaele ohne Wirkung");
    }

    /// Einsetzung: Loeser-Stellen = Modulwerte, uebrige Stellen = Eingang in Reihenfolge, hinten die
    /// Zusatzwerte; die Indexliste ist die einzige in Rust (`features::SOLVER_INPUT_INDICES`).
    #[test]
    fn tiling_assembly_places_values_and_extras() {
        let idx = crate::features::SOLVER_INPUT_INDICES;
        assert_eq!(idx.len(), 92);
        assert_eq!((idx[0], idx[1], idx[2], idx[91]), (89, 141, 794, 883));
        assert!(idx.windows(2).all(|w| w[0] < w[1]), "aufsteigend");
        let m = d3_module(Vec::new(), d3_pick_first(D3_FREE, 94, &{
            let mut b = vec![0.0f32; 94];
            b[92] = 7.0;
            b[93] = 8.0;
            b
        }), 2);
        assert_eq!(m.free_positions.len(), D3_FREE);
        assert!(m.free_positions.windows(2).all(|w| w[0] < w[1]));
        assert!(m.free_positions.iter().all(|i| !idx.contains(i)));
        let x: Vec<f32> = (0..D3_FREE).map(|i| 1.0 + i as f32).collect();
        let rows = m.assemble_rows(&[x.as_slice()], D3_FULL);
        assert_eq!(rows.len(), D3_FULL + 2);
        for (j, &i) in idx.iter().enumerate() {
            assert_eq!(rows[i], x[j], "Loeser-Stelle {i}");
        }
        for (j, &i) in m.free_positions.iter().enumerate() {
            assert_eq!(rows[i], x[j], "freie Stelle {i}");
        }
        assert_eq!(&rows[D3_FULL..], &[7.0, 8.0]);
    }

    #[test]
    fn tiling_width_checks_reject_wrong_widths() {
        assert_eq!(tiling_model_width(828, 828), Ok(920));
        assert!(tiling_model_width(827, 828).is_err(), "Modul und Engine-Eingang uneins");
        assert!(tiling_model_width(10, 10).is_err(), "Vektor zu schmal fuer die Loeser-Stellen");
    }

    fn raw(dims: &[usize], seed: &mut u64, scale: f32, offset: f32) -> RawTensor {
        RawTensor { dims: dims.to_vec(), data: rand_vec(seed, dims.iter().product(), scale, offset) }
    }

    fn empty_weights(named: HashMap<String, RawTensor>, bn_eps: HashMap<String, f32>) -> OnnxWeights {
        OnnxWeights {
            named,
            in_out: HashMap::new(),
            bn_eps,
            attn_scale: None,
            margin_graph: MarginGraph::default(),
            input_scaling: crate::input_rescale::InputScaling::Legacy,
            value_head_param: None,
            round_block_param: None,
            value_block: None,
            row_info: None,
        }
    }

    /// Die BN-Faltung der Zusatzspalten: `s * (W x + b + E e + eb - mean) + beta` mit
    /// `s = gamma / sqrt(var + eps)`, gegen die ungefaltete Rechnung; ohne Zusatz bitgleich zu
    /// `linear_gemm_bn`.
    #[test]
    fn extra_columns_fold_into_the_batch_norm_like_the_graph_hook() {
        let (n_out, k, ke) = (5usize, 7usize, 3usize);
        let mut s = 0xd300_0021u64;
        let mut named: HashMap<String, RawTensor> = HashMap::new();
        named.insert("f.0.weight".into(), raw(&[n_out, k], &mut s, 0.4, 0.0));
        named.insert("f.0.bias".into(), raw(&[n_out], &mut s, 0.2, 0.0));
        named.insert("f.1.weight".into(), raw(&[n_out], &mut s, 0.3, 1.0));
        named.insert("f.1.bias".into(), raw(&[n_out], &mut s, 0.3, 0.0));
        named.insert("f.1.running_mean".into(), raw(&[n_out], &mut s, 0.3, 0.1));
        named.insert("f.1.running_var".into(), raw(&[n_out], &mut s, 0.2, 0.7));
        named.insert("ex.weight".into(), raw(&[n_out, ke], &mut s, 0.5, 0.0));
        named.insert("ex.bias".into(), raw(&[n_out], &mut s, 0.5, 0.0));
        let mut eps = HashMap::new();
        eps.insert("f.1".to_string(), 1e-5f32);
        let w = empty_weights(named, eps);
        let plain = w.linear_gemm_bn("f.0", "f.1").expect("plain");
        let ext0 = w.linear_gemm_bn_ext("f.0", "f.1", None).expect("ext none");
        assert_eq!((plain.k, plain.packed.clone(), plain.bias.clone()), (ext0.k, ext0.packed, ext0.bias));
        let ext = w.linear_gemm_bn_ext("f.0", "f.1", Some("ex")).expect("ext");
        assert_eq!((ext.k, ext.n_out), (k + ke, n_out));
        let x = rand_vec(&mut s, k + ke, 1.0, 0.0);
        let mut got = vec![0.0f32; n_out];
        ext.forward(&x, 1, &mut got, Act::None);
        fn tv<'a>(w: &'a OnnxWeights, n: &str) -> &'a [f32] {
            &w.named[n].data
        }
        let t = |n: &str| tv(&w, n);
        for o in 0..n_out {
            let mut z = t("f.0.bias")[o] + t("ex.bias")[o];
            for i in 0..k {
                z += t("f.0.weight")[o * k + i] * x[i];
            }
            for j in 0..ke {
                z += t("ex.weight")[o * ke + j] * x[k + j];
            }
            let want = t("f.1.weight")[o] * (z - t("f.1.running_mean")[o]) / (t("f.1.running_var")[o] + 1e-5).sqrt()
                + t("f.1.bias")[o];
            assert!((got[o] - want).abs() < 1e-4, "Ausgang {o}: gefaltet {} gegen Graph {want}", got[o]);
        }
        // falsche Form der Zusatzgewichte: laut
        let mut bad = w;
        bad.named.insert("ex.weight".into(), RawTensor { dims: vec![n_out + 1, ke], data: vec![0.0; (n_out + 1) * ke] });
        assert!(bad.linear_gemm_bn_ext("f.0", "f.1", Some("ex")).is_err());
    }

    /// Das Modul aus Initializern: Namen `tiling_module.body.{0,2}` / `.out`, Breitenpruefung,
    /// Zahl der Zusatzkanaele aus der Ausgangsbreite.
    #[test]
    fn tiling_module_reads_its_initializers_and_checks_widths() {
        let mut s = 0xd300_0031u64;
        let mut named: HashMap<String, RawTensor> = HashMap::new();
        let mut put = |name: &str, out: usize, inp: usize, s: &mut u64| {
            named.insert(format!("tiling_module.{name}.weight"), raw(&[out, inp], s, 0.1, 0.0));
            named.insert(format!("tiling_module.{name}.bias"), raw(&[out], s, 0.1, 0.0));
        };
        put("body.0", 16, D3_FREE, &mut s);
        put("body.2", 16, 16, &mut s);
        put("out", 92 + 4, 16, &mut s);
        let w = empty_weights(named, HashMap::new());
        let m = TilingModuleNet::from_weights(&w, D3_FREE).expect("lesen");
        assert_eq!((m.body.len(), m.extra, m.in_width), (2, 4, D3_FREE));
        // Breitentest: anderer Engine-Eingang -> Fehler, nicht stilles Abschneiden
        assert!(TilingModuleNet::from_weights(&w, D3_FREE - 1).is_err());
        // Ausgabe schmaler als 92 -> Fehler
        let mut w2 = empty_weights(HashMap::new(), HashMap::new());
        w2.named.insert("tiling_module.out.weight".into(), raw(&[91, D3_FREE], &mut s, 0.1, 0.0));
        w2.named.insert("tiling_module.out.bias".into(), raw(&[91], &mut s, 0.1, 0.0));
        assert!(TilingModuleNet::from_weights(&w2, D3_FREE).is_err());
        // Ganze Kette: Gesamtnetz-Zeilenbreite = 920 + k
        let rows = m.assemble_rows(&[vec![0.5f32; D3_FREE].as_slice()], D3_FULL);
        assert_eq!(rows.len(), D3_FULL + 4);
    }
}
