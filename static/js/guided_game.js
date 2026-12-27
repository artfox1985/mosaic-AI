// Tutorial-Spiel: fuehrt einen Neuling durch eine echte Partie (Server-Teil: guided_game.py).
// Runde 1 und 2: ein Schritt nach dem anderen, alles andere ist gesperrt. Runde 3 und 4: drei Zuege zur Wahl, nur
// sie sind anklickbar; beim Fliesenlegen dort alle erlaubten Felder.
// Runde 5: freies Spiel. Nicht zu verwechseln mit tutorial.js, dem Erklaervideo.
//
// Die Fuehrung greift nicht in app.js ein: ein Takt liest den Spielzustand (S und die offenen Fenster), sucht das
// Element fuer den naechsten Klick und legt einen Ring darum.
const GUIDE = {
  on: false, paused: false, logFile: undefined, scoring: {},
  state: null,          // zuletzt gesehener Zustand S
  answer: null,         // Antwort von /guided/step zu diesem Zustand, null = wird geholt
  request: 0,
  seen: new Set(),      // schon gezeigte Erklaerungen
  lessons: [],          // Regeln zum aktuellen Schritt
  targets: [],          // Elemente, die gerade angeklickt werden duerfen
  picked: null,         // Runde 3 und 4: zuletzt angeklickter der drei Zuege
  html: '', scrolledTo: '',
};
const GUIDE_TICK_MS = 120;
const GUIDE_HUMAN = 0;
const GUIDE_GAME_AREAS = '#board0,#board1,#factories-panel,#info-area,#auslage-area,#scoring-edit-btn,'
  + '#moon-overlay,#dome-overlay,#chip-overlay,#place-toolbar,#tiling-finish-overlay';

// -- START UND ENDE ------------------------------------------------------------
async function startGuidedGame() {
  document.getElementById('newgame-overlay').style.display = 'none';
  const typed = document.getElementById('ng-name').value.trim();
  const d = await api('/new_game', {guided: true, names: [typed && typed !== 'Spieler 1' ? typed : 'Du', '']});
  if (!d.ok) { showError(d.error); return; }
  AI_ENABLED = true;
  AI_PLAYER = d.ai_player;
  hintCandidates = null;
  pendingStackPlacement = null;
  const tiles = await api('/scoring_tiles');
  if (tiles.ok) allScoringTiles = tiles.tiles;
  adoptNewGame(d);
  await resumeGuidedGame();
  await aiDoStartTile();
}

// Schaltet die Fuehrung ein, wenn auf dem Server ein Tutorial-Spiel laeuft (nach dem Start und nach einem Neuladen).
async function resumeGuidedGame() {
  const status = await api('/guided/status').catch(() => null);
  if (!status || !status.active) return;
  if (window._gameLogFile === undefined) window._gameLogFile = status.log_file;
  TEACHER_LEVEL = 1;
  let stored = {};
  try { stored = JSON.parse(sessionStorage.getItem(guideStoreKey(status.log_file))) || {}; } catch (e) { /* leer */ }
  Object.assign(GUIDE, {on: true, paused: !!stored.paused, logFile: status.log_file, scoring: status.scoring,
    state: null, answer: null, lessons: [], seen: new Set(stored.seen || []), html: ''});
}

function guideStoreKey(logFile) { return 'mosaic-guide-' + logFile; }

function guideRemember() {
  try {
    sessionStorage.setItem(guideStoreKey(GUIDE.logFile), JSON.stringify({seen: [...GUIDE.seen], paused: GUIDE.paused}));
  } catch (e) { /* Speicher gesperrt: nach einem Neuladen kommen die Erklaerungen noch einmal */ }
}

function pauseGuide(paused) {
  GUIDE.paused = paused;
  GUIDE.state = null;          // beim Weitermachen den Rat zur aktuellen Stellung neu holen
  clearHintHighlights();
  guideRemember();
  guideTick();
}

function stopGuide() {
  GUIDE.on = false;
  clearHintHighlights();
  guideTick();
}

