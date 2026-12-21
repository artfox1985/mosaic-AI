"""OFFEN-Zeile einer Prereg (Zeile 2, `<!-- OFFEN: Punkt; Punkt -->`): Lesen und Hygiene-Pruefung.

Gemeinsamer Baustein fuer `tools/generate_dashboard.py` (Anzeige, Kennzeichen "wartet auf Nutzer") und
`tools/check_conventions.py` Regel 9 (Pflege-Waechter im pre-commit-Hook). Anlass (Nutzer 2026-12-21): die
OFFEN-Zeile des g4-Plans war zu einer Chronik aus Entscheiden und Messstaenden angewachsen, und jedes Zitat
"(Nutzer 2026-12-20, ...)" setzte das Kennzeichen "wartet auf Nutzer", obwohl der Entscheid gefallen war.

Was in die Zeile gehoert: NUR offene Restaufgaben und offene Nutzer-Entscheide, je Punkt ein kurzer Satz mit
Absatzverweis. Erledigtes, Entschiedenes und Messstaende stehen im Dateikoerper (CLAUDE.md, "Das Dashboard ist
das Uebergabedokument").

Fehler (blockieren den Commit):
- Kopf ENTSCHIEDEN/UEBERHOLT mit Punkten in der OFFEN-Zeile (ausser "keine").
- mehr als MAX_ITEMS Punkte, ein Punkt laenger als MAX_ITEM_CHARS Zeichen.
- ein Punkt, der nur Erledigtes meldet: Erledigt-Wort (DONE_RE) und kein Offen-Wort (OPEN_RE).
"""
from __future__ import annotations

import re

TODO_RE = re.compile(r"<!--\s*OFFEN:\s*(.*?)\s*-->", re.DOTALL)
MAX_ITEMS = 8
MAX_ITEM_CHARS = 220
NONE_ITEMS = {"keine", "keine.", "-"}

# Ein Punkt wartet auf den Nutzer nur, wenn er es SAGT. "Nutzer" mit Datum ist ein Zitat eines gefallenen
# Entscheids ("(Nutzer 2026-12-20, par.7)"), kein Warten.
USER_WAIT_ITEM_RE = re.compile(
    r"wartet auf (den )?Nutzer|beim Nutzer|Nutzer-?(Entscheid|Freigabe|Rueckfrage|Wort)(?![\s:]*\*?\"?\s*\d{4}-\d{2})"
    r"|Nutzer (entscheidet|gibt frei|fragen)|auf Nutzerwort|Nutzer-Start"
)
DONE_RE = re.compile(
    r"(?<!nicht )(?<!nichts )\b(entschieden|ENTSCHIEDEN|GRUEN|gruen|bitgleich|geschlossen|zurueckgebaut|erledigt|abgehakt|gemessen|"
    r"vorregistriert|registriert|fest|raus|uebernommen|gestrichen)\b"
)
OPEN_RE = re.compile(
    r"\b(offen|OFFEN|wartet|ausstehend|steht aus|fehlt|laeuft|vor dem|vor der|nach dem|nach der|bis|sobald|"
    r"Wiedervorlage|noch|nachziehen|pruefen|fahren|bauen|starten|klaeren|entscheiden)\b|Nutzer-?(Entscheid|Freigabe)"
)


def parse_todo_items(top_lines: str) -> list[str] | None:
    """Punkte der OFFEN-Zeile; None, wenn es keine OFFEN-Zeile gibt."""
    m = TODO_RE.search(top_lines)
    if not m:
        return None
    return [t.strip() for t in m.group(1).split(";") if t.strip()]


def is_none_item(item: str) -> bool:
    """'keine', auch mit Zusatz in Klammern ('keine (geschlossen 2026-12-20)')."""
    return item.lower() in NONE_ITEMS or item.lower().startswith("keine (")


def item_waits_for_user(item: str) -> bool:
    return bool(USER_WAIT_ITEM_RE.search(item))


def lint_todo_items(status: str, items: list[str] | None) -> list[str]:
    """Befunde zur OFFEN-Zeile (leer = sauber)."""
    if not items:
        return []
    real = [t for t in items if not is_none_item(t)]
    problems = []
    if status in ("ENTSCHIEDEN", "UEBERHOLT") and real:
        problems.append(f"Kopf {status}, aber {len(real)} Punkt(e) in der OFFEN-Zeile (Zeile auf 'keine' setzen "
                        "oder Kopf zuruecknehmen)")
    if len(real) > MAX_ITEMS:
        problems.append(f"{len(real)} Punkte (hoechstens {MAX_ITEMS}): Erledigtes in den Dateikoerper verschieben")
    for t in real:
        short = t if len(t) <= 70 else t[:67] + "..."
        if len(t) > MAX_ITEM_CHARS:
            problems.append(f"Punkt mit {len(t)} Zeichen (hoechstens {MAX_ITEM_CHARS}): '{short}'")
        if DONE_RE.search(t) and not OPEN_RE.search(t):
            problems.append(f"Punkt meldet nur Erledigtes (gehoert in den Dateikoerper): '{short}'")
    return problems
