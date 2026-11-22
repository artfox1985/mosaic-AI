//! Kopie von `engine/examples/entity_tract_smoke.rs` fuer einen Versionsvergleich von tract
//! (eigener Crate, Version in `Cargo.toml`). Aufruf wie dort, aus `tools/tract_version_probe/`:
//!   cargo run --release -- <modell.onnx> entity <ref.json>
//!
//! Lade-Test fuer die Entity-Architektur (PREREG_entity_attention_architecture.md par.5
//! Stufe 0, par.8 Frage 1): laedt ONNX-Netze mit tract genau wie `net.rs` (konkrete
//! Batch-Groesse per `with_input_fact`, dann `into_optimized().into_runnable()`), prueft
//! die Ausgaben gegen PyTorch und misst die Zeit je Aufruf.
//!
//! Aufruf (aus `engine/`):
//!   cargo run --release --example entity_tract_smoke -- <modell.onnx> entity <ref.json>
//!   cargo run --release --example entity_tract_smoke -- <modell.onnx> planes
//!
//! `entity`: Eingaenge `tokens [n, T, 32]` und `state [n, 888]`, T aus der Referenz-JSON
//! (`tools/probes/entity_tract_smoke_export.py`). `planes`: Tessas 2D-Netz, Eingaenge
//! `planes [n, 79, 6, 6]` und `state [n, 888]`.
//! Ausgabe: eine JSON-Zeile je Modell auf stdout.

use std::time::Instant;
use tract_onnx::prelude::*;

fn shapes(kind: &str, t: usize, n: usize) -> Vec<Vec<usize>> {
    match kind {
        "entity" => vec![vec![n, t, 32], vec![n, 888]],
        "planes" => vec![vec![n, 79, 6, 6], vec![n, 888]],
        _ => panic!("unbekannter Typ {kind}"),
    }
}



fn build(path: &str, kind: &str, t: usize, n: usize) -> TractResult<std::sync::Arc<TypedRunnableModel>> {
    let mut m = tract_onnx::onnx().model_for_path(path)?;
    for (i, s) in shapes(kind, t, n).iter().enumerate() {
        m = m.with_input_fact(i, f32::fact(s.as_slice()).into())?;
    }
    Ok(m.into_optimized()?.into_runnable()?.into())
}

fn inputs(kind: &str, t: usize, n: usize, seed: u64) -> TVec<TValue> {
    let mut x = seed;
    shapes(kind, t, n)
        .into_iter()
        .map(|s| {
            let len: usize = s.iter().product();
            let data: Vec<f32> = (0..len)
                .map(|_| {
                    x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                    ((x >> 33) as f32 / (1u64 << 31) as f32) - 0.5
                })
                .collect();
            Tensor::from_shape(&s, &data).unwrap().into()
        })
        .collect()
}

fn main() -> TractResult<()> {
    let args: Vec<String> = std::env::args().collect();
    let path = args.get(1).expect("Pfad zum Modell");
    let kind = args.get(2).map(String::as_str).unwrap_or("entity");
    let ref_json: Option<serde_json::Value> = args
        .get(3)
        .filter(|p| p.as_str() != "-")
        .map(|p| serde_json::from_str(&std::fs::read_to_string(p).expect("Referenz lesbar")).expect("JSON"));
    let t = ref_json
        .as_ref()
        .map(|r| r["tokens_shape"][1].as_u64().unwrap() as usize)
        .unwrap_or(0);

    // Paritaet gegen PyTorch (Batch 2, fester Eingang aus der Referenz).
    let mut parity = serde_json::Value::Null;
    if let Some(r) = &ref_json {
        let plan = build(path, kind, t, 2)?;
        let vec_of = |k: &str| -> Vec<f32> {
            r[k].as_array().unwrap().iter().map(|v| v.as_f64().unwrap() as f32).collect()
        };
        let ins: TVec<TValue> = tvec![
            Tensor::from_shape(&[2, t, 32], &vec_of("tokens"))?.into(),
            Tensor::from_shape(&[2, 888], &vec_of("state"))?.into(),
        ];
        let out = plan.run(ins)?;
        let mut diffs = serde_json::Map::new();
        for (i, name) in ["policy", "value", "points"].iter().enumerate() {
            let tt = out[i].clone().into_tensor();
            let view = tt.to_plain_array_view::<f32>()?;
            let got: Vec<f32> = view.iter().copied().collect();
            let want = vec_of(name);
            let max = got.iter().zip(want.iter()).map(|(a, b)| (a - b).abs()).fold(0f32, f32::max);
            diffs.insert(name.to_string(), serde_json::json!(max));
        }
        parity = serde_json::Value::Object(diffs);
    }

    // Modus `dump`: Ausgaben fuer einen festen Eingang (Batch 2) als JSON, fuer den
    // bitgenauen Vergleich zweier tract-Versionen auf demselben Modell.
    if args.get(4).map(String::as_str) == Some("dump") {
        let plan = build(path, kind, t, 2)?;
        let out = plan.run(inputs(kind, t, 2, 99))?;
        let mut all = Vec::new();
        for i in 0..out.len() {
            let v: Vec<f32> = { let tt = out[i].clone().into_tensor(); let v = tt.to_plain_array_view::<f32>()?; v.iter().copied().collect::<Vec<f32>>() };
            all.push(v);
        }
        println!("{}", serde_json::json!({"modell": path, "ausgaben": all}));
        return Ok(());
    }

    // Lade- und Optimierungszeit je Plan sowie Zeit je Aufruf, Batch 1/2/8/32.
    let mut rows = Vec::new();
    for &n in &[1usize, 2, 8, 32] {
        let t0 = Instant::now();
        let plan = build(path, kind, t, n)?;
        let build_ms = t0.elapsed().as_secs_f64() * 1000.0;
        let ins = inputs(kind, t, n, 7 + n as u64);
        for _ in 0..20 {
            plan.run(ins.clone())?;
        }
        let mut reps = 0u32;
        let t1 = Instant::now();
        while t1.elapsed().as_secs_f64() < 2.0 {
            plan.run(ins.clone())?;
            reps += 1;
        }
        let ms = t1.elapsed().as_secs_f64() * 1000.0 / reps as f64;
        rows.push(serde_json::json!({
            "batch": n, "plan_bau_ms": build_ms, "ms_je_aufruf": ms,
            "ms_je_zustand": ms / n as f64, "wiederholungen": reps
        }));
    }
    println!(
        "{}",
        serde_json::json!({
            "modell": path, "typ": kind, "tokens": t, "paritaet_max_abs": parity,
            "messung": rows, "threads": 1,
            "hinweis": "tract laeuft einthreadig; Wanduhr je Aufruf nach 20 Aufwaermlaeufen, je 2 s"
        })
    );
    Ok(())
}