// -- ERKLAERUNGEN ZWISCHENDURCH ------------------------------------------------
// Reihenfolge = Reihenfolge der Partie. Gezeigt wird die erste, die zur Stellung passt und noch nicht dran war.
const GUIDE_INTROS = [
  {key: 'welcome', when: () => S.round === 1, title: 'Willkommen bei Mosaic-AI!',
   text: () => `Du baust eine Kuppel aus bunten Fliesen und sammelst dabei Punkte. Gespielt werden fünf Runden gegen
     den ${_escapeHtml(S.players[AI_PLAYER].name)}. In den ersten beiden Runden zeige ich dir jeden Klick, danach
     entscheidest du immer mehr selbst. Dein Brett ist das obere.`},
  {key: 'scoring', when: () => S.round === 1, title: 'Womit du am Ende Punkte holst',
   text: () => 'In jeder Partie gelten drei Wertungsplatten. Diesmal: '
     + (S.scoring_tile_ids || []).map(id => {
       const tile = allScoringTiles.find(t => t.id === id);
       return tile && GUIDE.scoring[id] ? `<strong>${tile.emoji} ${tile.name}:</strong> ${GUIDE.scoring[id]}` : '';
     }).join(' ')},
  {key: 'draft', when: () => S.round === 1 && S.players.every(p => p.start_placed), title: 'Runde 1: Fliesen sammeln',
   text: () => `Ihr seid abwechselnd dran. In jedem Zug machst du genau eine Sache: Fliesen nehmen, eine Kuppelplatte
     legen oder ein Bonusplättchen nehmen. Links auf deinem Brett sind die sechs Musterreihen, die du füllen willst.`},
  {key: 'tiling', when: () => S.phase === 'tiling', title: 'Alles verteilt: jetzt kommen die Fliesen in die Kuppel',
   text: () => 'Alle Fabriken sind leer. Jetzt bringt dir jede volle Musterreihe eine Fliese in der Kuppel und Punkte.'},
  {key: 'round2', when: () => S.round === 2 && S.phase === 'drafting', title: 'Runde 2: noch einmal zusammen',
   text: () => 'Die Fabriken sind wieder voll. Angefangene Reihen und Bonusplättchen hast du behalten.'},
  {key: 'round3', when: () => S.round === 3 && S.phase === 'drafting', title: 'Runde 3: jetzt wählst du',
   text: () => `Ab jetzt zeige ich dir die drei besten Züge. Sie tragen die Nummern #1, #2 und #3. Such dir einen
     davon aus.`},
  {key: 'tiling3', when: () => S.round === 3 && S.phase === 'tiling', title: 'Fliesen legen: du entscheidest',
   text: () => `Alle erlaubten Felder leuchten blau. Mein Vorschlag ist gestrichelt umrandet, du darfst ein anderes Feld
     nehmen.`},
  {key: 'round5', when: () => S.round === 5 && S.phase === 'drafting', title: 'Runde 5: du spielst allein',
   text: () => `Das ist die letzte Runde, und du schaffst sie ohne Hilfe. Neue Kuppelplatten gibt es nicht mehr. Reihen,
     die jetzt nicht voll werden, bringen nichts mehr. Fülle also, was du noch fertig bekommst.`},
];

function currentIntro() {
  if (!S || S.phase === 'end' || S.phase === 'final') return null;
  return GUIDE_INTROS.find(i => !GUIDE.seen.has('intro-' + i.key) && i.when()) || null;
}

function closeIntro(key) {
  GUIDE.seen.add('intro-' + key);
  guideRemember();
  guideTick();
}

// -- RAT ZUR STELLUNG HOLEN ----------------------------------------------------
function guideHumanIsDue() {
  if (S.phase === 'tiling') return !humanTilingDone;
  if (S.phase !== 'drafting') return false;
  return (S.players.every(p => p.start_placed) ? S.current_player : activePlacingPlayer()) === GUIDE_HUMAN;
}

