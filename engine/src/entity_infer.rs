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
//! ## Rechenweg (je Stichprobe; Batch = Zeilen nebeneinander)
//!
//! 1. Planes [C,6,6] -> 36 Tokens mit C Merkmalen (Token t, Merkmal c =
//!    planes[c*36 + t]), Einbettung C -> d plus Positions-Einbettung.
//! 2. `L` Pre-LN-Bloecke: x += Attn(LN1(x)); x += FFN(LN2(x)), FFN d -> 2d -> d mit ReLU.
//!    Attention mit `H` Koepfen, dk = d/H, Skala dk^-0.5 (aus dem Graphen gelesen).
//! 3. Abschluss-LN, abgeflacht Token-major ([36*d], wie `flatten(1)` in torch).
//! 4. Flach-Zweig 888 -> 512 (BN eingefaltet) ReLU; Fusion [36d + 512] -> 512
//!    (BN eingefaltet) ReLU -> 512 ReLU; Koepfe policy / value / points / opp_points.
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
}

/// Ausgaenge einer Stichprobe (Vertrag wie `net.rs`: moon/ownership fehlen).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EntityOutput {
    pub policy: Vec<f32>,
    pub value: f32,
    pub points: f32,
    /// `None`, wenn das Netz keinen `opp_points`-Kopf hat.
    pub opp_points: Option<f32>,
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
    points: Head2,
    opp_points: Option<Head2>,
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

/// Liest Initializer und Knoten des ONNX und loest die Rollen der Gewichte auf.
struct OnnxWeights {
    named: HashMap<String, RawTensor>,
    /// Rolle "<praefix>.weight" -> Gewicht im Layout [in][out].
    in_out: HashMap<String, RawTensor>,
    bn_eps: HashMap<String, f32>,
    attn_scale: Option<f32>,
}

