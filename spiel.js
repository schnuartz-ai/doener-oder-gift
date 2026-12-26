"use strict";

const $ = selector => document.querySelector(selector);
const gameView = $(".game");
const guide = $("#guide");
const result = $("#result");
const reducedMotion = matchMedia("(prefers-reduced-motion: reduce)");

let game = newGame(true);
let asked = false;
let showAnswer = false;
let audio;
let soundOn = true;
try {
  soundOn = localStorage.getItem("doener.ton") !== "aus";
} catch { /* Local files may lack storage permission. */ }

// Short, synthesized arcade sound effects. No playback before user input.
function playEffect(effect) {
  if (!soundOn || !window.AudioContext) return;
  const [start, end, duration] = {
    click: [300, 490, .05],
    ask: [350, 820, .12],
    star: [630, 1380, .23],
    miss: [350, 160, .21],
    hurt: [220, 45, .45]
  }[effect];
  try {
    audio ??= new AudioContext();
    if (audio.state === "suspended") audio.resume().catch(() => {});
    const time = audio.currentTime;
    const oscillator = audio.createOscillator();
    const envelope = audio.createGain();
    oscillator.type = effect === "hurt" ? "sawtooth" : "square";
    oscillator.frequency.setValueAtTime(start, time);
    oscillator.frequency.exponentialRampToValueAtTime(end, time + duration);
    envelope.gain.setValueAtTime(.034, time);
    envelope.gain.exponentialRampToValueAtTime(.0001, time + duration);
    oscillator.connect(envelope).connect(audio.destination);
    oscillator.start(time);
    oscillator.stop(time + duration);
  } catch { /* Sound is optional. */ }
}

function renderSound() {
  $("#audio").setAttribute("aria-pressed", String(soundOn));
  $("#audio").title = soundOn ? "Ton ausschalten" : "Ton einschalten";
  $("#audio use").setAttribute("href", soundOn ? "#sound" : "#mute");
}

function renderStats() {
  $("#round").textContent = game.index + 1;
  $("#points").textContent = game.points;
  $(".hearts").setAttribute("aria-label", game.lives + " von 3 Leben");
  document.querySelectorAll(".hearts svg").forEach((heart, i) => {
    heart.classList.toggle("empty", i >= game.lives);
  });
}

function pop(selector) {
  if (reducedMotion.matches) return;
  $(selector).animate([
    { translate: "0 8px", opacity: .4 },
    { translate: "0 -3px", opacity: 1, offset: .7 },
    { translate: "0 0", opacity: 1 }
  ], { duration: 205, easing: "steps(6)" });
}

function renderSpeech() {
  const round = game.rounds[game.index];
  $("#name").textContent = vendors[round.face];
  $("#line").textContent = showAnswer ? round.answer : round.line;
  $("#question").textContent = showAnswer ? round.question : "";
  $(".clue").hidden = !asked;
  $("#evidence").textContent = asked ? round.evidence : "";
  $("#ask span").textContent = showAnswer ? "Zurück" : asked ? "Antwort" : "Nachfragen";
  $("#ask").setAttribute("aria-expanded", String(showAnswer));
  gameView.classList.toggle("investigating", asked);
  pop(".speech");
}

function renderRound() {
  asked = showAnswer = false;
  const { face } = game.rounds[game.index];
  $(".vendor").style.backgroundPosition = (face % 3) * 50 + "% " + Math.floor(face / 3) * 100 + "%";
  renderStats();
  renderSpeech();
  pop(".vendor");
  pop(".food");
}

function ask() {
  if (game.outcome || guide.open) return;
  if (!asked) pop(".clue");
  asked = true;
  showAnswer = !showAnswer;
  renderSpeech();
  playEffect(showAnswer ? "ask" : "click");
}

function showSummary(won) {
  $(".summary h3").textContent = won ? "Gewonnen!" : "Spiel vorbei";
  $(".summary p").textContent = game.lives === 0
    ? "Du hast dein letztes Herz verloren. Du hattest " + game.points + (game.points === 1 ? " Stern." : " Sterne.")
    : game.points + " von 10 Sternen. " + (won ? "Du hast den Imbiss überlebt!" : "Zum Sieg brauchst du 7 Sterne.");
  $(".stars").replaceChildren(...game.rounds.map((_, i) => {
    const star = $(".score svg").cloneNode(true);
    if (i >= game.points) star.classList.add("empty");
    else star.style.animationDelay = i * 55 + "ms";
    return star;
  }));
}

function choose(eat) {
  if (game.outcome || guide.open) return;
  decide(game, eat);
  renderStats();
  const { correct, poisoned, reason, over, won } = game.outcome;
  const hurt = poisoned && !correct;
  let title;
  if (correct) title = poisoned ? "Gift erkannt!" : "Guten Appetit!";
  else title = poisoned ? "Vergiftet!" : "Der war gut!";
  $("#verdict").textContent = title;
  result.classList.toggle("danger", hurt);
  $("#missed").hidden = asked;
  if (!asked) {
    const { question, answer, face } = game.rounds[game.index];
    $("#missed-question").textContent = question;
    $("#missed-reply").textContent = "„" + answer + "“ – " + vendors[face];
  }
  $("#reason").textContent = reason;
  $(".reward use").setAttribute("href", hurt ? "#heart" : "#star");
  $(".reward span").textContent = hurt ? "−1 Leben" : correct ? "+1 Stern" : "Kein Stern";
  $(".reward").classList.toggle("hurt", hurt);
  $(".summary").hidden = !over;
  if (over) showSummary(won);
  $("#next span").textContent = over ? "Nochmal spielen" : "Nächste Runde";
  playEffect(hurt ? "hurt" : correct ? "star" : "miss");
  result.showModal();
  result.scrollTop = 0;
  pop("#result .modal");
}

function advance() {
  if (!game.outcome) return;
  if (game.outcome.over) game = newGame();
  else nextRound(game);
  result.close();
  renderRound();
  playEffect("click");
  $("#ask").focus({ preventScroll: true });
}

$("#accept").addEventListener("click", () => choose(true));
$("#decline").addEventListener("click", () => choose(false));
for (const el of document.querySelectorAll("#ask, .speech, .vendor, .food")) {
  el.addEventListener("click", ask);
}
$("#next").addEventListener("click", advance);
// The verdict must stay committed even when the dialog is dismissed with Escape.
result.addEventListener("cancel", event => {
  event.preventDefault();
  advance();
});
$("#rules").addEventListener("click", () => {
  playEffect("click");
  guide.showModal();
});
$("#resume").addEventListener("click", () => guide.close());
$(".close").addEventListener("click", () => guide.close());
guide.addEventListener("click", event => {
  if (event.target === guide) guide.close();
});
$("#audio").addEventListener("click", () => {
  soundOn = !soundOn;
  renderSound();
  playEffect("click");
  try {
    localStorage.setItem("doener.ton", soundOn ? "an" : "aus");
  } catch { /* Keep the setting for this session. */ }
});

renderSound();
renderRound();