async function fetchGuideStep() {
  GUIDE.lessons.forEach(l => GUIDE.seen.add('lesson-' + l.key));
  if (GUIDE.lessons.length) guideRemember();
  GUIDE.lessons = [];
  GUIDE.answer = null;
  const request = ++GUIDE.request;
  if (!guideHumanIsDue()) { GUIDE.answer = {mode: 'wait'}; return; }
  const d = await api('/guided/step').catch(() => ({ok: false}));
  if (request !== GUIDE.request) return;      // die Stellung ist inzwischen eine andere
  GUIDE.answer = d.ok ? d : {mode: 'none'};
  GUIDE.lessons = (d.lessons || []).filter(l => !GUIDE.seen.has('lesson-' + l.key));
  GUIDE.picked = null;
}

// -- WELCHES ELEMENT IST ALS NAECHSTES DRAN? -----------------------------------
// Jede Funktion gibt [Element, Anweisung] zurueck. Sie liest nur, was gerade offen und ausgewaehlt ist; nach jedem
// Klick ergibt sich der naechste Teilschritt von selbst.
const guideBoard = sel => document.querySelector(`#board${GUIDE_HUMAN} ${sel}`);
const guideColor = c => `<span class="tile sm ${normColor(c)}" style="display:inline-block;vertical-align:-3px"></span> ${c}`;

// Farbe ueber normColor vergleichen: "türkis" traegt im Zustand einen Umlaut, die Klassen nicht.
function guideStoneSource(m) {
  // Mond: der gemeinsame Kasten oben zuerst, sonst die Fliesen auf den Fabriken (beides derselbe Zug).
  const area = m.source === 'SMALL_FACTORY_MOON' ? '#factories-panel'
    : `#factories-list-area .fcard[data-fid="${m.factory_id === null ? 'GF' : m.factory_id}"]`;
  return [...document.querySelectorAll(`${area} [data-src="${m.source}"]`)]
    .find(e => normColor(e.dataset.color) === normColor(m.color));
}

const guideStoneRow = m => guideBoard(m.row < 0 ? '.floor' : `.prow[data-ri="${m.row}"]`);

const guideStoneSelected = m => sel && sel.source === m.source && sel.factory_id === m.factory_id
  && normColor(sel.color) === normColor(m.color);

function guideStoneTarget(m) {
  if (moonModal) {
    if (m.moon_order.length !== moonModal.items.length + moonModal.ordered.length) {
      return [document.getElementById('moon-overlay'), 'Staple die übrigen Fliesen, wie du magst.'];
    }
    const next = m.moon_order[moonModal.ordered.length];
    const fits = moonModal.ordered.every((o, i) => normColor(o.color) === normColor(m.moon_order[i]));
    if (!fits) return [document.getElementById('moon-reset-btn'), 'Setz die Reihenfolge zurück.'];
    if (next === undefined) return [document.getElementById('moon-confirm'), 'Bestätige den Stapel.'];
    const index = moonModal.items.findIndex(i => normColor(i.color) === normColor(next));
    const place = moonModal.ordered.length === 0 ? 'ganz nach unten'
      : moonModal.items.length === 1 ? 'ganz nach oben' : 'als Nächstes darauf';
    return [document.getElementById('moon-tiles').children[index],
            `Die übrigen Fliesen kommen auf den Mond. Klick auf ${guideColor(next)}, das kommt ${place}.`];
  }
  if (guideStoneSelected(m)) {
    return [guideStoneRow(m), m.row < 0
      ? 'Leg sie zu den zerbrochenen Fliesen. Das ist hier der kleinste Schaden.' : `Leg sie in Reihe ${m.row + 1}.`];
  }
  const where = m.source === 'SMALL_FACTORY_MOON' ? 'vom Mond' : `aus ${factoryCityName(m.factory_id)}`;
  return [guideStoneSource(m), `Nimm ${guideColor(m.color)} ${where}.`];
}

