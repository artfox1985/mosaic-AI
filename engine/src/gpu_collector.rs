//! Netzauswertung auf der Grafikkarte fuer das Self-Play (`PREREG_gpu_selfplay_collector.md` par.4).
//!
//! Viele Partie-Faeden geben ihre Netzzeilen an EINE Schlange je Netz; ein Sammel-Faden rechnet jeweils alles, was
//! gerade wartet, als ein Buendel. Die Suche weiss davon nichts: die Weiche sitzt in `Net::native_rows`, durch die
//! jeder `Net::eval*`-Aufruf eines Entity-Netzes laeuft.
//!
//! Es gibt KEIN Zeitfenster zum Fuellen (ein `recv_timeout` von 200 us bremste den frueheren Sammler unter Windows
//! 19-fach, `PREREG_gpu_inference_path.md` par.21). Waehrend die Karte rechnet, staut sich das naechste Buendel von selbst.
//!
//! Schalter `MOSAIC_GPU_COLLECTOR=1` (Default aus), braucht `MOSAIC_ENTITY_NATIVE=1` (Gegenprobe beim Laden) und einen
//! Bau mit `--features ort_cuda_probe`. Fehlt etwas davon, ist das ein Ladefehler; ein Fehler waehrend des Laufs
//! beendet den Prozess. Nie faellt der Lauf still auf den Prozessor zurueck.
//!
//! Die Ergebnisse haengen in den letzten Stellen von der Buendelgroesse ab, Partien sind also nicht Zug fuer Zug
//! wiederholbar. Fuer Arenen ist der Schalter deshalb nicht gedacht.

use crate::net::{CoreOutputs, ExRow, InputLayout};
use std::collections::VecDeque;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::{mpsc, Arc, Condvar, Mutex};
use std::time::Instant;

/// Hoechste erlaubte Abweichung zum nativen Rechenkern (par.5 Schritt 1), Momente relativ (`max_abs_diff_rows`).
const TOLERANCE: f32 = 1e-3;
/// Groesstes Buendel. Darueber steigt der Durchsatz der Karte kaum noch (par.2).
const MAX_BATCH_ROWS: usize = 512;
/// Feste Buendelgroessen der Sitzungen; kleinere Buendel werden aufgefuellt.
#[cfg(feature = "ort_cuda_probe")]
const BATCH_SIZES: [usize; 7] = [32, 64, 128, 192, 256, 384, MAX_BATCH_ROWS];
/// Abstand der Fortschrittszeilen auf stderr.
const REPORT_EVERY: std::time::Duration = std::time::Duration::from_secs(20);
const EXIT_CODE_GPU_FAILURE: i32 = 86;

fn probe_usize(name: &str, default: usize) -> usize {
    std::env::var(name).ok().and_then(|v| v.trim().parse().ok()).unwrap_or(default)
}

/// Breite der Ausgabespalten einer Zeile, in dieser Reihenfolge: Policy, value (mit value_p, value_m1, value_m2,
/// soweit vorhanden), points, opp_points.
#[derive(Clone, Copy)]
pub(crate) struct RowShape {
    pub(crate) policy: usize,
    pub(crate) value: usize,
    pub(crate) opp_points: bool,
}

impl RowShape {
    fn width(&self) -> usize {
        self.policy + self.value + 1 + self.opp_points as usize
    }

    /// Eine Zeile im Vertrag von `net::native_rows_for`.
    fn split(&self, row: &[f32]) -> ExRow {
        let (policy, rest) = row.split_at(self.policy);
        let (value, rest) = rest.split_at(self.value);
        (policy.to_vec(), value.to_vec(), Vec::new(), vec![rest[0]], rest[1..].to_vec(), Vec::new())
    }
}

/// Rechnet die Anfragen eines Buendels; Ergebnis: alle Zeilen hintereinander, je `RowShape::width` Werte.
pub(crate) type Backend = Box<dyn FnMut(&[Request], usize) -> Result<Vec<f32>, String>>;
/// Baut das Backend IM Sammel-Faden: eine CUDA-Aufzeichnung gehoert dem Faden, der sie macht.
pub(crate) type BackendFactory = Box<dyn FnOnce() -> Result<Backend, String> + Send>;

