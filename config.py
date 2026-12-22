import os
import sys
from pathlib import Path

# Der absolute Pfad zu deinem Hauptordner (mosaic-AI).
# Im PyInstaller-Bundle (Task #96, onedir) existiert __file__ nicht als reale
# Datei auf der Platte -- dort liegen die mitgelieferten Daten (models/, static/)
# neben der EXE (sys._MEIPASS bei onedir: der "_internal"-Ordner daneben).
if getattr(sys, "frozen", False):
    BASE_DIR = Path(getattr(sys, "_MEIPASS", os.path.dirname(sys.executable)))
else:
    BASE_DIR = Path(__file__).resolve().parent

# --- DYNAMISCHE PFADE ---
# MOSAIC_DATA_DIR (additiv, 2026-08-01, Korpus-Dosis-Wirkungs-Vorstudie,
# evaluations/PREREG_corpus_dose.md): optionaler Override des Korpus-Ordners
# fuer train.py/self_play.py/server.py. Default (Env-Var NICHT gesetzt) ist
# byte-identisch zum bisherigen Verhalten -- BASE_DIR/"data". Grund: train.py
# hat keine Datei-Listen-/Teilmengen-Option, die eine STRATIFIZIERTE Ziehung
# (Zusammensetzungsverhaeltnis je Versions-Praefix erhalten) unterstuetzt
# (nur `--train-file-limit`, ein reines Zaehler-Sample mit fest verdrahtetem
# Seed). Statt train.py/neural_net.py anzufassen (siehe Auftragssperre),
# zeigt dieser Override testweise auf einen SEPARATEN Ordner mit HARDLINKS
# auf eine Teilmenge der echten Dateien (`tools/train_corpus_dose.py`) --
# data/ selbst wird dabei nie verschoben/umbenannt/geloescht (Memory
# `project_onedrive_file_disappearance`: data/ liegt unter OneDrive-Sync,
# Massenoperationen auf dem echten Ordner sind bewusst vermieden).
DATA_DIR = Path(os.environ.get("MOSAIC_DATA_DIR", str(BASE_DIR / "data")))
MODELS_DIR = BASE_DIR / "models"

# --- ORDNER AUTOMATISCH ERSTELLEN ---
# Verhindert "File Not Found"-Fehler, wenn jemand das Repo frisch klont oder
# die Ordner durch die .gitignore-Datei noch nicht existieren.
DATA_DIR.mkdir(parents=True, exist_ok=True)
MODELS_DIR.mkdir(parents=True, exist_ok=True)