function guidePlateTarget(m) {
  const id = m.chosen_id ?? m.tile_id;
  const pend = pendingStackPlacement;
  if (pend) {
    if (pend.slot_r !== m.slot_row || pend.slot_c !== m.slot_col) {
      return [guideBoard(`.dslot[data-row="${m.slot_row}"][data-col="${m.slot_col}"]`),
              'Leg die Platte auf dieses Feld deiner Kuppel.'];
    }
    // Ohne empfohlene Drehung passt jede.
    const turn = m.rotation === undefined ? 0 : (m.rotation - (pend.rotation || 0) + 360) % 360;
    const buttons = document.querySelectorAll('#place-toolbar button');
    if (turn === 270) return [buttons[0], 'Dreh die Platte nach links.'];
    if (turn) return [buttons[1], `Dreh die Platte nach rechts${turn === 180 ? ', zweimal' : ''}.`];
    return [buttons[2], 'So liegt sie richtig. Klick auf „Legen“.'];
  }
  if (domeModal) {
    const order = domeModal.stack_draw?.return_rest ? domeModal.stack_draw.return_order : null;
    if (domeModal.tile_id === id) {
      if (order && order.length < m.return_order.length) {
        return [document.querySelector(`#dome-pool .ptile[data-id="${m.return_order[order.length]}"]`),
                'Die übrigen Platten kommen unter den Stapel. Klick sie in dieser Reihenfolge an.'];
      }
      return [document.getElementById('dome-confirm'), 'Diese Platte nehmen wir. Klick auf „Platte legen“.'];
    }
    return [document.querySelector(`#dome-pool .ptile[data-id="${id}"]`), 'Wähle diese Platte.'];
  }
  if (m.type === 'dome_stack') return [null, 'Die Platte wird aufgedeckt …'];
  return [document.querySelector(`.dgtile[data-tile-id="${id}"]`), 'Wähle diese Kuppelplatte aus der Auslage.'];
}

function guidePlaceTarget(m) {
  const {currentTilingRi, isChipOnly} = getTilingRowState(GUIDE_HUMAN);
  const field = guideBoard(`[data-tiling="${GUIDE_HUMAN},${m.slot_row},${m.slot_col},${m.space_index}"]`);
  const p = pendingTiling;
  if (p && p.ri === m.pattern_row && p.sr === m.slot_row && p.sc === m.slot_col && p.si === m.space_index) {
    if (isLastPatternRow(GUIDE_HUMAN, p.ri) && humanChipRows().length) {
      return [document.getElementById('tiling-finish-btn'), 'Schließ damit das Legen ab.'];
    }
    return [field, 'Klick noch einmal auf dasselbe Feld, dann liegt die Fliese fest.'];
  }
  if (tilingRow === m.pattern_row) return [field, `Leg die Fliese aus Reihe ${m.pattern_row + 1} auf dieses Feld.`];
  if (isChipOnly && currentTilingRi < m.pattern_row) return guideSkipChipTarget(currentTilingRi);
  return [guideBoard(`.prow[data-ri="${m.pattern_row}"]`), `Klick auf Reihe ${m.pattern_row + 1}.`];
}

function guideSkipChipTarget(ri) {
  return [guideBoard('[onclick^="skipChipRow"]'),
          `Reihe ${ri + 1} ginge mit Bonusplättchen, die sparen wir uns aber. Klick auf „ignorieren“.`];
}