struct Reply {
    values: Arc<Vec<f32>>,
    first_row: usize,
    /// Eingabepuffer zurueck an die Partie: sie gibt sie frei, nicht der Verteil-Faden.
    _inputs: (Vec<f32>, Vec<f32>),
}

pub(crate) struct Request {
    planes: Vec<f32>,
    flat: Vec<f32>,
    rows: usize,
    reply: mpsc::SyncSender<Reply>,
}

#[derive(Default)]
struct Queue {
    waiting: VecDeque<Request>,
    shutdown: bool,
}

#[derive(Default)]
struct Shared {
    queue: Mutex<Queue>,
    changed: Condvar,
    batches: AtomicU64,
    rows: AtomicU64,
    largest: AtomicU64,
    idle_ns: AtomicU64,
    run_ns: AtomicU64,
    reply_ns: AtomicU64,
    handover_ns: AtomicU64,
    verified_rows: AtomicU64,
    worst_diff_bits: AtomicU64,
}

pub(crate) struct GpuCollector {
    shared: Arc<Shared>,
    worker: Option<std::thread::JoinHandle<()>>,
    layout: InputLayout,
    shape: RowShape,
    verify_rows: u64,
}

impl GpuCollector {
    pub(crate) fn start(factory: BackendFactory, layout: InputLayout, shape: RowShape, verify_rows: u64) -> Result<Self, String> {
        let shared = Arc::new(Shared::default());
        let worker_shared = Arc::clone(&shared);
        let (ready, built) = mpsc::sync_channel(1);
        let worker = std::thread::spawn(move || {
            raise_thread_priority();
            match factory() {
                Ok(backend) => {
                    let _ = ready.send(Ok(()));
                    collect_loop(&worker_shared, backend);
                }
                Err(e) => {
                    let _ = ready.send(Err(e));
                }
            }
        });
        built.recv().map_err(|_| "Sammel-Faden der Grafikkarte ist beim Aufbau abgestuerzt".to_string())??;
        Ok(GpuCollector { shared, worker: Some(worker), layout, shape, verify_rows })
    }

    /// Wertet `feats` aus und wartet auf das Ergebnis. `native` ist der Prozessor-Kern, nur fuer die Gegenprobe der
    /// ersten `verify_rows` Zeilen (`MOSAIC_GPU_COLLECTOR_VERIFY`).
    pub(crate) fn eval(
        &self,
        feats: &[&[f32]],
        native: impl FnOnce() -> Result<Vec<ExRow>, String>,
    ) -> Result<Vec<ExRow>, String> {
        let (planes, flat) = split_inputs(self.layout, feats)?;
        let (reply, answer) = mpsc::sync_channel(1);
        {
            let mut queue = self.shared.queue.lock().unwrap();
            queue.waiting.push_back(Request { planes, flat, rows: feats.len(), reply });
        }
        self.shared.changed.notify_one();
        let got = answer.recv().map_err(|_| "Sammler der Grafikkarte antwortet nicht mehr".to_string())?;
        let rows: Vec<ExRow> =
            got.values.chunks_exact(self.shape.width()).skip(got.first_row).take(feats.len()).map(|r| self.shape.split(r)).collect();
        if self.verify_rows > 0 && self.shared.verified_rows.load(Relaxed) < self.verify_rows {
            let diff = crate::net::max_abs_diff_rows(&native()?, &rows);
            self.shared.verified_rows.fetch_add(rows.len() as u64, Relaxed);
            // Nichtnegative f32 ordnen sich wie ihre Bitmuster.
            self.shared.worst_diff_bits.fetch_max(diff.abs().to_bits() as u64, Relaxed);
            if !(diff <= TOLERANCE) {
                fail(&format!("Abweichung {diff} zum Prozessor-Kern ueber {TOLERANCE}"));
            }
        }
        Ok(rows)
    }

}

