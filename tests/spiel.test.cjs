// Run with: node --test tests/spiel.test.cjs
const { test } = require("node:test");
const assert = require("node:assert/strict");
const { readFileSync } = require("node:fs");
const { join } = require("node:path");
const { runInNewContext } = require("node:vm");

// Use the very same classic script as index.html without bringing in a DOM.
const script = readFileSync(join(__dirname, "../faelle.js"), "utf8");
const { newGame, decide, nextRound, vendors } = runInNewContext(
  script + "\n({ newGame, decide, nextRound, vendors })"
);

test("Zehn verschiedene Fälle, mindestens vier Fallen und kein Gesicht zweimal in Folge", () => {
  for (let i = 0; i < 100; i++) {
    const { rounds } = newGame(i === 0);
    assert.equal(rounds.length, 10);
    assert.equal(new Set(rounds.map(r => r.line)).size, 10);
    assert.equal(new Set(rounds.map(r => r.face)).size, vendors.length);
    const count = rounds.filter(r => r.poisoned).length;
    assert.ok(count >= 4 && count <= 6);
    for (const [index, round] of rounds.entries()) {
      assert.notEqual(round.face, rounds[index - 1]?.face);
      assert.ok(round.question && round.evidence && round.answer && round.reason);
      assert.equal(round.answer, (round.poisoned ? round.lie : round.honest)[0]);
    }
  }
});

test("Jeder gegessene vergiftete Döner kostet genau ein Leben, der dritte beendet das Spiel", () => {
  const game = newGame();
  for (let i = 0; i < 3; i++) {
    game.rounds[i].poisoned = true;
    decide(game, true);
    decide(game, true);
    assert.equal(game.lives, 2 - i);
    assert.equal(game.outcome.over, i === 2);
    assert.equal(game.outcome.won, false);
    nextRound(game);
  }
  assert.equal(game.index, 2);
  assert.equal(game.points, 0);
});

function play(strategy) {
  const game = newGame();
  for (const round of game.rounds) {
    decide(game, strategy(round, game));
    if (game.outcome.over) return game;
    nextRound(game);
  }
  assert.fail("Partie ohne Ende");
}

test("Essen und Ablehnen werden beide belohnt, wenn sie richtig sind", () => {
  const game = play(round => !round.poisoned);
  assert.equal(game.points, 10);
  assert.equal(game.lives, 3);
  assert.equal(game.outcome.won, true);
});

test("Immer ablehnen spart Herzen, reicht aber nicht zum Sieg", () => {
  const game = play(() => false);
  assert.equal(game.lives, 3);
  assert.equal(game.outcome.won, false);
});

test("Sieben Sterne reichen mit mindestens einem Herz, sechs nicht", () => {
  for (const target of [6, 7]) {
    let skips = 10 - target;
    const game = play(round => !round.poisoned && skips-- <= 0);
    assert.equal(game.points, target);
    assert.equal(game.outcome.won, target === 7);
  }
});

test("Bei sieben Sternen hat der Verlust des letzten Herzens Vorrang", () => {
  const run = newGame();
  run.rounds.forEach((round, i) => { round.poisoned = i >= 6; });
  for (let i = 0; i < 10; i++) {
    decide(run, i !== 6);
    nextRound(run);
  }
  assert.equal(run.points, 7);
  assert.equal(run.lives, 0);
  assert.equal(run.outcome.won, false);
});