function guideChipTarget(m) {
  if (chipModal && chipModal.ri === m.row) {
    const group = m.groups[chipModal.confirmedGroups.length];
    if (!group) return [document.getElementById('chip-confirm'), 'Die Lücke ist gefüllt. Klick auf „Fliesen legen“.'];
    if (chipModal.selectionIds.some(id => !group.includes(id))) {
      return [document.querySelector('#chip-overlay .btn.danger'), 'Leer die Auswahl und fang neu an.'];
    }
    const next = group.find(id => !chipModal.selectionIds.includes(id));
    if (next === undefined) return [document.getElementById('chip-add-btn'), 'Diese Plättchen ergeben eine Fliese.'];
    const index = chipModal.availableChips.findIndex(c => c.id === next);
    return [document.getElementById('chip-pool').children[index],
            `Wähle dieses Plättchen (${chipModal.selectionIds.length + 1} von ${group.length}).`];
  }
  const text = `Fülle Reihe ${m.row + 1} mit Bonusplättchen auf.`;
  if (_tilingFinishOffen) {
    const index = humanChipRows().findIndex(r => r.ri === m.row);
    return [document.querySelectorAll('.finish-chip-btn')[index], text];
  }
  const {currentTilingRi, isChipOnly} = getTilingRowState(GUIDE_HUMAN);
  if (isChipOnly && currentTilingRi < m.row) return guideSkipChipTarget(currentTilingRi);
  return [guideBoard(`.prow[data-ri="${m.row}"]`), text];
}

function guideTarget(m) {
  switch (m.type) {
    case 'stone': return guideStoneTarget(m);
    case 'start_tile': case 'dome_display': case 'dome_stack': return guidePlateTarget(m);
    case 'dome_stack_peek':
      // Das Fenster ist offen, die erste Platte aber noch unterwegs: kein Ziel, sonst zahlt ein schneller Klick doppelt.
      if (domeModal && !(S.pending_stack_draw || []).length) return [null, 'Die Platte wird gezogen …'];
      return domeModal ? [document.getElementById('stack-peek-more-btn'), 'Zieh noch eine Platte.']
        : [document.getElementById('stack-picker-btn'), 'Zieh eine Kuppelplatte vom Stapel.'];
    case 'dome_stack_stop': return [document.getElementById('stack-stop-btn'), 'Hör auf zu ziehen und dreh die Platten um.'];
    case 'bonus_chip': return [document.querySelector(`#factories-list-area [data-chip-fid="${m.factory_id}"]`),
      `Nimm das Bonusplättchen aus ${factoryCityName(m.factory_id)}.`];
    case 'place': return guidePlaceTarget(m);
    case 'chips': return guideChipTarget(m);
    case 'end': return [document.getElementById('tiling-finish-btn'),
      'Mehr lässt sich nicht legen. Schließ das Legen ab, dann ist der Gegner dran.'];
    default: return [null, 'Kein Zug möglich, es geht von selbst weiter.'];
  }
}

// Nach einem Neuladen mitten im Stapelzug ist das Fenster zu: wieder oeffnen, sonst fehlt das Ziel.
function reopenStackDialog(m) {
  if (!m.type.startsWith('dome_stack') || !(S.pending_stack_draw || []).length) return;
  if (domeModal || pendingStackPlacement || AI_THINKING) return;
  openDomeModal(GUIDE_HUMAN, -1, -1, true);
  if (S.stack_draw_stopped) stackStopAndChoose();
}

// -- RUNDE 3 UND 4: DREI ZUEGE ZUR WAHL ----------------------------------------
// Ist einer schon angefangen (Fenster offen oder Platte in der Hand), zaehlen nur noch die Zuege, die dazu passen.
function startedOptions(options) {
  if (moonModal) return options.filter(o => o === GUIDE.picked);
  const tile = pendingStackPlacement?.tile_id ?? domeModal?.tile_id;
  return tile === undefined || tile === null ? []
    : options.filter(o => o.move.type === 'dome_display' && o.move.tile_id === tile);
}

// Welche Elemente bekommen die Nummer des Zugs? Woher und wohin; nach dem Aufnehmen nur noch das passende Ziel.
function optionMarks(m) {
  if (m.type === 'stone') return !sel || guideStoneSelected(m) ? [guideStoneSource(m), guideStoneRow(m)] : [guideStoneSource(m)];
  if (m.type === 'dome_display') {
    return [document.querySelector(`.dgtile[data-tile-id="${m.tile_id}"]`),
            guideBoard(`.dslot[data-row="${m.slot_row}"][data-col="${m.slot_col}"]`)];
  }
  return [guideTarget(m)[0]];
}

