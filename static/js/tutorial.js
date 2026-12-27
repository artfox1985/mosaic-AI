// Erklaervideo: Knopf in der Kopfleiste und einmalige Frage beim ersten Start.
// Ohne Videodatei (/tutorial.mp4 antwortet 404) bleibt beides unsichtbar.
const TUTORIAL_ASKED_KEY = 'mosaic-tutorial-asked';

function tutorialOverlay(content, maxWidth) {
  closeTutorial();
  const overlay = document.createElement('div');
  overlay.className = 'overlay';
  overlay.id = 'tutorial-overlay';
  overlay.style.cssText = 'z-index:2000;background:rgba(0,0,0,.45)';
  overlay.innerHTML = `<div class="modal" role="dialog" aria-modal="true" aria-label="Erklärvideo"
    style="width:94vw;max-width:${maxWidth};max-height:96vh;overflow-y:auto">${content}</div>`;
  document.body.appendChild(overlay);
  return overlay;
}

function closeTutorial() {
  const overlay = document.getElementById('tutorial-overlay');
  if (!overlay) return;
  const video = overlay.querySelector('video');
  if (video) video.pause();
  overlay.remove();
}

function openTutorial() {
  tutorialOverlay(`<h3>🎬 Erklärvideo</h3>
    <video src="/tutorial.mp4" controls autoplay playsinline
      style="display:block;width:100%;max-height:76vh;background:#000;border-radius:6px"></video>
    <button class="cancel-btn" onclick="closeTutorial()">Schließen</button>`, '1100px');
}

function askForTutorial() {
  const overlay = tutorialOverlay(`<h3>👋 Willkommen bei Mosaic-AI</h3>
    <p style="font-size:13px;line-height:1.5;margin:8px 0 14px">Neu hier? Im Tutorial-Spiel lernst du die Regeln direkt
      beim Spielen, Schritt für Schritt. Das Erklärvideo zeigt dir die Oberfläche und die Regeln zum Ansehen.
      Beides findest du später jederzeit wieder.</p>
    <button class="confirm" onclick="closeTutorial();startGuidedGame()">🎓 Tutorial-Spiel starten</button>
    <button class="cancel-btn" onclick="openTutorial()">🎬 Video ansehen</button>
    <button class="cancel-btn" onclick="closeTutorial()">Nein, gleich spielen</button>`, '380px');
  overlay.querySelector('.confirm').focus();
}

document.addEventListener('keydown', e => { if (e.key === 'Escape') closeTutorial(); });

(async function initTutorial() {
  const found = await fetch('/tutorial.mp4', {method: 'HEAD'}).then(r => r.ok).catch(() => false);
  if (!found) return;
  document.getElementById('tutorial-btn').style.display = '';
  let asked = true;   // ohne Speicher lieber gar nicht fragen als bei jedem Laden
  try {
    asked = localStorage.getItem(TUTORIAL_ASKED_KEY) !== null;
    localStorage.setItem(TUTORIAL_ASKED_KEY, '1');
  } catch (e) { /* Speicher gesperrt */ }
  if (!asked) askForTutorial();
})();
