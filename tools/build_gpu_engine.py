"""Baut die Engine fuer das Self-Play auf der Grafikkarte nach `engine/gpu_engine/` (nur Windows, NVIDIA).

    python -u tools/build_gpu_engine.py [--model models/<netz>.onnx] [--spec models/<netz>.spec.json]

1. `cargo build --release --features gpu_collector` in einem eigenen Zielordner; das installierte Wheel bleibt, wie es ist.
2. Paketordner mit Engine und Bibliotheken der ONNX-Laufzeit. Die CUDA-Bibliotheken kommen aus der torch-Installation.
3. Nachweis: beide Engines spielen dieselben Partien auf dem Prozessor, Zeichen fuer Zeichen. Nur dann entsteht
   `build_info.json`, ohne das `self_play.py --gpu` nicht startet.

Nach jedem Wechsel des installierten Wheels neu bauen (evaluations/PREREG_gpu_selfplay_collector.md).
"""
import argparse
import hashlib
import json
import os
import shutil
import subprocess
import sys
import sysconfig
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT))
from selfplay_gpu import BUILD_INFO, GPU_ENGINE_DIR, file_sha256, installed_engine_sha256  # noqa: E402

RUNTIME_LIBRARIES = ("DirectML.dll", "onnxruntime_providers_cuda.dll", "onnxruntime_providers_shared.dll")
PACKAGE_INIT = '''"""Kartenfassung der Engine, erzeugt von tools/build_gpu_engine.py."""
import importlib.util as _util
import os as _os
from pathlib import Path as _Path

# Die ONNX-Laufzeit laedt CUDA erst beim Oeffnen der Sitzung und sucht dann ueber PATH.
_cuda = _Path(_util.find_spec("torch").origin).parent / "lib"
_os.environ["PATH"] = str(_cuda) + _os.pathsep + _os.environ["PATH"]
_os.add_dll_directory(str(_cuda))
from .mosaic_rust import *  # noqa: E402,F401,F403
'''
SAME_GAMES = '''
import hashlib, json, sys
import mosaic_rust as mr
model, spec = sys.argv[1:3]
raw = mr.net_self_play_games(model_path=model, n_games=6, base_sims=100, c_puct=1.5, seed=77, num_threads=6,
                             prefix="same", add_root_noise=True, deterministic=False, record_rtv=False,
                             spec=spec or None)
print("RESULT", len(json.loads(raw)), hashlib.sha256(raw.encode()).hexdigest(), mr.__file__)
'''


def build(target_dir: Path) -> Path:
    subprocess.run(["cargo", "build", "--release", "--lib", "--features", "gpu_collector", "--target-dir", str(target_dir)],
                   cwd=ROOT / "engine", check=True)
    return target_dir / "release"


def assemble(release: Path, engine_dir: Path) -> Path:
    package = engine_dir / "mosaic_rust"
    package.mkdir(parents=True, exist_ok=True)
    (engine_dir / BUILD_INFO).unlink(missing_ok=True)
    library = package / f"mosaic_rust{sysconfig.get_config_var('EXT_SUFFIX')}"
    shutil.copy2(release / "mosaic_rust.dll", library)
    for name in RUNTIME_LIBRARIES:
        shutil.copy2(release / name, package / name)
    (package / "__init__.py").write_text(PACKAGE_INIT, encoding="utf-8")
    return library


def play(model: str, spec: str, engine_dir: Path | None) -> tuple[str, str, str]:
    """(Zahl der Records, SHA-256 der Records, Pfad der Engine), auf dem Prozessor gespielt."""
    env = {k: v for k, v in os.environ.items() if not k.startswith("MOSAIC_") and k != "PYTHONPATH"}
    env["MOSAIC_ENTITY_NATIVE"] = "1"
    if engine_dir:
        env["PYTHONPATH"] = str(engine_dir)
    # -P: das aktuelle Verzeichnis kommt nicht in den Suchpfad.
    out = subprocess.run([sys.executable, "-P", "-X", "utf8", "-c", SAME_GAMES, model, spec], cwd=ROOT, env=env, check=True,
                         stdout=subprocess.PIPE, text=True, encoding="utf-8").stdout
    records, digest, path = next(line for line in out.splitlines() if line.startswith("RESULT ")).split(" ", 3)[1:]
    return records, digest, path


def git(*args: str) -> str:
    return subprocess.run(["git", *args], cwd=ROOT, check=True, stdout=subprocess.PIPE, text=True).stdout.strip()


def source_sha256() -> str:
    """Kennung des gebauten Quellstands, unabhaengig von Commits und Zeilenenden."""
    digest = hashlib.sha256()
    engine = ROOT / "engine"
    for path in [engine / "Cargo.toml", engine / "Cargo.lock", *sorted((engine / "src").rglob("*.rs"))]:
        digest.update(path.relative_to(engine).as_posix().encode() + b"\0" + path.read_bytes().replace(b"\r\n", b"\n"))
    return digest.hexdigest()


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--model", default="models/alphazero_g4-b20s1_moments_leafeu.onnx", help="Netz fuer den Nachweis")
    parser.add_argument("--spec", default="models/g5_generation.spec.json", help="Suchform fuer den Nachweis")
    args = parser.parse_args()
    if os.name != "nt":
        raise SystemExit("Nur Windows: die Kartenfassung nutzt Windows-Speicherbereiche.")
    start = time.time()
    source = source_sha256()
    library = assemble(build(ROOT / "engine" / "target" / "gpu"), GPU_ENGINE_DIR)
    installed = installed_engine_sha256()
    print("Nachweis: sechs Partien je Engine auf dem Prozessor", flush=True)
    (count, want, wheel_path), (_, got, gpu_path) = play(args.model, args.spec, None), play(args.model, args.spec, GPU_ENGINE_DIR)
    if Path(gpu_path).resolve().parent != library.parent.resolve() or Path(wheel_path).resolve().parent == library.parent.resolve():
        raise SystemExit(f"Nachweis hat die falsche Engine geladen: {wheel_path} / {gpu_path}")
    if want != got:
        raise SystemExit("Kartenfassung und installiertes Wheel spielen VERSCHIEDENE Partien: der Quellstand ist nicht der des "
                         "Wheels. Erst das Wheel aus demselben Stand installieren, dann neu bauen.")
    info = {"engine_sha256": file_sha256(library), "same_games_as_sha256": installed, "same_games_records": int(count),
            "source_sha256": source, "git_commit": git("rev-parse", "HEAD"), "git_dirty": bool(git("status", "--porcelain", "engine/src")),
            "built": time.strftime("%Y-%m-%dT%H:%M:%S"), "build_seconds": round(time.time() - start, 1)}
    (GPU_ENGINE_DIR / BUILD_INFO).write_text(json.dumps(info, indent=1), encoding="utf-8")
    print(f"Kartenfassung fertig und geprueft ({count} Records gleich), {info['build_seconds']} s: {GPU_ENGINE_DIR}")


if __name__ == "__main__":
    main()