impl Shared {
    fn summary(&self) -> String {
        let s = self;
        let batches = s.batches.load(Relaxed).max(1);
        let ms = |v: &AtomicU64| v.load(Relaxed) as f64 / 1e6 / batches as f64;
        format!(
            "[gpu_collector] batches={} rows={} mean={:.1} largest={} | ms je Buendel: idle={:.3} run={:.3} \
             reply={:.3} handover={:.3} | verified_rows={} worst_diff={:.2e}",
            s.batches.load(Relaxed),
            s.rows.load(Relaxed),
            s.rows.load(Relaxed) as f64 / batches as f64,
            s.largest.load(Relaxed),
            ms(&s.idle_ns),
            ms(&s.run_ns),
            ms(&s.reply_ns),
            ms(&s.handover_ns),
            s.verified_rows.load(Relaxed),
            f32::from_bits(s.worst_diff_bits.load(Relaxed) as u32),
        )
    }
}

impl Drop for GpuCollector {
    fn drop(&mut self) {
        // Auch bei vergiftetem Mutex abmelden: eine Panik im Destruktor riesse den Prozess ab.
        self.shared.queue.lock().unwrap_or_else(|e| e.into_inner()).shutdown = true;
        self.shared.changed.notify_all();
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
        eprintln!("{}", self.shared.summary());
    }
}

fn fail(reason: &str) -> ! {
    eprintln!("[gpu_collector] ABBRUCH: {reason}");
    std::process::exit(EXIT_CODE_GPU_FAILURE);
}

/// Der Sammel-Faden kommt vor den Partie-Faeden dran: auf ihn warten alle, und er rechnet selbst kaum.
#[cfg(windows)]
fn raise_thread_priority() {
    #[link(name = "kernel32")]
    extern "system" {
        fn GetCurrentThread() -> isize;
        fn SetThreadPriority(thread: isize, priority: i32) -> i32;
    }
    const THREAD_PRIORITY_HIGHEST: i32 = 2;
    // SAFETY: beide Aufrufe wirken nur auf den eigenen Faden, der Griff ist ein Pseudo-Handle.
    if unsafe { SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_HIGHEST) } == 0 {
        eprintln!("[gpu_collector] Faden-Prioritaet nicht gesetzt, Sammler laeuft mit normaler Prioritaet");
    }
}

#[cfg(not(windows))]
fn raise_thread_priority() {}

/// Alles, was gerade wartet, hoechstens `MAX_BATCH_ROWS`; `None` beim Abmelden.
fn next_batch(shared: &Shared) -> Option<Vec<Request>> {
    let mut queue = shared.queue.lock().unwrap();
    while queue.waiting.is_empty() {
        if queue.shutdown {
            return None;
        }
        queue = shared.changed.wait(queue).unwrap();
    }
    let mut batch = Vec::new();
    let mut rows = 0;
    while let Some(request) = queue.waiting.front() {
        if rows > 0 && rows + request.rows > MAX_BATCH_ROWS {
            break;
        }
        rows += request.rows;
        batch.extend(queue.waiting.pop_front());
    }
    Some(batch)
}

/// Weckt die Partien eines fertigen Buendels. Eigener Faden, damit die Karte waehrenddessen schon weiterrechnet: 128
/// Partien zu wecken dauert rund 1 ms.
fn reply_loop(shared: &Shared, finished: mpsc::Receiver<(Vec<Request>, Arc<Vec<f32>>)>) {
    for (batch, values) in finished {
        let t = Instant::now();
        let mut first_row = 0;
        for request in batch {
            // Fehler = der Partie-Faden ist schon weg (Watchdog); dann wartet niemand mehr.
            let _ = request.reply.send(Reply { values: Arc::clone(&values), first_row, _inputs: (request.planes, request.flat) });
            first_row += request.rows;
        }
        shared.reply_ns.fetch_add(t.elapsed().as_nanos() as u64, Relaxed);
    }
}

