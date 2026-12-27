"""Zeichnet die Blockdiagramme aus diagrams.txt als SVG (nur Standardbibliothek).

Aufbau der Eingabedatei: siehe Kopf von diagrams.txt.

    python docs/render_diagrams.py              # alle Diagramme
    python docs/render_diagrams.py game_flow    # nur dieses
"""
import argparse
import re
from html import escape
from pathlib import Path

COLORS = {"blue": "#cfe2ff", "orange": "#ffe5b4", "green": "#d9f2d9", "violet": "#e2d9f3"}
TITLE_CHAR, LINE_CHAR = 8.4, 6.9  # Breite je Zeichen, grosszuegig geschaetzt
LINE_HEIGHT, PAD, ROW_GAP, BOX_GAP, MARGIN = 18, 14, 38, 24, 28
MIN_WIDTH = 680


def parse_diagrams(text: str) -> dict[str, dict]:
    diagrams: dict[str, dict] = {}
    current = None
    for number, raw in enumerate(text.splitlines(), 1):
        line = raw.strip()
        header = re.fullmatch(r"# ==(.+?)==", line)
        if header:
            current = diagrams.setdefault(header[1], {"title": "", "rows": [], "loops": [], "note": ""})
        elif current is None or not line:
            continue
        elif line.startswith("title:"):
            current["title"] = line[6:].strip()
        elif line.startswith("note:"):
            current["note"] = line[5:].strip()
        elif line == "row":
            current["rows"].append([])
        elif line.startswith("box ") and current["rows"]:
            color, *texts = [part.strip() for part in line[4:].split("|")]
            if color not in COLORS or not texts:
                raise SystemExit(f"Zeile {number}: unbekannte Farbe oder leerer Kasten: {line}")
            current["rows"][-1].append((color, texts))
        elif match := re.fullmatch(r"loop (\d+) -> (\d+) \| (.+)", line):
            current["loops"].append((int(match[1]) - 1, int(match[2]) - 1, match[3]))
        else:
            raise SystemExit(f"Zeile {number}: nicht verstanden: {line}")
    return diagrams


def box_size(texts: list[str]) -> tuple[float, float]:
    width = max([len(texts[0]) * TITLE_CHAR] + [len(t) * LINE_CHAR for t in texts[1:]]) + 2 * PAD
    return max(width, 170), len(texts) * LINE_HEIGHT + 2 * PAD - 4


def wrap(text: str, limit: int) -> list[str]:
    lines = [""]
    for word in text.split():
        if len(lines[-1]) + len(word) + 1 > limit:
            lines.append("")
        lines[-1] = f"{lines[-1]} {word}".strip()
    return lines


def render(diagram: dict) -> str:
    sizes = [[box_size(texts) for _, texts in row] for row in diagram["rows"]]
    row_widths = [sum(w for w, _ in row) + BOX_GAP * (len(row) - 1) for row in sizes]
    loop_space = max([len(line) * LINE_CHAR + 50 for _, _, text in diagram["loops"] for line in wrap(text, 16)], default=0)
    width = max(MIN_WIDTH, max(row_widths) + 2 * MARGIN + 2 * loop_space)
    center = width / 2
    out, boxes, y = [], [], 66.0
    for row, row_sizes, row_width in zip(diagram["rows"], sizes, row_widths):
        height = max(h for _, h in row_sizes)
        x = center - row_width / 2
        placed = []
        for (color, texts), (w, _) in zip(row, row_sizes):
            out.append(f'<rect x="{x:.0f}" y="{y:.0f}" width="{w:.0f}" height="{height:.0f}" rx="8" fill="{COLORS[color]}" stroke="#444"/>')
            text_y = y + (height - len(texts) * LINE_HEIGHT) / 2 + 13
            for i, text in enumerate(texts):
                out.append(f'<text class="{"h" if i == 0 else "n"}" x="{x + w / 2:.0f}" y="{text_y + i * LINE_HEIGHT:.0f}">{escape(text)}</text>')
            placed.append((x, y, w, height))
            x += w + BOX_GAP
        boxes.append(placed)
        y += height + ROW_GAP
    for upper, lower in zip(boxes, boxes[1:]):
        pairs = [(a, b) for a in upper for b in lower]
        for (ax, ay, aw, ah), (bx, by, bw, _) in pairs:
            start = min(max(bx + bw / 2, ax + 20), ax + aw - 20) if len(upper) == 1 else ax + aw / 2
            end = min(max(start, bx + 20), bx + bw - 20)
            out.append(f'<path class="a" d="M{start:.0f},{ay + ah:.0f} L{end:.0f},{by - 2:.0f}"/>')
    for source, target, text in diagram["loops"]:
        last, first = boxes[source][-1], boxes[target][-1]
        side = max(x + w for row in boxes[target:source + 1] for x, _, w, _ in row) + 22
        y1, y2 = last[1] + last[3] / 2, first[1] + first[3] / 2
        out.append(f'<path class="a d" d="M{last[0] + last[2]:.0f},{y1:.0f} H{side:.0f} V{y2:.0f} H{first[0] + first[2] + 2:.0f}"/>')
        for i, line in enumerate(wrap(text, 16)):
            out.append(f'<text class="l" x="{side + 8:.0f}" y="{(y1 + y2) / 2 + i * 16:.0f}">{escape(line)}</text>')
    note_lines = wrap(diagram["note"], int((width - 2 * MARGIN) / 6.2)) if diagram["note"] else []
    for i, line in enumerate(note_lines):
        out.append(f'<text class="f" x="{center:.0f}" y="{y - 8 + i * 16:.0f}">{escape(line)}</text>')
    height = y - 8 + 16 * len(note_lines) if note_lines else y - ROW_GAP + MARGIN
    head = (f'<svg xmlns="http://www.w3.org/2000/svg" width="{width:.0f}" height="{height:.0f}" viewBox="0 0 {width:.0f} {height:.0f}">\n'
            '<!-- Erzeugt von docs/render_diagrams.py aus docs/diagrams.txt, nicht von Hand ändern. -->\n'
            '<defs><marker id="m" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="7" markerHeight="7" orient="auto">'
            '<path d="M0,0 L10,5 L0,10 z" fill="#444"/></marker></defs>\n'
            '<style>text{font-family:Helvetica,Arial,sans-serif;fill:#111;text-anchor:middle}.t{font-size:18px;font-weight:bold}'
            '.h{font-size:14px;font-weight:bold}.n{font-size:13px}.l{font-size:12px;text-anchor:start}.f{font-size:12px;fill:#444}'
            '.a{fill:none;stroke:#444;stroke-width:1.4;marker-end:url(#m)}.d{stroke-dasharray:5 4}</style>\n'
            f'<rect width="{width:.0f}" height="{height:.0f}" fill="white"/>\n'
            f'<text class="t" x="{center:.0f}" y="36">{escape(diagram["title"])}</text>\n')
    return head + "\n".join(out) + "\n</svg>\n"


def main() -> None:
    here = Path(__file__).parent
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("name", nargs="?", help="nur dieses Diagramm (Standard: alle)")
    args = ap.parse_args()
    diagrams = parse_diagrams((here / "diagrams.txt").read_text(encoding="utf-8"))
    if args.name and args.name not in diagrams:
        raise SystemExit(f"'{args.name}' nicht gefunden. Verfügbar: {', '.join(diagrams)}")
    for name in [args.name] if args.name else diagrams:
        path = here / f"{name}.svg"
        path.write_text(render(diagrams[name]), encoding="utf-8", newline="\n")
        print(f"Erzeugt: {path.name}")


if __name__ == "__main__":
    main()
