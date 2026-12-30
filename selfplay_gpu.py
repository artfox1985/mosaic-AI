"""Self-Play mit Netzauswertung auf der Grafikkarte (`self_play.py --gpu`, evaluations/PREREG_gpu_selfplay_collector.md).

Die Kartenfassung der Engine liegt als eigener Bau in `engine/gpu_engine/` (`tools/build_gpu_engine.py`); das
installierte Wheel bleibt unberuehrt. Umgeschaltet wird im Elternprozess, die Chunk-Prozesse erben Suchpfad und
Umgebung und laden damit die Kartenfassung.
"""
import hashlib
import importlib.util
import json
import os
import sys
from pathlib import Path

GPU_ENGINE_DIR = Path(__file__).resolve().parent / "engine" / "gpu_engine"
BUILD_INFO = "build_info.json"
# So viele Zeilen je Chunk rechnet auch der Prozessor; eine Abweichung ueber 0,001 beendet den Chunk.
VERIFY_ROWS = 600


def engine_file(package_dir: Path) -> Path | None:
    """Die Engine-Bibliothek in einem `mosaic_rust`-Paketordner."""
    return next(iter(sorted(package_dir.glob("mosaic_rust*.pyd"))), None)


def file_sha256(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def installed_engine_sha256() -> str | None:
    """SHA-256 der installierten Engine, ohne sie zu laden."""
    spec = importlib.util.find_spec("mosaic_rust")
    library = engine_file(Path(spec.origin).parent) if spec and spec.origin else None
    return file_sha256(library) if library else None


def gpu_config_error(mode: str, chunk: int, threads: int, engine_dir: Path = GPU_ENGINE_DIR) -> str | None:
    """Vorab-Pruefung; None = in Ordnung. Verlangt eine Kartenfassung, die nachweislich dieselben Partien spielt wie das
    installierte Wheel (Nachweis in `build_info.json`, geschrieben von `tools/build_gpu_engine.py`)."""
    if mode != "network":
        return "--gpu gilt nur fuer --mode network"
    if threads < 1 or chunk < threads:
        return f"--gpu: --threads >= 1 und --chunk >= --threads noetig (threads {threads}, chunk {chunk})"
    rebuild = "bitte python tools/build_gpu_engine.py"
    info_path = engine_dir / BUILD_INFO
    library = engine_file(engine_dir / "mosaic_rust")
    if library is None or not info_path.exists():
        return f"--gpu: keine Kartenfassung der Engine gefunden, {rebuild}"
    info = json.loads(info_path.read_text(encoding="utf-8"))
    if info.get("engine_sha256") != file_sha256(library):
        return f"--gpu: Kartenfassung passt nicht zu ihrem Bauprotokoll, {rebuild}"
    if info.get("same_games_as_sha256") != installed_engine_sha256():
        return f"--gpu: Kartenfassung ist nicht gegen das installierte Wheel geprueft, {rebuild}"
    return None


def activate_gpu_engine(engine_dir: Path = GPU_ENGINE_DIR) -> dict:
    """Laesst alle danach gestarteten Prozesse die Kartenfassung laden; gibt ihr Bauprotokoll fuers Manifest zurueck."""
    sys.path.insert(0, str(engine_dir))
    os.environ["MOSAIC_GPU_COLLECTOR"] = "1"
    os.environ.setdefault("MOSAIC_GPU_COLLECTOR_VERIFY", str(VERIFY_ROWS))
    return json.loads((engine_dir / BUILD_INFO).read_text(encoding="utf-8"))