/// Endet mit dem Abmelden; der Verteil-Faden endet danach von selbst, weil sein Kanal schliesst.
fn collect_loop(shared: &Arc<Shared>, mut backend: Backend) {
    // Ohne Puffer: haengt das Verteilen nach, wartet die Karte, und das naechste Buendel wird voller. Mit offener Schlange
    // stauten sich fertige Antworten, die Buendel schrumpften, und der Durchsatz brach ein (par.7).
    let (finished, to_reply) = mpsc::sync_channel(0);
    let reply_shared = Arc::clone(shared);
    std::thread::spawn(move || {
        raise_thread_priority();
        reply_loop(&reply_shared, to_reply)
    });
    let (mut reported_at, mut reported_rows) = (Instant::now(), 0);
    let add = |counter: &AtomicU64, since: Instant| counter.fetch_add(since.elapsed().as_nanos() as u64, Relaxed);
    loop {
        let t = Instant::now();
        let Some(batch) = next_batch(shared) else { return };
        add(&shared.idle_ns, t);

        let t = Instant::now();
        let rows: usize = batch.iter().map(|r| r.rows).sum();
        let values = match backend(&batch, rows) {
            Ok(values) => Arc::new(values),
            Err(e) => fail(&e),
        };
        add(&shared.run_ns, t);

        let t = Instant::now();
        if finished.send((batch, values)).is_err() {
            fail("Verteil-Faden ist abgestuerzt");
        }
        add(&shared.handover_ns, t);
        shared.batches.fetch_add(1, Relaxed);
        let total = shared.rows.fetch_add(rows as u64, Relaxed) + rows as u64;
        shared.largest.fetch_max(rows as u64, Relaxed);
        let window = reported_at.elapsed();
        if window >= REPORT_EVERY {
            let per_second = (total - reported_rows) as f64 / window.as_secs_f64();
            eprintln!("{} | {per_second:.0} Zeilen/s", shared.summary());
            (reported_at, reported_rows) = (Instant::now(), total);
        }
    }
}

/// Planes- und Flachteil wie `net::native_outputs_for`: Planes auf Modellbreite, Flach ab der Breite des Bauers.
fn split_inputs(layout: InputLayout, feats: &[&[f32]]) -> Result<(Vec<f32>, Vec<f32>), String> {
    let InputLayout::PlanesPlusFlat { c, h, w, flat } = layout else {
        return Err("Sammler der Grafikkarte: nur Netze mit Planes und Flachteil".into());
    };
    let source = crate::features::NUM_PLANES_VALUES;
    if let Some(short) = feats.iter().find(|f| f.len() < source + flat) {
        return Err(format!("Merkmalspuffer {} Werte, erwartet mindestens {}", short.len(), source + flat));
    }
    Ok(crate::net::split_planes_flat_batch_src(feats, source, c * h * w, flat))
}

/// Baut den Sammler, wenn `MOSAIC_GPU_COLLECTOR=1` gesetzt ist, und prueft die Karte gegen `native`.
pub(crate) fn attach(
    path: &str,
    layout: InputLayout,
    core: CoreOutputs,
    opp_head_index: Option<usize>,
    policy_width: Option<usize>,
    native: Option<&crate::entity_infer::EntityNet>,
) -> Result<Option<GpuCollector>, String> {
    if probe_usize("MOSAIC_GPU_COLLECTOR", 0) == 0 {
        return Ok(None);
    }
    let native = native.ok_or("MOSAIC_GPU_COLLECTOR=1 braucht ein Entity-Netz und MOSAIC_ENTITY_NATIVE=1")?;
    let policy_width = policy_width.ok_or("MOSAIC_GPU_COLLECTOR=1: Policy-Breite im ONNX nicht lesbar")?;
    let InputLayout::PlanesPlusFlat { c, h, w, flat } = layout else {
        return Err("MOSAIC_GPU_COLLECTOR=1: nur Netze mit Planes und Flachteil".into());
    };
    let value = 1 + core.value_p.is_some() as usize + if core.value_moments.is_some() { 2 } else { 0 };
    let shape = RowShape { policy: policy_width, value, opp_points: opp_head_index.is_some() };
    let model_path = path.to_string();
    let factory = Box::new(move || cuda_backend(&model_path, [c, h, w], flat, core, opp_head_index, shape.width()));
    let collector = GpuCollector::start(factory, layout, shape, probe_usize("MOSAIC_GPU_COLLECTOR_VERIFY", 0) as u64)?;
    // Fuenf Zeilen, eine je Runde (Flachwert 0 ist `round_number / 6`).
    let source = crate::features::NUM_PLANES_VALUES;
    let samples: Vec<Vec<f32>> = (1..=5u32)
        .map(|round| {
            let mut s: Vec<f32> =
                (0..source + flat).map(|i| ((i as u32 * 7919 + round * 104_729) % 1009) as f32 / 1009.0).collect();
            s[source] = round as f32 / 6.0;
            s
        })
        .collect();
    let refs: Vec<&[f32]> = samples.iter().map(|s| s.as_slice()).collect();
    let want = crate::net::native_rows_for(native, layout, &refs).map_err(|e| e.to_string())?;
    let got = collector.eval(&refs, || Ok(want.clone()))?;
    let worst = crate::net::max_abs_diff_rows(&want, &got);
    if !(worst <= TOLERANCE) {
        return Err(format!("Grafikkarte weicht um {worst} vom Prozessor-Kern ab (erlaubt {TOLERANCE})"));
    }
    eprintln!("[gpu_collector] Grafikkarte aktiv, Selbstpruefung max. Abweichung {worst:.2e}");
    Ok(Some(collector))
}

