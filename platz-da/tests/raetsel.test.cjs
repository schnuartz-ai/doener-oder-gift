const { test } = require('node:test');
const assert = require('node:assert/strict');
const { levels, unhappy, solutions, move, hint } = require('../raetsel.js');

const plans = [
  'Mia Ida Otto Lila Ben Tom',
  'Mia Rosa Tom Ida Otto Ben',
  'Rosa Lila Tom Stella Mia Leo',
  'Otto Leo Ben Ida Stella Lila',
  'Stella Ida Rosa Ben Mia Tom',
  'Leo Rosa Otto Lila Mia Ben',
  'Leo Ida Stella Mia Tom Otto',
  'Leo Tom Stella Mia Lila Otto',
  'Ida Ben Mia Tom Lila Rosa',
  'Mia Leo Ben Otto Stella Rosa',
  'Otto Tom Ida Rosa Lila Mia',
  'Otto Stella Mia Ben Tom Leo',
].map(line => line.split(' '));

test('Jedes Level hat sechs verschiedene Personen und mindestens eine Lösung', () => {
  assert.equal(levels.length, plans.length);
  levels.forEach((level, i) => {
    const names = level.guests.map(person => person.name);
    assert.equal(new Set(names).size, 6);
    assert.deepEqual([...names].sort(), [...plans[i]].sort());
    assert.deepEqual(unhappy(level, plans[i]), []);
    assert.equal(solutions(level).length, [4,1,1,1,1,1,1,1,2,1,1,1][i]);
  });
});

test('Direkte Nachbarn zählen nur innerhalb einer Reihe', () => {
  const plan = ['Otto', 'Lila', 'Ida', 'Mia', 'Ben', 'Tom'];
  assert.deepEqual(unhappy(levels[0], plan).map(person => person.name), ['Ida', 'Lila']);
  const noisy = ['Mia', 'Ida', 'Lila', 'Otto', 'Ben', 'Tom'];
  assert.deepEqual(unhappy(levels[0], noisy).map(person => person.name), ['Lila', 'Otto']);
});

test('Beide Stars müssen neben dem Fan sitzen', () => {
  const bad = ['Rosa', 'Leo', 'Tom', 'Stella', 'Mia', 'Lila'];
  assert.ok(unhappy(levels[2], bad).some(person => person.name === 'Mia'));
});

test('Tauschen, Verdrängen und Zurückholen verändern die Ausgangslage nicht', () => {
  const plan = ['Leo', 'Tom', 'Mia', null, null, null];
  assert.deepEqual(move(plan, 'Leo', 2), ['Mia', 'Tom', 'Leo', null, null, null]);
  assert.deepEqual(move(plan, 'Ben', 1), ['Leo', 'Ben', 'Mia', null, null, null]);
  assert.deepEqual(move(plan, 'Tom', -1), ['Leo', null, 'Mia', null, null, null]);
  assert.deepEqual(move(plan, 'Tom', 1), plan);
  assert.deepEqual(move(plan, 'Mia', 5), ['Leo', 'Tom', null, null, null, 'Mia']);
});

test('Tipps führen von leeren und falsch besetzten Plätzen zur Lösung', () => {
  for (const level of levels) {
    const names = level.guests.map(person => person.name);
    for (let plan of [Array(6).fill(null), names, [...names].reverse()]) {
      for (let step = 0; step < 6; step++) {
        const tip = hint(level, plan);
        if (!tip) break;
        plan = move(plan, tip.name, tip.target);
      }
      assert.deepEqual(unhappy(level, plan), []);
      assert.equal(hint(level, plan), null);
    }
  }
});