const GUIDE_MOON_WHY = `Vom Mondstapel kann man später nur die oberste Fliese nehmen. Was oben liegt, bekommt also vielleicht
  schon der Gegner. Diese Reihenfolge hält der Lehrer für die beste.`;

function choiceView(head, options) {
  const started = startedOptions(options);
  if (started.length) {
    const steps = started.map(o => guideTarget(o.move));
    const same = steps.every(([el]) => el === steps[0][0]);
    // Zurueck zur Auswahl bleibt moeglich.
    const back = ['#moon-overlay .cancel-btn', '#dome-overlay .cancel-btn', '#place-toolbar button:last-child']
      .map(s => document.querySelector(s));
    return {head, text: `${started.map(o => '#' + o.rank).join(', ')}: ${steps[0][1]}`, why: moonModal ? GUIDE_MOON_WHY : started[0].why.join(' '),
            target: same ? steps[0][0] : null, targets: [...steps.map(s => s[0]), ...back], block: true,
            marks: same ? [] : started.map((o, i) => [o.rank, [steps[i][0]]])};
  }
  const cards = options.map(o => `<div class="gb-option r${o.rank}">
    <strong><span class="gm-no r${o.rank}">#${o.rank}</span> ${guideOptionTitle(o.move)}</strong>${o.why.slice(0, 2).join(' ')}</div>`);
  const targets = options.flatMap(o => [guideTarget(o.move)[0], o.move.type === 'stone' ? guideStoneSource(o.move) : null])
    .filter(Boolean);
  return {head, text: sel ? 'Und jetzt in die markierte Reihe.' : 'Du bist dran. Such dir einen der drei besten Züge aus:',
          why: `<div class="gb-options">${cards.join('')}</div>`, marks: options.map(o => [o.rank, optionMarks(o.move)]),
          targets, block: targets.length > 0};
}

// Rahmen und Nummern. Zeigen mehrere Zuege auf dasselbe Feld, stehen dort alle Nummern, der Rahmen hat die Farbe des besten.
function drawGuideMarks(marks) {
  const ranks = new Map();
  marks.forEach(([rank, elements]) => elements.filter(Boolean).forEach(el => ranks.set(el, [...(ranks.get(el) || []), rank])));
  const html = [...ranks].map(([el, list]) => {
    const r = el.getBoundingClientRect();
    return `<div class="gm-box r${list[0]}${el.matches('.prow') ? ' row' : ''}" style="left:${r.left - 4}px;top:${r.top - 4}px;width:${r.width + 8}px;height:${r.height + 8}px">
      <div class="gm-nos">${list.map(n => `<span class="gm-no r${n}">#${n}</span>`).join('')}</div></div>`;
  }).join('');
  const box = guideElement('guide-marks');
  if (GUIDE.marksHtml !== html) { GUIDE.marksHtml = html; box.innerHTML = html; }
}

// -- LEISTE UND RING -----------------------------------------------------------
function guideOptionTitle(m) {
  if (m.type === 'stone') {
    const from = m.source === 'SMALL_FACTORY_MOON' ? 'vom Mond' : `aus ${factoryCityName(m.factory_id)}`;
    return `${m.count}× ${m.color} ${from} ${m.row < 0 ? 'zu den zerbrochenen Fliesen' : `in Reihe ${m.row + 1}`}`;
  }
  if (m.type === 'dome_display') {
    const column = ['links', 'in der Mitte', 'rechts'][m.slot_col];
    return `Kuppelplatte legen: ${m.slot_row + 1}. Kuppelreihe ${column}`;
  }
  if (m.type === 'dome_stack_peek') return 'Kuppelplatte vom Stapel ziehen';
  return `Bonusplättchen aus ${factoryCityName(m.factory_id)} nehmen`;
}

