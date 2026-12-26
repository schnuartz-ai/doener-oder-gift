"use strict";

// Each pair gives a reply and the explanation for that version of the case.
const easy = [
  {
    line: "Na, Chef! Einmal mit allem, wie immer. Die Soße ist heute was Besonderes!",
    question: "Was ist in der Soße?",
    evidence: "Du hast zugesehen. In die Schüssel kamen Joghurt, Kräuter und ein blaues Pulver.",
    honest: ["Joghurt, Kräuter und das blaue Gewürz. Mein Geheimrezept!", "Das blaue Pulver war kein Geheimnis. Alle drei Zutaten wurden genannt."],
    lie: ["Nur Joghurt und Kräuter. Sonst absolut nichts, versprochen!", "Das blaue Pulver wurde verschwiegen. Du hast es in der Schüssel gesehen."]
  },
  {
    line: "Hör mal, wie das knuspert! So muss ein Fladenbrot sein.",
    question: "Woher hast du das Brot?",
    evidence: "Das Brot kam aus dem Korb. Der Kontaktgrill ist seit Stunden kalt.",
    honest: ["Aus dem Korb vom Bäcker. Der hat es für mich gegrillt.", "Das Brot kam tatsächlich aus dem Korb. Gegrillt wurde es beim Bäcker."],
    lie: ["Ich hab’s gerade hier auf dem Grill geröstet.", "Der Grill ist seit Stunden kalt. Hier wurde gerade kein Brot geröstet."]
  },
  {
    line: "Heute gibt’s eine Extraportion Zwiebeln. Geht aufs Haus!",
    question: "Wer hat die geschnitten?",
    evidence: "Du hast die ganze Zeit zugesehen. Nur die Chefin mit dem grünen Hut war am Schneidebrett.",
    honest: ["Unsere Chefin. Den grünen Hut erkennt man schon von Weitem.", "Die Chefin mit dem grünen Hut stand tatsächlich am Brett."],
    lie: ["Mein Bruder. Er war heute als Einziger am Schneidebrett.", "Am Schneidebrett stand nur die Chefin mit dem grünen Hut."]
  },
  {
    line: "Dein Döner ist fertig. Und ich hab an deinen Extrawunsch gedacht!",
    question: "Was war mein Extrawunsch?",
    evidence: "Auf deinem Bon steht deutlich „Döner mit extra Sesam“.",
    honest: ["Doppelt Sesam aufs Brot. Richtig schön knusprig!", "Extra Sesam steht auch auf dem Bon."],
    lie: ["Bloß keinen Sesam, hast du gesagt. Ich hör doch zu!", "Auf deinem Bon stand extra Sesam. Die Antwort war das genaue Gegenteil."]
  },
  {
    line: "Hier, noch schön warm! Ich hab extra den kurzen Weg genommen.",
    question: "Wo stand der Teller?",
    evidence: "Als du reinkamst, war da nur ein Teller. Er stand direkt neben der Kasse.",
    honest: ["Gleich an der Kasse. Da, wo immer das Kleingeld liegt.", "Der einzige Teller stand direkt an der Kasse."],
    lie: ["Hinten am Kühlschrank. Bei der Kasse stand heute gar nichts.", "Du hast den einzigen Teller direkt neben der Kasse gesehen."]
  },
  {
    line: "Die Kräuter sind heute besonders gut. Riechst du das?",
    question: "Wo wachsen die?",
    evidence: "Du hast gesehen, wie jemand die Kräuter aus dem einzigen Topf am Fenster gepflückt hat.",
    honest: ["Hier am Fenster, in dem kleinen Topf. Viel Sonne!", "Die Kräuter wurden wirklich am Fenster gepflückt."],
    lie: ["Die kamen alle vom Markt. Hier haben wir gar keine Pflanzen.", "Am Fenster steht ein Kräutertopf. Du hast sogar die Ernte gesehen."]
  }
];

