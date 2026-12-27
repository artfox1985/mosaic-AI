=========================================================
  Mosaic-AI — How to Run the Game
=========================================================

Note: the game interface itself is in German for now. This file, and the
rules manual next to it, are in English.

STARTING
--------
1. Unpack this folder anywhere you like (if you haven't already).
2. Double-click "Mosaic-AI.exe".
3. A console window opens briefly and shows the address the game is running
   on (normally http://127.0.0.1:5000). Your default browser then opens
   with the game automatically.
4. If no browser opens: type the address shown in the console window into a
   browser by hand (Chrome, Edge, Firefox, ...).

QUITTING
--------
Just close the console window, or press Ctrl+C inside it.

WINDOWS SMARTSCREEN
-------------------
Windows does not know this program and may show a blue warning on first
start ("Windows protected your PC" / SmartScreen). That is normal for small
programs without a commercial code-signing certificate. Click "More info",
then "Run anyway".

SHARING A GAME LOG
------------------
Every game automatically writes a log file to the folder
"_internal\static\log" (next to the EXE). You can also download it straight
from the game via the "📄 Log" button in the top bar. If you would like to
send a game back for analysis: attach the file
game_<date>_<time>_seed<...>.log from that folder (or the one downloaded via
the Log button) — it can be evaluated directly with tools/analyze_game_log.py
in the project.

RULES
-----
The full rules are in "engine_manual.md" in this folder (open it with a text
editor or any Markdown viewer). It is written for players and describes every
rule; if you hit a technical passage, you can safely skip it.

TUTORIAL GAME
-------------
New to the game? Choose "🎓 Tutorial-Spiel starten" on the first start or at
the top of the new game dialog. You play a real game against the easiest
level: rounds 1 and 2 guide you click by click, rounds 3 and 4 suggest the
three best moves, round 5 is yours. You can switch the guidance off and on at
any time. The tutorial game is never rated.

TUTORIAL VIDEO
--------------
On the first start the game also offers the tutorial video
(in German; it covers the interface and the rules). You can open it at any
time with the "🎬 Erklärvideo" button in the top bar.

AI STRENGTH
-----------
Switch on "Gegen den Computer spielen" (play against the computer) in the new
game dialog and pick one of six levels with the slider:

  1  Einsteiger   simple rules, only a short look ahead
  2  Leicht       Tessa (an older network), plays on instinct
  3  Mittel       Sumsi (the current champion), plays on instinct
  4  Schwer       Tessa, thinking ahead
  5  Experte      Sumsi, thinking ahead a little
  6  Meister      Sumsi, thinking ahead at full strength

The bars show the playing strength (Elo) of each level. The ten dots show how
many out of ten games a level is expected to win against the one below it.

TEACHER MODE
------------
When you start a game in "Gegen den Computer spielen" (play against the computer) mode, you
can additionally pick help under "Hilfe beim Spielen" (help while playing):
- "Keine Hilfe" (no help): the default.
- "Gute Züge zeigen" (show good moves): a "💡 Tipp" button in the top bar
  highlights the best moves on the board on request, without numbers.
- "Gute Züge mit Gewinnchance zeigen": the same highlighting, plus an
  estimated win probability per move.
- "Tipps und Rückmeldung nach jedem Zug": additionally, a short note after each
  of your moves shows how it compared to the best move; at the end of the game
  you get a summary (average deviation, hit rate, biggest misses).
The teacher is always "Meister", the strongest player, and thinks twice as long
as it does in a game, no matter which level you play against. A hint or a piece
of feedback therefore takes a moment (typically 1-3 seconds).

Note: using AI hints marks the game as unrated (it no longer counts toward
your Elo rating).

KNOWN LIMITATIONS
-----------------
- Port 5000 is preferred; if it is taken, the program automatically looks for
  a free port and shows it in the console window.
- This is a local development server (Flask) for home use — it is not meant
  to be exposed to the internet.
