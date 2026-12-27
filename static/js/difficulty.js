// Schwierigkeitsstufen im Dialog "Neues Spiel": Regler, Treppe und Partien-Bilanz.
// Zahl, Namen und Staerken kommen aus /api/levels (difficulty_levels.py), hier steht keine Stufe.
let DIFFICULTY = {levels: [], selected: null};

async function loadDifficultyLevels() {
  if (DIFFICULTY.levels.length) return;
  const d = await api('/levels');
  if (!d.ok) return;
  DIFFICULTY.levels = d.levels;
  const slider = document.getElementById('ng-level');
  slider.max = d.levels.length;
  selectDifficulty(d.default);
}

function selectedDifficulty() {
  return DIFFICULTY.levels.find(l => l.id === DIFFICULTY.selected) || null;
}

function selectDifficulty(id) {
  DIFFICULTY.selected = Number(id);
  const lv = selectedDifficulty();
  if (!lv) return;
  const slider = document.getElementById('ng-level');
  slider.value = lv.id;
  slider.setAttribute('aria-valuetext', `${lv.name}: ${lv.text}`);
  document.getElementById('ng-level-name').textContent = lv.name;
  document.getElementById('ng-level-no').textContent = `Stufe ${lv.id} von ${DIFFICULTY.levels.length}`;
  document.getElementById('ng-level-text').textContent = lv.text;
  document.getElementById('ng-level-stairs').innerHTML = _difficultyStairs(lv);
  document.getElementById('ng-level-wins').innerHTML = _difficultyWins(lv);
  ngUpdateStartLabels();
}

// Treppe: je Stufe ein Balken, Hoehe = gemessene Spielstaerke. Antippen waehlt die Stufe.
function _difficultyStairs(selected) {
  const levels = DIFFICULTY.levels, W = 360, base = 104, step = W / levels.length;
  const lo = levels[0].elo, hi = levels[levels.length - 1].elo;
  return `<svg viewBox="0 0 ${W} 122" aria-hidden="true">` + levels.map((l, i) => {
    const h = 14 + 72 * (l.elo - lo) / (hi - lo), x = i * step + 4, w = step - 8, on = l.id === selected.id;
    const cx = x + w / 2, y = base - h;
    return `<g class="lv-step${on ? ' on' : ''}" onclick="selectDifficulty(${l.id})">`
      + `<title>${_escapeHtml(l.name)}: Spielstärke ${l.elo}</title>`
      + `<rect x="${i * step}" y="0" width="${step}" height="122" fill="transparent"/>`
      + `<path class="lv-bar" d="M${x} ${base}V${y + 4}q0 -4 4 -4H${x + w - 4}q4 0 4 4V${base}Z"/>`
      + (on ? `<text class="lv-val" x="${cx}" y="${y - 5}">${l.elo}</text>` : '')
      + `<text class="lv-no" x="${cx}" y="118">${l.id}</text></g>`;
  }).join('') + '</svg>';
}

// Zehn Punkte: so viele von zehn Partien gewinnt diese Stufe gegen die darunter.
function _difficultyWins(selected) {
  const below = DIFFICULTY.levels[DIFFICULTY.levels.indexOf(selected) - 1];
  if (!below) return '<span>Hier geht es los. Jede Stufe darüber spielt spürbar stärker.</span>';
  const dots = Array.from({length: 10}, (_, i) => `<i class="${i < selected.wins_of_ten ? 'won' : ''}"></i>`).join('');
  return `<div class="lv-dots" aria-hidden="true">${dots}</div>`
    + `<span>Gewinnt etwa ${selected.wins_of_ten} von 10 Partien gegen „${_escapeHtml(below.name)}“.</span>`;
}

// Hilfe beim Spielen (Lehrer-Modus): ein Satz je Auswahl. Wie lange der Lehrer rechnet, legt der Server fest.
const TEACHER_HELP = {
  0: 'Du spielst ohne Tipps.',
  1: 'Der Knopf „💡 Tipp“ oben markiert gute Züge auf dem Brett.',
  2: 'Der Knopf „💡 Tipp“ oben markiert gute Züge und zeigt, wie gut deine Chancen damit stehen.',
  3: 'Zusätzlich erfährst du nach jedem deiner Züge, wie gut er war, und am Ende gibt es eine Bilanz.',
};

function showTeacherHelp() {
  const level = Number(document.getElementById('ng-teacher-level').value);
  document.getElementById('ng-teacher-help').textContent = TEACHER_HELP[level]
    + (level === 0 ? '' : level === 3 ? ' Die Partie zählt nicht fürs Profil.' : ' Mit Tipp zählt die Partie nicht fürs Profil.');
}