impl OnnxWeights {
    fn load(path: &str) -> Result<OnnxWeights, String> {
        let proto = tract_onnx::onnx()
            .proto_model_for_path(path)
            .map_err(|e| format!("{path}: ONNX-Protobuf nicht lesbar: {e}"))?;
        let graph = proto.graph.as_ref().ok_or_else(|| format!("{path}: ONNX ohne Graph"))?;
        let mut named: HashMap<String, RawTensor> = HashMap::new();
        for t in &graph.initializer {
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
                "Softmax" => {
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
        Ok(OnnxWeights { named, in_out, bn_eps, attn_scale })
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
        let (n_out, k, mut w, mut b) = self.gemm(prefix)?;
        let g = self.vec(&format!("{bn}.weight"), n_out)?;
        let beta = self.vec(&format!("{bn}.bias"), n_out)?;
        let mean = self.vec(&format!("{bn}.running_mean"), n_out)?;
        let var = self.vec(&format!("{bn}.running_var"), n_out)?;
        let eps = *self.bn_eps.get(bn).ok_or_else(|| format!("BatchNormalization {bn} nicht im Graphen"))?;
        for o in 0..n_out {
            let s = g[o] / (var[o] + eps).sqrt();
            for i in 0..k {
                w[o * k + i] *= s;
            }
            b[o] = (b[o] - mean[o]) * s + beta[o];
        }
        Ok(Linear::from_out_in(&w, n_out, k, &b))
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

    /// Laedt das Netz aus der ONNX-Datei. `channels`/`flat_in` sind die
    /// Eingangsbreiten, die tract fuer dasselbe ONNX erkannt hat
    /// (`InputLayout::PlanesPlusFlat`), und werden gegen die Gewichte geprueft.
    pub fn load(path: &str, channels: usize, flat_in: usize) -> Result<EntityNet, String> {
        let w = OnnxWeights::load(path)?;
        if w.named.keys().any(|k| k.starts_with("moon_order_head.")) {
            return Err("Mondkopf vorhanden -- vom nativen Pfad nicht unterstuetzt".into());
        }
        let pos = w.named.get("conv.pos").ok_or("conv.pos fehlt (kein Entity-Netz)")?;
        if pos.dims.len() != 3 || pos.dims[1] != TOKENS {
            return Err(format!("conv.pos: Form {:?} statt [1, 36, d]", pos.dims));
        }
        let d = pos.dims[2];
        let scale = w.attn_scale.ok_or("Attention-Skala nicht im Graphen gefunden")?;
        let dk_f = 1.0 / (scale * scale);
        let dk = dk_f.round() as usize;
        if dk == 0 || (dk_f - dk as f32).abs() > 1e-3 || d % dk != 0 {
            return Err(format!("Attention-Skala {scale} ergibt kein ganzzahliges dk fuer d={d}"));
        }
        let heads = d / dk;
        let embed = w.linear_matmul("conv.embed", channels, d)?;
        let mut n_blocks = 0;
        while w.named.contains_key(&format!("conv.blocks.{n_blocks}.norm1.weight")) {
            n_blocks += 1;
        }
        if n_blocks == 0 {
            return Err("keine conv.blocks.* gefunden".into());
        }
        let mut blocks = Vec::with_capacity(n_blocks);
        for bi in 0..n_blocks {
            let p = format!("conv.blocks.{bi}");
            let ffn_w = w
                .in_out
                .get(&format!("{p}.ffn.0.weight"))
                .ok_or_else(|| format!("{p}.ffn.0.weight nicht gefunden"))?;
            let hidden = ffn_w.dims.get(1).copied().unwrap_or(0);
            blocks.push(Block {
                ln1_g: w.vec(&format!("{p}.norm1.weight"), d)?,
                ln1_b: w.vec(&format!("{p}.norm1.bias"), d)?,
                qkv: w.linear_matmul(&format!("{p}.attn.qkv"), d, 3 * d)?,
                out: w.linear_matmul(&format!("{p}.attn.out"), d, d)?,
                ln2_g: w.vec(&format!("{p}.norm2.weight"), d)?,
                ln2_b: w.vec(&format!("{p}.norm2.bias"), d)?,
                ffn1: w.linear_matmul(&format!("{p}.ffn.0"), d, hidden)?,
                ffn2: w.linear_matmul(&format!("{p}.ffn.2"), hidden, d)?,
            });
        }
        let flat0 = w.linear_gemm_bn("flat_branch.0", "flat_branch.1")?;
        if flat0.k != flat_in {
            return Err(format!("flat_branch.0: Eingang {} statt {flat_in}", flat0.k));
        }
        let fusion0 = w.linear_gemm_bn("fusion.0", "fusion.1")?;
        if fusion0.k != TOKENS * d + flat0.n_out {
            return Err(format!("fusion.0: Eingang {} statt {}", fusion0.k, TOKENS * d + flat0.n_out));
        }
        let fusion3 = w.linear_gemm("fusion.3")?;
        let policy = if w.named.contains_key("policy_head.2.weight") {
            vec![w.linear_gemm("policy_head.0")?, w.linear_gemm("policy_head.2")?]
        } else {
            vec![w.linear_gemm("policy_head.0")?]
        };
        let value = w.head2("value_head")?;
        let value_kind = match value.l2.n_out {
            2 => ValueKind::Wdl,
            1 => ValueKind::Tanh,
            n => return Err(format!("value_head.2: {n} Ausgaenge (erwartet 1 oder 2)")),
        };
        let points = w.head2("points_head")?;
        if points.l2.n_out != 1 {
            return Err(format!("points_head.2: {} Ausgaenge -- nur der tanh-Kopf (1) wird unterstuetzt", points.l2.n_out));
        }
        let opp_points =
            if w.named.contains_key("opp_points_head.0.weight") { Some(w.head2("opp_points_head")?) } else { None };
        Ok(EntityNet {
            channels,
            d,
            heads,
            dk,
            scale,
            flat_in,
            embed,
            pos: pos.data.clone(),
            blocks,
            norm_g: w.vec("conv.norm.weight", d)?,
            norm_b: w.vec("conv.norm.bias", d)?,
            flat0,
            fusion0,
            fusion3,
            policy,
            value,
            value_kind,
            points,
            opp_points,
        })
    }

    pub fn has_opp_head(&self) -> bool {
        self.opp_points.is_some()
    }

    /// Kurzbeschreibung fuer Logs.
    pub fn describe(&self) -> String {
        format!(
            "Entity C={} d={} Bloecke={} Koepfe={} dk={} flach={} policy={} value={:?} opp={}",
            self.channels,
            self.d,
            self.blocks.len(),
            self.heads,
            self.dk,
            self.flat_in,
            self.policy.last().map(|l| l.n_out).unwrap_or(0),
            self.value_kind,
            self.opp_points.is_some()
        )
    }

    /// Vorwaertslauf fuer `planes.len()` Stichproben. `planes[i]` hat
    /// `channels*36` Werte (Kanal-major wie das ONNX), `flats[i]` `flat_in` Werte.
    pub fn forward(&self, planes: &[&[f32]], flats: &[&[f32]]) -> Vec<EntityOutput> {
        let n = planes.len();
        assert_eq!(n, flats.len());
        if n == 0 {
            return Vec::new();
        }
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
        // 2. Einbettung + Position
        let mut x = vec![0.0f32; rows * d];
        self.embed.forward(&tok, rows, &mut x, Act::None);
        for s in 0..n {
            for (xv, pv) in x[s * TOKENS * d..(s + 1) * TOKENS * d].iter_mut().zip(self.pos.iter()) {
                *xv += *pv;
            }
        }
        // 3. Bloecke
        let mut z = vec![0.0f32; rows * d];
        let mut qkv = vec![0.0f32; rows * 3 * d];
        let mut att = vec![0.0f32; rows * d];
        let mut tmp = vec![0.0f32; rows * d];
        let ffn_hidden = self.blocks.iter().map(|b| b.ffn1.n_out).max().unwrap_or(0);
        let mut hid = vec![0.0f32; rows * ffn_hidden];
        for b in &self.blocks {
            layer_norm(&x, rows, d, &b.ln1_g, &b.ln1_b, &mut z);
            b.qkv.forward(&z, rows, &mut qkv, Act::None);
            for s in 0..n {
                let q = &qkv[s * TOKENS * 3 * d..(s + 1) * TOKENS * 3 * d];
                let o = &mut att[s * TOKENS * d..(s + 1) * TOKENS * d];
                for h in 0..self.heads {
                    attention_head(q, d, h, self.dk, self.scale, o);
                }
            }
            b.out.forward(&att, rows, &mut tmp, Act::None);
            x.iter_mut().zip(tmp.iter()).for_each(|(a, t)| *a += *t);
            layer_norm(&x, rows, d, &b.ln2_g, &b.ln2_b, &mut z);
            let fh = b.ffn1.n_out;
            b.ffn1.forward(&z, rows, &mut hid[..rows * fh], Act::Relu);
            b.ffn2.forward(&hid[..rows * fh], rows, &mut tmp, Act::None);
            x.iter_mut().zip(tmp.iter()).for_each(|(a, t)| *a += *t);
        }
        // 4. Abschluss-LN, direkt in den Fusions-Eingang [n][36d + flat_hidden]
        let fh = self.flat0.n_out;
        let fin = TOKENS * d + fh;
        layer_norm(&x, rows, d, &self.norm_g, &self.norm_b, &mut z);
        let mut flat_in = vec![0.0f32; n * self.flat_in];
        for (s, f) in flats.iter().enumerate() {
            flat_in[s * self.flat_in..(s + 1) * self.flat_in].copy_from_slice(&f[..self.flat_in]);
        }
        let mut fh_out = vec![0.0f32; n * fh];
        self.flat0.forward(&flat_in, n, &mut fh_out, Act::Relu);
        let mut fusion_in = vec![0.0f32; n * fin];
        for s in 0..n {
            fusion_in[s * fin..s * fin + TOKENS * d].copy_from_slice(&z[s * TOKENS * d..(s + 1) * TOKENS * d]);
            fusion_in[s * fin + TOKENS * d..(s + 1) * fin].copy_from_slice(&fh_out[s * fh..(s + 1) * fh]);
        }
        let hs = self.fusion0.n_out;
        let mut h1 = vec![0.0f32; n * hs];
        self.fusion0.forward(&fusion_in, n, &mut h1, Act::Relu);
        let mut shared = vec![0.0f32; n * self.fusion3.n_out];
        self.fusion3.forward(&h1, n, &mut shared, Act::Relu);
        // 5. Koepfe
        let policy = {
            let mut cur = shared.clone();
            for (li, l) in self.policy.iter().enumerate() {
                let mut nxt = vec![0.0f32; n * l.n_out];
                let act = if li + 1 < self.policy.len() { Act::Relu } else { Act::None };
                l.forward(&cur, n, &mut nxt, act);
                cur = nxt;
            }
            cur
        };
        let n_pol = self.policy.last().map(|l| l.n_out).unwrap_or(0);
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
        (0..n)
            .map(|s| {
                let value = match self.value_kind {
                    ValueKind::Wdl => {
                        let (a, b) = (v_raw[2 * s], v_raw[2 * s + 1]);
                        let m = a.max(b);
                        let (ea, eb) = ((a - m).exp(), (b - m).exp());
                        2.0 * (eb / (ea + eb)) - 1.0
                    }
                    ValueKind::Tanh => v_raw[s].tanh(),
                };
                EntityOutput {
                    policy: policy[s * n_pol..(s + 1) * n_pol].to_vec(),
                    value,
                    points: p_raw[s].tanh(),
                    opp_points: o_raw.as_ref().map(|o| o[s].tanh()),
                }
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
}
