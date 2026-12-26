'use strict';

const menu = document.querySelector('main');
const games = [...document.querySelectorAll('iframe')];
const menuTitle = document.title;
let current;

// Ein geöffnetes Spiel bleibt beim Wechsel mitsamt seiner laufenden Runde im Tab.
for (const frame of games) {
  frame.addEventListener('load', () => {
    const home = frame.contentDocument?.querySelector('a[target="_top"]');
    if (home) home.href = new URL('#spiele', location.href);
  });
}

function showGame() {
  const active = games.find(frame => '#' + frame.dataset.game === location.hash);
  menu.hidden = Boolean(active);
  document.title = active ? active.title + ' – Spielhalle' : menuTitle;
  for (const frame of games) frame.hidden = frame !== active;
  if (active) {
    if (!active.hasAttribute('src')) active.src = active.dataset.src;
    active.focus();
  } else if (current) {
    const link = menu.querySelector('[href="#' + current.dataset.game + '"]');
    link.querySelector('.start').textContent = 'Weiterspielen';
    link.focus({ preventScroll: true });
  }
  current = active;
}

window.addEventListener('hashchange', showGame);
showGame();