# --- NETZWERK PARAMETER ---
# ACHTUNG, SCHARFSCHALTUNG STEHT AUS (2026-09-13): Abschnitt 16 (Sicht-Anbau,
# v29-b03) ist in `engine/src/features.rs` und `engine/py/neural_net.py`
# vollstaendig GEBAUT und deklariert 794. Hier steht bewusst noch 755, weil
# das INSTALLIERTE Wheel 755 liefert und `file_cache_key.py` diesen Wert zur
# LAUFZEIT liest: eine 794 hier wuerde die wartende v29-Kette 755er-Bloecke
# unter dem 794er-Schluessel ablegen -- genau der Unfall vom 2026-09-11
# (24 Bloecke 755 unter 744-Schluessel).
#
# PFLICHTSCHRITT beim Wheel-Bau von Abschnitt 16 (PREREG_stack_top_feature.md
# par.17): diese Zeile im SELBEN Zug auf 794 setzen, in dem das neue Wheel
# installiert wird -- vorher nicht, nachher nicht.
#
# E4-Arm (Angebots-Bedarfs-Block, PREREG_v34_window.md par.3, Bau 2026-10-01): mit
# MOSAIC_SUPPLY_DEMAND_FEATURES=1 haengt der Python-Encoder 48 Werte hinter den
# 888er-Basisvektor (engine/src/supply_demand.rs, engine/py/supply_demand_features.py).
# Der Basisvertrag (features.rs::INPUT_SIZE, Vertragshash 6ef829e564c58bd5) bleibt 888;
# die Engine erkennt ein E4-Modell an seiner Flach-Breite (936), nicht an diesem Knopf.
# Ohne Knopf steht hier wie bisher 888. Dieselbe Semantik wie
# supply_demand_features.supply_demand_features_active (exakt "1"); die Gleichlauf-
# Pruefung supply_demand_features.supply_demand_key bricht ab, wenn beide auseinanderlaufen.
# Der Knopf muss VOR dem Prozessstart gesetzt sein: die Breite wird HIER beim Import gebunden.
_SUPPLY_DEMAND_EXTRA = 48 if os.environ.get("MOSAIC_SUPPLY_DEMAND_FEATURES") == "1" else 0
# Ast C (Chip-Gedaechtnis, PREREG_entity_search_generations.md par.4m, Bau 2026-12-02): mit
# MOSAIC_CHIP_MEMORY_FEATURES=1 haengt der Python-Encoder 30 Werte GANZ HINTEN an, hinter
# Basis und (falls an) E4 (engine/src/chip_memory.rs, engine/py/chip_memory_features.py).
# Breiten: 888 + 30 = 918, mit E4 936 + 30 = 966. Der Basisvertrag bleibt 888; die Engine
# erkennt ein Chip-Modell an seiner Flach-Breite (chip_memory.rs::chip_memory_wanted), nicht
# an diesem Knopf. Dieselbe Semantik wie chip_memory_features.chip_memory_features_active
# (exakt "1"); die Gleichlauf-Pruefung chip_memory_features.chip_memory_key bricht ab, wenn
# Knopf und Breite auseinanderlaufen. Auch dieser Knopf muss VOR dem Prozessstart stehen.
_CHIP_MEMORY_EXTRA = 30 if os.environ.get("MOSAIC_CHIP_MEMORY_FEATURES") == "1" else 0
# Offene Rundenabrechnung (PREREG_entity_search_generations.md par.6c, Bau 2026-12-02): mit
# MOSAIC_MARGIN_NOW_BOOKED=1 haengt der Python-Encoder 2 Werte GANZ HINTEN an, hinter Basis,
# E4 und Chip-Gedaechtnis (engine/src/margin_booked.rs, engine/py/margin_booked_features.py).
# Breiten: 890, 938, 920, 968. Die Engine erkennt das Modell an der Flach-Breite
# (margin_booked.rs::margin_booked_wanted). Dieselbe Semantik wie
# margin_booked_features.margin_booked_active (exakt "1"); Gleichlauf-Pruefung
# margin_booked_features.margin_booked_key. Auch dieser Knopf muss VOR dem Prozessstart stehen.
_MARGIN_BOOKED_EXTRA = 2 if os.environ.get("MOSAIC_MARGIN_NOW_BOOKED") == "1" else 0
# g4, Zwischenstufen-Block "pending stage" (PREREG_entity_input_sight_gaps.md par.7a, engine/src/pending_stage.rs,
# engine/py/pending_stage_features.py): mit MOSAIC_PENDING_STAGE_FEATURES=1 haengt der Python-Encoder 299 Werte
# hinter Basis und (falls an) E4 an, VOR Chip-Gedaechtnis und Buchung (Reihenfolge wie pending_stage::flat_blocks).
# Breiten: 888 + 299 = 1187, mit E4 1235, mit Chip-Gedaechtnis 1217 / 1265, je mit Buchung +2 (1189, 1237, 1219, 1267).
# Die Engine erkennt den Block an der Flach-Breite (pending_stage::pending_stage_wanted), nicht an diesem Knopf.
# Kombinierbar mit MOSAIC_NO_SOLVER_INPUTS (dann je 92 weniger: 1095, 1143, 1125, 1173, 1097, 1145, 1127, 1175);
# nicht kombinierbar mit MOSAIC_CHIP_STAGE_FEATURES
# (pending_stage_features.pending_stage_config_error). Gleichlauf-Pruefung pending_stage_features.pending_stage_key.
# Auch dieser Knopf muss VOR dem Prozessstart stehen (Bindung beim Import). Exakt "1", nichts sonst.
_PENDING_STAGE_EXTRA = 299 if os.environ.get("MOSAIC_PENDING_STAGE_FEATURES") == "1" else 0
# S3 des Netz-Tilings, Eingangsblock "offene Chip-Stufe" (PREREG_entity_net_tiling.md par.4i-h-7, engine/src/chip_stage.rs,
# engine/py/chip_stage_features.py): mit MOSAIC_CHIP_STAGE_FEATURES=1 haengt der Python-Encoder 36 Werte GANZ HINTEN an
# (888 -> 924, mit E4 972, mit Chip-Gedaechtnis 954, beides 1002). Nicht kombinierbar mit MOSAIC_MARGIN_NOW_BOOKED
# (chip_stage_features.chip_stage_config_error). Die Engine erkennt das Modell an der Flach-Breite
# (chip_stage.rs chip_stage_base_width). Auch dieser Knopf muss VOR dem Prozessstart stehen.
_CHIP_STAGE_EXTRA = 36 if os.environ.get("MOSAIC_CHIP_STAGE_FEATURES") == "1" else 0
# S4-Eingangsvariante (PREREG_entity_net_tiling.md par.4i-f, Inventur docs/solver_inputs_inventory.md):
# mit MOSAIC_NO_SOLVER_INPUTS=1 LASSEN die Encoder die 92 Werte weg, die aus dem Tiling-Loeser
# stammen (`estimated_score` je Spieler, Indizes 89 und 141 des Bestandsvektors, plus die 90
# Werte der Tiling-Projektion ab 794; Spiegel von features.rs::SOLVER_INPUT_VALUES). Alles
# dahinter rutscht nach vorn, die Reihenfolge der uebrigen Werte bleibt. Breiten: 796, 844, 826,
# 874, 798, 846, 828, 876. Die Engine erkennt ein Modell dieser Variante an der Flach-Breite
# (features.rs::solver_free_legacy_width), nicht an diesem Knopf. Auch dieser Knopf muss VOR dem
# Prozessstart stehen (Bindung beim Import). Exakt "1", nichts sonst.
NO_SOLVER_INPUTS = os.environ.get("MOSAIC_NO_SOLVER_INPUTS") == "1"
SOLVER_INPUT_VALUES = 92
_SOLVER_INPUT_DELTA = -SOLVER_INPUT_VALUES if NO_SOLVER_INPUTS else 0
INPUT_SIZE = 888 + _SUPPLY_DEMAND_EXTRA + _CHIP_MEMORY_EXTRA + _MARGIN_BOOKED_EXTRA + _PENDING_STAGE_EXTRA + _CHIP_STAGE_EXTRA + _SOLVER_INPUT_DELTA  # state_to_tensor (564 Basis +74 Endwertungs-/Geometrie + 46 Linien-Features; 60 je Spieler; +5 Beutel/Turm-Farbanteil; +18 Kuppelstapel-Maske; +1 wild_remaining_frac; +6 col_f_max des ziehenden Spielers; +8 Plattentyp-Sicht, +10 Strafleisten-Farben, +12 Phantom-Anteile -- PREREG_stack_top_feature.md par.10, 2026-09-05; +39 Sicht-Anbau Abschnitt 16 -- P.3/P.7/P.9/P.11-P.15, PREREG_stack_top_feature.md par.15/par.16, 2026-09-13; +90 Tiling-Projektion Abschnitt 17, Variante C Arm v29-b07, PREREG_round_transition_search_sampling.md par.18, 2026-09-17; +4 geordnete eigene Designs Abschnitt 18, P.16/R2, PREREG_dome_return_order.md par.12.6/12.8, 2026-09-18)
                        # +11 Kuppelstapel-Wissen aus `dome_pool_view` (Praefixlaenge; eigene Bloecke Laenge/Spezial/Wild;
                        #  Typenfolge der obersten 4 Positionen des obersten eigenen Blocks; fremde Bloecke Laenge/Spezial/Wild)
                        #  -- Variante B, PREREG_dome_stack_information_sets.md par.7/par.15f, PREREG_v28_window.md par.6, 2026-09-11: 744 -> 755
                        # (redundantes unused_chip_colors-Feature entfernt: -10; bag_count ergänzt: +1;
                        #  floor-Normierung /7.0 -> /4.0 korrigiert (kein Dim-Effekt);
                        #  Bonuschip-Farbmaske je Fabrik ergänzt: +5*4=+20; 673 -> 664 -> 684;
                        #  wild_remaining_frac ergänzt (Wild-Anteil der verdeckten Kuppelstapel-Restplatten): 707 -> 708)