// Was gerade in der Leiste steht: {head, text, why, rules, side, target, soft, block}
function guideView() {
  const head = `Tutorial · Runde ${S.round} von 5`;
  const guided = S.round <= 2 || (S.round <= 4 && S.phase === 'drafting');   // nur Vorgegebenes ist anklickbar
  const intro = currentIntro();
  if (intro) {
    return {head, text: intro.title, why: intro.text(), block: guided,
            side: `<button class="confirm" onclick="closeIntro('${intro.key}')">Weiter</button>`};
  }
  if (S.phase === 'end') {
    return {head: 'Tutorial · Endwertung', text: 'Geschafft! Klick auf „Endwertung berechnen“.',
            why: 'Jetzt bringen dir die drei Wertungsplatten noch Punkte: für volle Reihen, Randfliesen und Eckplatten.',
            target: document.querySelector('#info-area .btn.pri'), soft: true};
  }
  if (S.phase === 'final') {
    const [me, other] = [S.players[GUIDE_HUMAN].score, S.players[AI_PLAYER].score];
    return {head: 'Tutorial beendet', text: `Das war deine erste Partie: ${me} zu ${other}.`,
            why: `In der Tabelle siehst du, was jede Wertungsplatte gebracht hat. Bei Gleichstand gewinnt, wer den
              Startspielerstein hat. Über „Neu starten“ spielst du jetzt ohne Anleitung, mit Tipps, wenn du magst.`,
            side: '<button class="confirm" onclick="stopGuide()">Fertig</button>'};
  }
  const a = GUIDE.answer;
  if (!a) return {head, text: 'Einen Moment, ich schaue mir die Lage an …', why: '', block: guided};
  if (a.mode === 'wait') return {head, text: `${_escapeHtml(S.players[AI_PLAYER].name)} ist dran.`, why: 'Schau zu, was sich ändert.', block: guided};
  if (a.mode === 'none') return {head, text: 'Hier fällt mir gerade kein Rat ein.', why: 'Mach einfach den Zug, der dir gefällt.'};
  if (a.mode === 'free') {
    return {head, text: S.phase === 'tiling' ? 'Leg deine vollen Reihen in die Kuppel.' : 'Du bist dran.',
            why: S.phase === 'tiling' ? 'Du kennst das schon. Denk auch an deine Bonusplättchen.'
              : 'Fülle Reihen, für die in deiner Kuppel noch ein Feld frei ist.'};
  }
  if (a.mode === 'choice') return choiceView(head, a.options);
  reopenStackDialog(a.move);
  const [target, text] = guideTarget(a.move);
  const suggest = !guided;
  return {head, text: suggest ? `Mein Vorschlag: ${text}` : text, why: a.why.join(' '), rules: GUIDE.lessons,
          target, soft: suggest, block: !suggest};
}

function guideElement(id, parentHTML) {
  let el = document.getElementById(id);
  if (!el) {
    el = document.createElement('div');
    el.id = id;
    el.innerHTML = parentHTML || '';
    document.body.appendChild(el);
  }
  return el;
}

function drawGuideRing(target, soft, barTop) {
  const ring = document.getElementById('guide-ring');
  const r = target?.getBoundingClientRect();
  if (!r || !r.width) { ring?.remove(); return; }
  const el = guideElement('guide-ring');
  el.className = soft ? 'soft' : '';
  Object.assign(el.style, {left: r.left - 6 + 'px', top: r.top - 6 + 'px', width: r.width + 12 + 'px', height: r.height + 12 + 'px'});
  // Einmal je Ziel ins Bild holen, danach darf der Spieler frei scrollen.
  const key = `${GUIDE.html}|${Math.round(r.left)}|${Math.round(r.top + window.scrollY)}`;
  if (GUIDE.scrolledTo !== key && (r.top < 0 || r.bottom + 24 > barTop)) {
    window.scrollBy({top: r.top - Math.max(0, (barTop - r.height) / 2), behavior: 'auto'});
  }
  GUIDE.scrolledTo = key;
}

