# Döner oder Gift?

Ein browserbasiertes Pixel-Art-Spiel über Vertrauen, verdächtige Zutaten und
die wichtigste Frage am Imbiss.

**[▶ Jetzt Döner testen](https://schnuartz-ai.github.io/doener-oder-gift/)**

## Das Spiel

Du kaufst zehn Döner. Frage nach und vergleiche die Aussage mit deiner
Beobachtung. Ein Widerspruch kann dein Bauchgefühl bestätigen. Bei einer
Fehlentscheidung bekommst du keinen Stern. Nur ein gegessener vergifteter
Döner kostet ein Herz. Nach dem dritten verlorenen Herz endet die Partie.
Mit mindestens sieben Sternen und mindestens einem Herz gewinnst du.

Die zehn Fälle werden für jede Partie neu gewählt und gemischt. Sechs Figuren
geben wechselnde Antworten. Im Spiel werden alle Hinweise und Fälle direkt
mitgeliefert, darum gibt es keinen Server und keinen KI-API-Schlüssel.

## Lokal spielen

Öffne `index.html` in einem aktuellen Browser. Das Spiel funktioniert offline.
Der Ton kann direkt im Spiel stummgeschaltet werden.

## Spielregeln testen

```powershell
node --test tests/spiel.test.cjs
```

## Projektdateien

- `index.html` enthält die Spieloberfläche.
- `spiel.css` enthält Layout und Pixel-Art-Styling.
- `faelle.js` enthält die Dialoge und Rundenlogik.
- `spiel.js` verwaltet Spielstand, Sound und Benutzeraktionen.
- `bilder/Grafiken.md` dokumentiert die lokal gespeicherten Spielgrafiken.
- `schriften/` enthält die lokal gespeicherten Pixel-Schriften und deren OFL-Lizenzen.