# Breite DESSELBEN Layouts mit den Loeser-Werten (= INPUT_SIZE ohne den Knopf). Die Block-Schaltstellen
# des Encoders (E4, Chip-Gedaechtnis, Rundenabrechnung, Abschnitte 16-18) entscheiden an dieser Breite.
LEGACY_INPUT_SIZE = INPUT_SIZE - _SOLVER_INPUT_DELTA
# S3 des Netz-Tilings (PREREG_entity_net_tiling.md par.4i-h-7): 451 -> 467 (451..465 Chip-Arten, 466 Abschluss der
# Chip-Auswahl, engine/py/chip_policy_target.py), NUR mit dem Knopf MOSAIC_CHIP_POLICY=1 in der Umgebung bei Prozessstart.
# Ohne Knopf bleibt der Raum 451 breit (Gewichte, Cache-Schluessel und Caches unveraendert). Rust-Seite:
# net_mcts.rs NUM_ACTIONS = 467 (Tor CHIP_POLICY_MIN_POLICY_WIDTH), also NUM_ACTIONS_CHIP hier.
NUM_ACTIONS_BASE = 451
NUM_ACTIONS_CHIP = 467
NUM_ACTIONS = NUM_ACTIONS_CHIP if os.environ.get("MOSAIC_CHIP_POLICY") == "1" else NUM_ACTIONS_BASE
# NUM_ACTIONS (Bestandsbreite 451): action_to_id Ausgabebereich (405 = dome_stack_peek: Aktion A Schritt 1, parameterlos)
                        #  (415..450 Zell-IDs des Tilings, 415 + row6*6 + col6, S1 des Netz-Tilings,
                        #   PREREG_entity_net_tiling.md par.4i-b, 2026-12-03/07; 415 -> 451, additiv: eine ZWEITE
                        #   Abbildung der Tiling-Platzierung neben 274..327, neural_net.tiling_cell_action_id;
                        #   415er-Netze bleiben spielbar, Tor net_mcts.rs TILING_POLICY_MIN_POLICY_WIDTH)
                        #  (414 dome_stack_stop "aufhoeren zu ziehen", K2, PREREG_entity_search_generations.md par.3,
                        #   2026-11-30; 414 -> 415, additiv: 414er-Netze bleiben spielbar, virtuelles Logit in net_mcts.rs)
                        #  (406..410 choose_moon_top je Farbe, 411..413 choose_return_first je Zieh-Position: Weg A + R3,
                        #   PREREG_moon_stack_order.md par.12.6/12.10, PREREG_dome_return_order.md par.12.7-12.9, 2026-09-18; 406 -> 414)
                        # (Baustein B, zweistufiger Kuppel-Suchknoten: 328 (Stone+Tiling)
                        #  + 27 choose_dome_slot (Kachel*Slot) + 36 choose_draw_stack_slot
                        #  (Pending*Slot) + 4 choose_dome_rotation (gemeinsam fuer beide
                        #  Pfade) + 6 use_chips + 4 bonus_chip + 1 dome_stack_peek = 406;
                        #  ersetzt die vorherige dome_slot_head/dome_rotation_head-
                        #  Prior-Faktorisierung, siehe net_mcts.rs::build_untried_actions)