#[cfg(not(feature = "ort_cuda_probe"))]
fn cuda_backend(
    _path: &str,
    _planes_shape: [usize; 3],
    _flat: usize,
    _core: CoreOutputs,
    _opp_head_index: Option<usize>,
    _row_width: usize,
) -> Result<Backend, String> {
    Err("MOSAIC_GPU_COLLECTOR=1, aber die Engine ist ohne das Feature ort_cuda_probe gebaut".into())
}

/// Das ONNX mit EINEM Ausgang `packed`, der die gebrauchten Ausgaenge in der Reihenfolge von `RowShape` traegt. So geht
/// je Buendel nur ein Block zurueck, und die Laufzeit wirft die uebrigen Koepfe selbst weg.
#[cfg(feature = "ort_cuda_probe")]
fn packed_model(path: &str, core: CoreOutputs, opp_head_index: Option<usize>, row_width: usize) -> Result<Vec<u8>, String> {
    use prost::Message;
    use tract_onnx::{pb, prelude::Framework};
    let mut model = tract_onnx::onnx().proto_model_for_path(path).map_err(|e| e.to_string())?;
    let graph = model.graph.as_mut().ok_or("ONNX ohne Graph")?;
    let mut indices = vec![core.policy, core.value];
    indices.extend(core.value_p);
    indices.extend(core.value_moments.iter().flat_map(|&(m1, m2)| [m1, m2]));
    indices.push(core.points);
    indices.extend(opp_head_index);
    let input = indices.iter().map(|&i| graph.output[i].name.clone()).collect();
    let axis = pb::AttributeProto {
        name: "axis".into(),
        r#type: pb::attribute_proto::AttributeType::Int as i32,
        i: 1,
        ..Default::default()
    };
    graph.node.push(pb::NodeProto {
        name: "gpu_collector_pack".into(),
        op_type: "Concat".into(),
        input,
        output: vec!["packed".into()],
        attribute: vec![axis],
        ..Default::default()
    });
    let mut packed = graph.output[core.policy].clone();
    packed.name = "packed".into();
    if let Some(pb::type_proto::Value::TensorType(t)) = packed.r#type.as_mut().and_then(|t| t.value.as_mut()) {
        if let Some(width) = t.shape.as_mut().and_then(|s| s.dim.get_mut(1)) {
            width.value = Some(pb::tensor_shape_proto::dimension::Value::DimValue(row_width as i64));
        }
    }
    graph.output = vec![packed];
    Ok(model.encode_to_vec())
}

/// ONNX Runtime mit CUDA. Fehlt CUDA, ist das ein Fehler (`error_on_failure`), kein Ausweichen auf deren CPU-Weg.
///
/// Je Buendelgroesse eine Sitzung mit fester Batch-Achse und CUDA-Aufzeichnung (`with_cuda_graph`): die rund 300 Schritte
/// des Netzes werden einmal aufgezeichnet und dann mit EINEM Aufruf abgespielt. Einzeln angestossen kosten sie rund 3 ms je
/// Buendel, und das Anstossen stockt, sobald die Partien alle Kerne belegen (`PREREG_gpu_selfplay_collector.md` par.7).
#[cfg(feature = "ort_cuda_probe")]
fn cuda_backend(
    path: &str,
    planes_shape: [usize; 3],
    flat: usize,
    core: CoreOutputs,
    opp_head_index: Option<usize>,
    row_width: usize,
) -> Result<Backend, String> {
    let model = packed_model(path, core, opp_head_index, row_width)?;
    let mut sessions =
        BATCH_SIZES.iter().map(|&rows| CudaSession::open(&model, rows, planes_shape, flat, row_width)).collect::<Result<Vec<_>, _>>()?;
    Ok(Box::new(move |batch, rows| {
        sessions
            .iter_mut()
            .find(|s| s.rows >= rows)
            .ok_or_else(|| format!("Buendel mit {rows} Zeilen ist groesser als jede Sitzung"))?
            .run(batch, rows * row_width)
    }))
}