const medium = [
  {
    line: "Deine Bestellung! Den Bon hab ich schon weggeworfen.",
    question: "Welche Nummer hatte mein Bon?",
    evidence: "Vor dir war Nummer 17 dran. Die Bons sind fortlaufend und niemand hat vorgedrängelt.",
    honest: ["Die 18. Meine Glückszahl!", "Nach der 17 kam dein Bon mit der 18."],
    lie: ["Nummer 19, direkt nach der 17.", "Zwischen 17 und 19 fehlt die 18. Genau das war deine Nummer."]
  },
  {
    line: "Die Haussoße ist der Hit. Die Flaschen sehen fast gleich aus.",
    question: "Welche Flasche war’s?",
    evidence: "Die rote Flasche steht links, die weiße rechts. Benutzt wurde die rechte.",
    honest: ["Die weiße. Aus der roten kommt nur die scharfe Soße.", "Rechts stand die weiße Flasche. Die Aussage stimmt."],
    lie: ["Nur die rote. Die weiße habe ich heute noch gar nicht angefasst.", "Benutzt wurde die rechte Flasche. Die war weiß."]
  },
  {
    line: "Das war gerade das letzte Brot aus der neuen Lieferung!",
    question: "Wie viele Brote waren drin?",
    evidence: "Zwei volle Tüten wurden geliefert. In jeder Tüte lagen vier Brote.",
    honest: ["Acht Stück. Und jetzt ist schon wieder alles weg!", "Zwei Tüten mit je vier Broten ergeben acht Stück."],
    lie: ["Sechs Stück. Diesmal war die Lieferung echt klein.", "Es waren zweimal vier Brote, also acht. Sechs können es nicht gewesen sein."]
  },
  {
    line: "Heute gibt’s zu jedem Döner ein Getränk. Deins steht schon bereit!",
    question: "Welche Dose ist meine?",
    evidence: "Dein Name steht auf der mittleren Dose. Von links stehen dort Cola, Limo und Eistee.",
    honest: ["Die Limo. Die hab ich gerade mit deinem Namen beschriftet.", "In der Mitte steht die Limo mit deinem Namen."],
    lie: ["Der Eistee. Die Dose mit deinem Namen drauf!", "Auf der mittleren Dose steht dein Name. Das ist die Limo."]
  },
  {
    line: "Bei uns bekommt jede Schicht eine eigene Soßenschüssel.",
    question: "Welche Schicht ist dran?",
    evidence: "Am Aushang steht „Ab 18 Uhr Spätschicht“. Die Uhr über der Tür zeigt halb sieben am Abend.",
    honest: ["Die Spätschicht. Wir sind seit einer halben Stunde hier.", "Halb sieben am Abend ist 18.30 Uhr. Die Spätschicht läuft seit 30 Minuten."],
    lie: ["Die Frühschicht. Die Spätschicht kommt erst in einer halben Stunde.", "Um halb sieben abends hat die Spätschicht schon vor 30 Minuten angefangen."]
  },
  {
    line: "Einen Döner für dich! Die anderen beiden sind schon abgeholt.",
    question: "Welcher war meiner?",
    evidence: "Die drei Döner wurden der Reihe nach belegt. Deiner war nach dem ersten, aber vor dem letzten dran.",
    honest: ["Der zweite. Danach hab ich nur noch einen gemacht.", "Zwischen dem ersten und dem dritten war dein Döner der zweite."],
    lie: ["Der dritte. Nach deinem hab ich keinen mehr gemacht.", "Du warst vor der letzten Bestellung dran. Deiner war der zweite."]
  }
];