# --- VERSION DER MERKMALSFORMELN (2026-09-17, Nutzer-Entscheid Weg (1) aus
#     PREREG_rust_data_layer.md par.9a) ---
#
# WAS SIE MARKIERT: den A2-Phantom-Abzug in `provocation::remaining_colors` bzw.
# `still_reachable_colors` (Commit 2a0cf4bf, "Code-Abschluss Stufe 1",
# PREREG_code_cleanup_closeout.md par.8 A2, 2026-09-12). Die Funktion zieht
# seither die Phantom-Fliesen der Gegner-Reihen ab, die nie gezogen worden sind.
# Von ihr haengen ZWEI GESPEICHERTE Groessen ab: `cell_reachable_mask`
# (Planes-Kanal 76) und `col_f_max` (6 Flachvektor-Werte). Records von VOR dem
# 2026-09-12 tragen die alte Zahl, der Rust-Bauer rechnet die neue -- beide
# Bauer sind auf Alt-Records also NICHT mehr bit-identisch (par.9a: 2 von 300
# Zustaenden, je 1 Wert in Kanal 76; auf frischen Records 0 von 600).
#
# WOZU SIE DIENT: sie steht in BEIDEN Cache-Schluesseln (Block:
# `engine/py/file_cache_key.py`, Fenster: `engine/py/corpus_dataset.py
# ::window_cache_key`) und trennt damit alte von neuer Semantik, statt sie
# unter einem Namen zu memoisieren.
#
# REGEL: wer eine Merkmalsformel aendert, die eine GESPEICHERTE Groesse betrifft
# (heute `cell_reachable_mask`, `col_f_max`), zieht diese Version im SELBEN Zug
# hoch. Sonst adressieren zwei verschiedene Datensaetze denselben Schluessel --
# dieselbe Fehlerklasse, die am 2026-09-14 b02s Monolithen gekostet hat.
FEATURE_FORMULA_VERSION = "a2phantom-20260912"