/// Eine Aufzeichnung verlangt feste Adressen: Ein- und Ausgabe liegen dauerhaft auf der Karte und werden je Buendel aus
/// bzw. in festen Hauptspeicher kopiert.
///
/// Die Feldfolge ist die Abbaufolge: Puffer geben sich an ihren Verwalter zurueck, der also nach ihnen und nach `binding`
/// gehen muss, die Sitzung zuletzt. Andernfalls stuerzt der Prozess beim Entladen des Netzes ab.
#[cfg(feature = "ort_cuda_probe")]
struct CudaSession {
    rows: usize,
    host_planes: ort::value::Tensor<f32>,
    host_flat: ort::value::Tensor<f32>,
    host_out: ort::value::Tensor<f32>,
    device_planes: ort::value::Tensor<f32>,
    device_flat: ort::value::Tensor<f32>,
    /// Zweiter Griff auf den Ausgabespeicher, den `binding` besitzt.
    device_out: ort::value::TensorRefMut<'static, f32>,
    binding: ort::session::IoBinding,
    _allocators: [ort::memory::Allocator; 2],
    session: ort::session::Session,
}

#[cfg(feature = "ort_cuda_probe")]
fn ort_error(e: impl std::fmt::Display) -> String {
    format!("ONNX Runtime CUDA: {e}")
}

#[cfg(feature = "ort_cuda_probe")]
impl CudaSession {
    fn open(model: &[u8], rows: usize, [c, h, w]: [usize; 3], flat: usize, row_width: usize) -> Result<Self, String> {
        Self::try_open(model, rows, [c, h, w], flat, row_width).map_err(ort_error)
    }

    fn try_open(model: &[u8], rows: usize, [c, h, w]: [usize; 3], flat: usize, row_width: usize) -> ort::Result<Self> {
        use ort::memory::{AllocationDevice, Allocator, AllocatorType, MemoryInfo, MemoryType};
        use ort::{ep::CUDA, session::Session, value::Tensor, value::TensorRefMut};
        let cuda = CUDA::default().with_device_id(0).with_tf32(false).with_cuda_graph(true).build().error_on_failure();
        // Ein Faden ohne Spinnen: sonst belegt die Laufzeit Kerne, die die Partien brauchen.
        let session = Session::builder()?
            .with_execution_providers([cuda])?
            .with_intra_threads(1)?
            .with_intra_op_spinning(false)?
            .with_dimension_override("batch", rows as i64)?
            .commit_from_memory(model)?;
        let on_card = || MemoryInfo::new(AllocationDevice::CUDA, 0, AllocatorType::Device, MemoryType::Default);
        let pinned = MemoryInfo::new(AllocationDevice::CUDA_PINNED, 0, AllocatorType::Device, MemoryType::CPUOutput)?;
        let device = Allocator::new(&session, on_card()?)?;
        let host = Allocator::new(&session, pinned)?;
        let (planes, state, out) = ([rows, c, h, w], [rows, flat], [rows, row_width]);
        let device_planes = Tensor::<f32>::new(&device, planes)?;
        let device_flat = Tensor::<f32>::new(&device, state)?;
        let mut owned_out = Tensor::<f32>::new(&device, out)?;
        // SAFETY: der Speicher gehoert `owned_out`, das gleich in `binding` wandert und mit ihm in derselben Struktur lebt.
        let device_out = unsafe { TensorRefMut::from_raw(on_card()?, owned_out.data_ptr_mut().cast(), out.into())? };
        let mut binding = session.create_binding()?;
        binding.bind_input("planes", &device_planes)?;
        binding.bind_input("state", &device_flat)?;
        binding.bind_output("packed", owned_out)?;
        let mut opened = CudaSession {
            rows,
            host_planes: Tensor::new(&host, planes)?,
            host_flat: Tensor::new(&host, state)?,
            host_out: Tensor::new(&host, out)?,
            device_planes,
            device_flat,
            device_out,
            binding,
            _allocators: [device, host],
            session,
        };
        // Aufzeichnen, bevor die erste Partie wartet. Nullen, damit auch nie beschriebene Auffuellzeilen endlich sind.
        opened.host_planes.extract_tensor_mut().1.fill(0.0);
        opened.host_flat.extract_tensor_mut().1.fill(0.0);
        for _ in 0..3 {
            opened.compute()?;
        }
        Ok(opened)
    }

