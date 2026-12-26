'use strict';

const PlatzDa = (() => {
  const left = i => i % 3 === 0;
  const middle = i => i % 3 === 1;
  const right = i => i % 3 === 2;
  const edge = i => !middle(i);
  const top = i => i < 3;
  const bottom = i => i >= 3;
  const rowOf = name => (i, seats) => top(i) === top(seats.indexOf(name));
  const otherRow = name => (i, seats) => !rowOf(name)(i, seats);
  const beside = (...names) => (i, seats) =>
    (!left(i) && names.includes(seats[i - 1])) || (!right(i) && names.includes(seats[i + 1]));
  const away = (...names) => (i, seats) => !beside(...names)(i, seats);
  const under = name => (i, seats) => bottom(i) && seats[i - 3] === name;
  const above = name => (i, seats) => top(i) && seats[i + 3] === name;
  const leftOf = name => (i, seats) => !right(i) && seats[i + 1] === name;
  const rightOf = name => (i, seats) => !left(i) && seats[i - 1] === name;
  const inColumn = name => (i, seats) => i % 3 === seats.indexOf(name) % 3;
  const hats = ['Stella', 'Leo'];

  // Jede Zeile enthält einen Namen, den Wortlaut und alle zugehörigen Bedingungen.
  const levels = [
    [
      ['Ida', 'Neben meiner Freundin Mia, bitte! Ich trage Parfüm.', beside('Mia')],
      ['Ben', 'Ich höre laut Musik und will in die Mitte.', middle],
      ['Lila', 'Bitte kein Parfüm neben mir!', away('Ida')],
      ['Mia', 'Ich möchte ans Fenster!', edge],
      ['Otto', 'Keine laute Musik neben mir!', away('Ben')],
      ['Tom', 'Unten am Fenster, bitte!', bottom, edge],
    ],
    [
      ['Rosa', 'Neben meinem Enkel Tom, bitte!', beside('Tom')],
      ['Tom', 'Oben am Fenster sehe ich am besten.', top, edge],
      ['Mia', 'Ich sitze gern ganz links.', left],
      ['Ben', 'Ich will direkt unter Tom sitzen.', under('Tom')],
      ['Ida', 'Am Fenster, aber nicht neben Rosa.', edge, away('Rosa')],
      ['Otto', 'Ich will neben die Kopfhörer!', beside('Ben')],
    ],
    [
      ['Stella', 'Ich bin ein Filmstar. Ich will nach links!', left],
      ['Mia', 'Ich will zwischen den beiden Promis sitzen!', beside('Stella'), beside('Leo')],
      ['Lila', 'Ich möchte direkt über Mia sitzen.', above('Mia')],
      ['Tom', 'Neben Lila, bitte!', beside('Lila')],
      ['Leo', 'Ich bin auch ein Star. Ich will ans Fenster.', edge],
      ['Rosa', 'Ich will direkt über den pinken Hut.', above('Stella')],
    ],
    [
      ['Otto', 'Mit Ben in einer Reihe, aber nicht neben ihm!', rowOf('Ben'), away('Ben')],
      ['Lila', 'Ich mag Hüte. Ein Hut soll neben mir sein!', beside(...hats)],
      ['Ben', 'Ich höre laut Musik und will ganz rechts sitzen.', right],
      ['Leo', 'Ich will neben die Kopfhörer.', beside('Ben')],
      ['Stella', 'Ich möchte direkt unter Leo sitzen.', under('Leo')],
      ['Ida', 'Ich will ganz links ans Fenster.', left],
    ],
    [
      ['Mia', 'Direkt links von der roten Kappe, bitte!', leftOf('Tom')],
      ['Ida', 'Ich trage Parfüm. Ich will neben Rosa sitzen.', beside('Rosa')],
      ['Tom', 'Über mir soll eine rote Brille sein.', under('Rosa')],
      ['Rosa', 'Ich will ganz rechts ans Fenster.', right],
      ['Ben', 'Ich höre laut Musik. Ich mag kein Parfüm neben mir.', away('Ida')],
      ['Stella', 'Bitte nicht neben Ben. Er ist zu laut!', away('Ben')],
    ],
    [
      ['Rosa', 'Links von mir soll direkt ein Hut sein.', rightOf('Leo')],
      ['Mia', 'Ich will in eine andere Reihe als Rosa.', otherRow('Rosa')],
      ['Leo', 'Ich will direkt über einer Brille sitzen.', above('Lila')],
      ['Lila', 'Am Fenster, aber nicht neben Ben!', edge, away('Ben')],
      ['Ben', 'Ich möchte unter Otto sitzen.', under('Otto')],
      ['Otto', 'Ich will nicht neben Leo sitzen.', away('Leo')],
    ],
    [
      ['Tom', 'Ich teile mein Popcorn mit Mia neben mir!', beside('Mia')],
      ['Mia', 'Unten am Rand, bitte.', bottom, edge],
      ['Stella', 'Als Filmstar will ich nach oben.', top],
      ['Ida', 'Zwischen den zwei Filmstars wäre toll!', beside('Stella'), beside('Leo')],
      ['Leo', 'Ich bin Filmstar und sitze gern links.', left],
      ['Otto', 'Direkt unter dem pinken Hut, bitte!', under('Stella')],
    ],
    [
      ['Lila', 'Keine Sonnenbrille direkt über mir!', (i, seats) => top(i) || !hats.includes(seats[i - 3])],
      ['Leo', 'In dieselbe Reihe wie Stella, bitte.', rowOf('Stella')],
      ['Mia', 'Ich will direkt unter Leo sitzen.', under('Leo')],
      ['Otto', 'Rechts neben der lila Frisur ist mein Platz.', rightOf('Lila')],
      ['Stella', 'Ich will ganz rechts sitzen.', right],
      ['Tom', 'Ich möchte direkt über Lila sitzen.', above('Lila')],
    ],
    [
      ['Rosa', 'Ich will neben der lila Frisur sitzen.', beside('Lila')],
      ['Ida', 'Ich trage Parfüm. Bitte direkt über Tom!', above('Tom')],
      ['Ben', 'Ich höre laut Musik. Neben Ida, bitte!', beside('Ida')],
      ['Lila', 'Bitte weder Musik noch Parfüm neben mir!', away('Ben', 'Ida')],
      ['Tom', 'Ganz links oder ganz rechts, bitte.', edge],
      ['Mia', 'Ich will direkt über Rosa sitzen.', above('Rosa')],
    ],
    [
      ['Otto', 'Neben dem Star mit dem pinken Hut!', beside('Stella')],
      ['Leo', 'Ich bin ein Star und will neben Ben sitzen.', beside('Ben')],
      ['Rosa', 'Am Rand, in Bens Spalte, bitte!', edge, inColumn('Ben')],
      ['Ben', 'Ich höre laut Musik und will nach oben.', top],
      ['Stella', 'Ich will direkt unter einer Sonnenbrille sitzen.', under('Leo')],
      ['Mia', 'Ganz links, aber nicht neben Ben!', left, away('Ben')],
    ],
    [
      ['Lila', 'Ich möchte genau unter der roten Kappe sitzen.', under('Tom')],
      ['Ida', 'Ich trage Parfüm. Ich will in Toms Reihe.', rowOf('Tom')],
      ['Rosa', 'Neben mir bitte eine Brille, kein Parfüm!', beside('Lila', 'Otto'), away('Ida')],
      ['Mia', 'In dieselbe Spalte wie Ida, aber ganz rechts.', inColumn('Ida'), right],
      ['Otto', 'Ich möchte nicht neben dem Parfüm sitzen!', away('Ida')],
      ['Tom', 'Ich möchte direkt links von Ida sitzen.', leftOf('Ida')],
    ],
    [
      ['Stella', 'Als Star mit Parfüm will ich in die Mitte!', middle],
      ['Otto', 'Ganz links, ohne Musik neben mir!', left, away('Ben')],
      ['Leo', 'Ich bin auch ein Star. Direkt unter Mia!', under('Mia')],
      ['Mia', 'Ich möchte neben einer Brille sitzen.', beside('Stella', 'Otto', 'Leo')],
      ['Ben', 'Ich höre laut Musik. Kein Parfüm neben mir!', away('Stella')],
      ['Tom', 'Zwischen Ben und einem Star, bitte!', beside('Ben'), beside(...hats)],
    ],
  ].map((rows, index) => ({
    cinema: index >= 6,
    guests: rows.map(([name, text, ...rules]) => ({ name, text, rules })),
  }));

  function unhappy(level, seats) {
    return level.guests.filter(({ name, rules }) => {
      const i = seats.indexOf(name);
      return i < 0 || !rules.every(rule => rule(i, seats));
    });
  }

  // Bei sechs Plätzen sind höchstens 720 vollständige Pläne zu prüfen.
  function solutions(level) {
    const result = [];
    function search(plan) {
      if (plan.length === level.guests.length) {
        if (!unhappy(level, plan).length) result.push(plan);
        return;
      }
      for (const { name } of level.guests) {
        if (!plan.includes(name)) search([...plan, name]);
      }
    }
    search([]);
    return result;
  }

  function move(seats, name, target) {
    const next = [...seats];
    const source = seats.indexOf(name);
    if (source !== -1) next[source] = target === -1 ? null : seats[target];
    if (target !== -1) next[target] = name;
    return next;
  }

  // Der Tipp erhält möglichst viele der bereits richtig gesetzten Personen.
  function hint(level, seats) {
    const score = plan => plan.filter((name, i) => name === seats[i]).length;
    const best = solutions(level).sort((a, b) => score(b) - score(a))[0];
    const i = best.findIndex((name, slot) => name !== seats[slot]);
    return i < 0 ? null : { name: best[i], target: i };
  }

  return { levels, unhappy, solutions, move, hint };
})();

if (typeof module !== 'undefined') module.exports = PlatzDa;