# --- TRAININGSPARAMETER NN ---
BATCH_SIZE    = 256
HIDDEN_SIZE   = 512   # Neuronen pro Hidden Layer (2^x)
LEARNING_RATE = 0.0004
# Value-Head (Sieg/Niederlage) zurueckgeholt + neuer Punktestand-Aux-Head
# (siehe neural_net.py::VALUE_SCHEMA_VERSION). Beide Gewichte bewusst klein
# ggue. dem Policy-Loss (der bleibt das Trainingsziel, das die Suche/Self-Play
# tatsaechlich nutzt) -- reine Trunk-Zusatzsignale, kein Ersatz fuer Stufe 1/3.
# VALUE_WEIGHT 1.0 -> 0.2 (2026-07-17): v8-Sanity-Check zeigte massives
# Value-Head-Overfitting (Val-R²=-0.43, Train/Val-Loss-Verhaeltnis 48.6x,
# waehrend der Punktestand-Aux-Head mit demselben Trunk nur 2.7x zeigte,
# Val-R²=0.27 -- im historischen 0.2-0.3-Plateau). Early Stopping beobachtet
# nur das Policy-Plateau, nichts bremste das Value-Overfitting waehrend der
# 55 Epochen. Kleineres Gewicht soll den Trunk weniger stark aufs leicht
# auswendig lernbare ±1-Ziel ausrichten.
VALUE_WEIGHT  = 0.2
POINTS_WEIGHT = 0.5
# K7 (PREREG_entity_search_generations.md par.6, 2026-11-30): Ownership-Kopf
# (Task #9, OWNERSHIP_TARGETS/OWNERSHIP_WEIGHT) und seine Konjunktions-
# Erweiterung (CONJUNCTIONS_PER_PLAYER/CONJUNCTION_TARGETS) sind entfernt.