    fn compute(&mut self) -> ort::Result<()> {
        self.host_planes.copy_into(&mut self.device_planes)?;
        self.host_flat.copy_into(&mut self.device_flat)?;
        self.session.run_binding(&self.binding)?;
        self.device_out.copy_into(&mut self.host_out)
    }

    /// Kopiert die Anfragen an den Anfang der festen Puffer; dahinter bleiben Reste frueherer Buendel stehen (Auffuellung).
    fn run(&mut self, batch: &[Request], values: usize) -> Result<Vec<f32>, String> {
        let (planes, flat) = (self.host_planes.extract_tensor_mut().1, self.host_flat.extract_tensor_mut().1);
        let (mut p, mut f) = (0, 0);
        for request in batch {
            planes[p..p + request.planes.len()].copy_from_slice(&request.planes);
            flat[f..f + request.flat.len()].copy_from_slice(&request.flat);
            p += request.planes.len();
            f += request.flat.len();
        }
        self.compute().map_err(ort_error)?;
        Ok(self.host_out.extract_tensor().1[..values].to_vec())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LAYOUT: InputLayout = InputLayout::PlanesPlusFlat { c: 1, h: 6, w: 6, flat: 2 };

    const SHAPE: RowShape = RowShape { policy: 2, value: 2, opp_points: false };

    /// Rechenersatz: jede Ausgabe ist aus dem ersten Flachwert der Zeile ableitbar.
    fn echo_backend() -> BackendFactory {
        Box::new(|| {
            Ok(Box::new(|batch: &[Request], _rows| {
                std::thread::sleep(std::time::Duration::from_millis(1));
                let ids = batch.iter().flat_map(|r| r.flat.chunks_exact(2).map(|f| f[0]));
                Ok(ids.flat_map(|v| [v, -v, v, v + 0.5, v]).collect())
            }) as Backend)
        })
    }

    fn sample(id: f32) -> Vec<f32> {
        let mut s = vec![0.0; crate::features::NUM_PLANES_VALUES + 2];
        s[crate::features::NUM_PLANES_VALUES] = id;
        s
    }

    /// Jeder Faden bekommt genau seine Zeilen zurueck, und es wird gebuendelt.
    #[test]
    fn every_caller_gets_its_own_rows_back() {
        let collector = GpuCollector::start(echo_backend(), LAYOUT, SHAPE, 0).unwrap();
        std::thread::scope(|scope| {
            for thread in 0..32 {
                let collector = &collector;
                scope.spawn(move || {
                    for call in 0..20 {
                        let ids: Vec<f32> = (0..1 + call % 3).map(|k| (thread * 1000 + call * 10 + k) as f32).collect();
                        let samples: Vec<Vec<f32>> = ids.iter().map(|&id| sample(id)).collect();
                        let refs: Vec<&[f32]> = samples.iter().map(|s| s.as_slice()).collect();
                        let rows = collector.eval(&refs, || unreachable!("keine Gegenprobe verlangt")).unwrap();
                        assert_eq!(rows.len(), ids.len());
                        for (row, id) in rows.iter().zip(&ids) {
                            assert_eq!(row.0, vec![*id, -*id]);
                            assert_eq!(row.1, vec![*id, *id + 0.5]);
                            assert_eq!(row.3, vec![*id]);
                            assert!(row.2.is_empty() && row.4.is_empty() && row.5.is_empty());
                        }
                    }
                });
            }
        });
        let (batches, rows) = (collector.shared.batches.load(Relaxed), collector.shared.rows.load(Relaxed));
        assert!(rows > 2 * batches, "nicht gebuendelt: {rows} Zeilen in {batches} Buendeln");
    }
}