const tricky = [
  {
    line: "Dein Döner ist pünktlich fertig. Heute läuft’s wie am Schnürchen!",
    question: "Wann hab ich bestellt?",
    evidence: "Es ist fünf nach acht am Abend. Seit deiner Bestellung sind genau zwölf Minuten vergangen.",
    honest: ["Um 19.53 Uhr. Kurz bevor hier der Ansturm losging.", "Fünf Minuten vor 20.05 Uhr ist es 20 Uhr. Sieben Minuten davor ist es 19.53 Uhr."],
    lie: ["Um 19.57 Uhr. Das weiß ich noch ganz genau.", "Von 19.57 bis 20.05 Uhr sind es nur acht Minuten. Du hast um 19.53 Uhr bestellt."]
  },
  {
    line: "Wir wechseln jeden Tag die Haussoße. Heute ist meine liebste dran.",
    question: "Welche Soße ist heute dran?",
    evidence: "Jeden Tag wechselt die Soße zwischen Minze und Knoblauch. Vorgestern gab es Minze.",
    honest: ["Minze. Gestern hatten wir Knoblauch.", "Vorgestern Minze, gestern Knoblauch, heute wieder Minze."],
    lie: ["Knoblauch. Gestern war Minze dran.", "Vorgestern war Minze dran. Nach zwei Wechseln ist es wieder Minze."]
  },
  {
    line: "Wir arbeiten jetzt mit Farbcodes. Da kann gar nichts mehr schiefgehen!",
    question: "Was ist mein Farbcode?",
    evidence: "Bons wiederholen sich in der Folge Rot, Blau, Gelb. Der erste war rot. Du hast Bon Nummer acht.",
    honest: ["Blau. Wie beim zweiten Bon.", "Die Nummern 2, 5 und 8 sind blau."],
    lie: ["Gelb. Genau wie bei Nummer sechs.", "Die gelben Bons sind 3, 6 und 9. Deine 8 ist blau."]
  },
  {
    line: "Du bist mein letzter Gast für heute. Das muss gefeiert werden!",
    question: "Wie viel Wechselgeld bekomme ich?",
    evidence: "Der Döner kostet 7 Euro, der Rabatt beträgt 2 Euro. Du zahlst mit einem Zehner.",
    honest: ["Einen Fünfer. Danke für deinen Besuch!", "Nach Rabatt kostet der Döner 5 Euro. Du bekommst 5 Euro zurück."],
    lie: ["Drei Euro. Den Rabatt hab ich schon abgezogen.", "Drei Euro gäbe es ohne Rabatt. Mit Rabatt sind es fünf."]
  },
  {
    line: "Der neue Lieferdienst hat heute zum ersten Mal die Soße gebracht.",
    question: "Wer hat geliefert?",
    evidence: "Kim kam vor Mo. Lou kam nach Mo. Nur die letzte Person hatte eine Kiste mit Soße dabei.",
    honest: ["Lou hat die Soße gebracht. Kim hatte nur Gemüse dabei.", "Die Reihenfolge war Kim, Mo, Lou. Lou brachte also die Soße."],
    lie: ["Mo hat sie gebracht. Danach kam niemand mehr.", "Lou kam nach Mo und brachte als letzte Person die Soße."]
  }
];

const vendors = ["Kemal", "Mira", "Bruno", "Leyla", "Sam", "Jule"];
const goal = 7;

function shuffled(list) {
  const copy = list.slice();
  for (let i = copy.length - 1; i > 0; i--) {
    const j = Math.floor(Math.random() * (i + 1));
    [copy[i], copy[j]] = [copy[j], copy[i]];
  }
  return copy;
}

function newGame(firstVisit = false) {
  const start = firstVisit ? [easy[0], ...shuffled(easy.slice(1)).slice(0, 2)] : shuffled(easy).slice(0, 3);
  const cases = [...start, ...shuffled(medium).slice(0, 4), ...shuffled(tricky).slice(0, 3)];
  const faces = vendors.map((_, i) => i);
  const order = firstVisit ? [0, ...shuffled(faces.slice(1))] : shuffled(faces);
  const rest = shuffled(faces.filter(id => id !== order.at(-1)));
  order.push(...rest);

  // Four to six lies make both blindly accepting and blindly declining losing strategies.
  const lies = 4 + Math.floor(Math.random() * 3);
  const poisoned = shuffled(cases.map((_, i) => i < lies));
  const rounds = cases.map((item, i) => {
    const [answer, reason] = poisoned[i] ? item.lie : item.honest;
    return { ...item, answer, reason, poisoned: poisoned[i], face: order[i] };
  });
  return { rounds, index: 0, lives: 3, points: 0, outcome: null };
}

function decide(game, eat) {
  if (game.outcome) return;
  const { poisoned, reason } = game.rounds[game.index];
  const correct = eat !== poisoned;
  if (correct) game.points++;
  if (poisoned && eat) game.lives--;
  const over = game.lives === 0 || game.index === game.rounds.length - 1;
  const won = over && game.lives > 0 && game.points >= goal;
  game.outcome = { poisoned, correct, reason, over, won };
}

function nextRound(game) {
  if (!game.outcome || game.outcome.over) return;
  game.index++;
  game.outcome = null;
}