# Task #12: Distributionaler Punkte-Kopf. 0 = AUS (Skalar-Regression wie bisher),
# >0 = Anzahl der Bins, ueber die der `points_head` eine VERTEILUNG der
# tanh-gestauchten Punktedifferenz vorhersagt statt eines Punktschaetzers.
#
# Idee (Bellemare et al. C51; Farebrother et al. 2024 "Stop Regressing"):
# ein Kreuzentropie-Ziel ueber Bins liefert ein reicheres Gradientensignal als
# MSE und ist gegen Ausreisser robuster -- bei identischer Schnittstelle nach
# aussen, weil weiterhin der ERWARTUNGSWERT der Verteilung als Skalar
# ausgegeben wird. `net.rs` liest out[0..3] positionsbasiert und merkt davon
# nichts; die Verteilungs-Logits haengen ZULETZT an den Ausgaben (nach
# `ownership`, gleiches Muster wie Task #9).
#
# 51 Bins = C51-Standardwert. Glaettung per HL-Gauss (Gauss-CDF-Differenzen
# ueber die Bin-Kanten) statt Two-Hot -- laut "Stop Regressing" durchweg besser.
POINTS_DIST_BINS   = 0
POINTS_DIST_SIGMA  = 0.75   # Glaettungsbreite in BIN-BREITEN (Paper-Empfehlung)

# Ast M (PREREG_entity_search_generations.md par.4j): Margin-Verteilungs-Kopf.
# Stelle des ANGEZEIGTEN Punktestands (`players[].score`, geklemmt) im
# Flachvektor: Abschnitt 5 "Spielerblock", Ego zuerst (`state.current_player`),
# je Spieler 52 Werte, erster Wert `score / 100` (features.rs:1406 im Direktpfad,
# :865 im JSON-Pfad). Davor stehen 88 Werte (Abschnitte 1-4: 27 + 8 + 4 x 12 + 5).
# Der Kopf liest daraus im Graphen die verbuchte Margin m_now. Festgenagelt gegen
# `state.players[].score` in tools/tests/test_margin_dist_head.py.
FLAT_EGO_SCORE_INDEX = 88
FLAT_OPP_SCORE_INDEX_LEGACY = 88 + 52  # Bestandsbreiten; Modelle OHNE Loeser-Werte: eine Stelle frueher (neural_net.margin_now_from_flat, an der Modellbreite)
FLAT_OPP_SCORE_INDEX = FLAT_OPP_SCORE_INDEX_LEGACY - (1 if NO_SOLVER_INPUTS else 0)  # fuer den Encoder-Prozess dieses Knopfs
FLAT_SCORE_SCALE = 100.0
# Bereiche des Kopfs: ganze Punkte k = MARGIN_K_MIN..MARGIN_K_MAX, Breite 1, die
# beiden Raender offen (sie nehmen alles jenseits auf). Rand R = 55 nach der
# Zaehlung in M0 (par.10.22): P0,5/P99,5 des Rests reichen in R1/R2 bis -53/+54
# Punkte (evaluations/artifacts/margin_dist_count_g1.json), 50 liess dort 1,5 Prozent
# der Zustaende in den Rand fallen.
MARGIN_K_MIN = -55
MARGIN_K_MAX = 55
# Feste Margin-Utility u(x) = sigmoid(MARGIN_UTILITY_K * x) - 0,5 (par.4j, ENTSCHIEDEN
# 2026-12-01, k = 0,25); nur fuer den Zusatzausgang `value_eu`.
MARGIN_UTILITY_K = 0.25
# Feste Arme A1/A2 (PREREG_entity_value_target.md par.4k, `--margin-round-blocks`): die
# Rundenbloecke lesen die Runde des Zustands im Graphen aus dem Flachvektor, Abschnitt 1
# "Globale Infos", erster Wert `round_number / 6` (features.rs:1299 im Direktpfad, :759 im
# JSON-Pfad). Festgenagelt gegen `state.round` und das Cache-Feld `rounds` in
# tools/tests/test_margin_dist_head.py.
FLAT_ROUND_INDEX = 0
FLAT_ROUND_SCALE = 6.0
# Zahl der Rundenbloecke: R1..R4 (R5 liest in A1 den Hauptausgang).
MARGIN_ROUND_BLOCKS = 4
