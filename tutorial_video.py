"""Erklaervideo der Oberflaeche: eine Datei, ein Weg (`/tutorial.mp4`).

Das Video ist zu gross fuer git und liegt im Projekt unter `dist/`, im Release-Bundle
neben den Programmdaten (`dist/mosaic_release.spec`). Fehlt es, antwortet der Weg mit 404
und `static/js/tutorial.js` blendet den Knopf aus.
"""
from pathlib import Path

from flask import abort, send_file

VIDEO_NAME = "mosaic_ai_tutorial_theresa.mp4"


def video_path(app_dir):
    for candidate in (Path(app_dir) / "video" / VIDEO_NAME, Path(app_dir) / "dist" / VIDEO_NAME):
        if candidate.is_file():
            return candidate
    return None


def register(app, app_dir):
    @app.route("/tutorial.mp4")
    def tutorial_video():
        path = video_path(app_dir)
        if path is None:
            abort(404)
        # conditional: Teilabrufe (Range), sonst laesst sich im Video nicht springen.
        return send_file(path, mimetype="video/mp4", conditional=True)