function drawGuide() {
  document.getElementById('guide-back')?.remove();
  const v = guideView();
  GUIDE.targets = v.targets || [v.target];
  GUIDE.block = !!v.block;
  const rules = (v.rules || []).map(l => `<div class="gb-rule"><strong>${l.title}:</strong> ${l.text}</div>`).join('');
  const quit = S.phase === 'final' ? ''
    : '<button class="btn" onclick="pauseGuide(true)">Ohne Anleitung weiterspielen</button>';
  const html = `<div class="gb-inner"><div><div class="gb-head">🎓 ${v.head}</div><div class="gb-do">${v.text}</div>
    <div class="gb-why">${v.why}</div>${rules}</div><div class="gb-side">${v.side || ''}${quit}</div></div>`;
  const bar = guideElement('guide-bar');
  if (GUIDE.html !== html) {
    GUIDE.html = html;
    bar.classList.remove('nudge');            // sonst wackelt nach einem Fehlklick jeder neue Text
    bar.innerHTML = html;
    bar.setAttribute('aria-live', 'polite');
  }
  document.body.style.paddingBottom = bar.offsetHeight + 16 + 'px';
  drawGuideMarks(v.marks || []);
  drawGuideRing(v.target, v.soft, bar.getBoundingClientRect().top);
}

function guideTick() {
  if (GUIDE.on && window._gameLogFile !== GUIDE.logFile) GUIDE.on = false;   // eine andere Partie hat begonnen
  const show = GUIDE.on && !GUIDE.paused && !!S;
  document.body.classList.toggle('guided', show);
  if (show) {
    if (S !== GUIDE.state) { GUIDE.state = S; fetchGuideStep(); }
    drawGuide();
    return;
  }
  document.getElementById('guide-bar')?.remove();
  document.getElementById('guide-ring')?.remove();
  document.getElementById('guide-marks')?.remove();
  document.body.style.paddingBottom = '';
  GUIDE.html = GUIDE.marksHtml = '';
  GUIDE.block = false;
  if (GUIDE.on && GUIDE.paused) {
    guideElement('guide-back', '<button class="btn pri" onclick="pauseGuide(false)">🎓 Anleitung wieder einschalten</button>');
  } else document.getElementById('guide-back')?.remove();
}

// -- SPERRE IN RUNDE 1 BIS 4 ---------------------------------------------------
// Vor allen anderen Klick-Behandlungen. Klicks aus dem Programm (isTrusted false) gehoeren zum Ablauf von app.js.
window.addEventListener('click', e => {
  if (!GUIDE.on || GUIDE.paused || !GUIDE.block) return;
  if (!moonModal) GUIDE.picked = GUIDE.answer?.options?.find(o => guideTarget(o.move)[0]?.contains(e.target)) || GUIDE.picked;
  if (!e.isTrusted) return;
  if (!(e.target instanceof Element) || !e.target.closest(GUIDE_GAME_AREAS)) return;
  if (GUIDE.targets.some(el => el && el.contains(e.target))) return;
  e.stopImmediatePropagation();
  e.preventDefault();
  nudgeGuide();
}, true);

function nudgeGuide() {
  const bar = document.getElementById('guide-bar');
  if (!bar) return;
  bar.classList.remove('nudge');
  void bar.offsetWidth;                       // Animation neu starten
  bar.classList.add('nudge');
  const head = bar.querySelector('.gb-head');
  head.textContent = currentIntro() ? '🎓 Klick zuerst auf „Weiter“.'
    : document.getElementById('guide-ring') ? '🎓 Fast! Klick auf das Feld mit dem orangen Ring.'
      : GUIDE.answer?.mode === 'choice' ? `🎓 Nimm ${sel ? 'die markierte Reihe' : 'die Fliesen oder die Platte'} mit #1, #2 oder #3.`
      : '🎓 Einen Moment noch, gleich geht es weiter.';
}

setInterval(guideTick, GUIDE_TICK_MS);
resumeGuidedGame();
