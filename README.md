# Spielhalle

**[▶ Spielhalle öffnen](https://schnuartz-ai.github.io/doener-oder-gift/)**

Drei Spiele für Handy und PC. Das Gamepad oben links führt bei den beiden lokalen Spielen zurück zur Auswahl.
Beim Wechsel im selben Tab bleiben die Partien bis zum Neuladen geöffnet.

## [Rainbow Rush 3D](https://games.iris.to/npub1hcrkhzfjpm75mw039at8k4ufmqy4samrtjh6m5krvxldvh46xflqcd294r/rainbow-rush)

Der 3D-Parcours mit zwölf Welten öffnet sich auf Iris Games. Spiele solo,
abwechselnd an einem Gerät oder im **Online-Multiplayer für 2 bis 5 Personen**.

1. Wähle „Multiplayer“, eine Figur, die Welt und die Teamgröße.
2. Klicke auf „Online spielen“. Mit „Open“ erscheint die Runde unter „Open sessions“.
   Mit „Invite link“ können alle mit dem Einladungslink beitreten.
3. Klicke auf „Host online“ und lass den Tab während der Runde geöffnet.

Am Handy läufst du mit dem Stick und springst rechts. Am PC funktionieren WASD,
Leertaste und Shift. Mit B öffnest du die Bestenliste. Mehr zu den Teamaufgaben,
Früchten und Flugtränken steht in der [Spielanleitung](rainbow-rush/README.md).

## [Platz da!](https://schnuartz-ai.github.io/doener-oder-gift/#platz-da)

Finde in zwölf Rätseln die richtige Sitzordnung für den Bus und das Kino.
Ziehe die Köpfe auf die Sitze oder tippe erst einen Kopf und dann einen Sitz an.
In der [Anleitung](platz-da/README.md) findest du Spielregeln und Hinweise zur Offline-Datei.

## [Döner oder Gift?](https://schnuartz-ai.github.io/doener-oder-gift/#doener)

Du kaufst zehn Döner. Frage nach und vergleiche die Aussage mit deiner
Beobachtung. Ein Widerspruch kann dein Bauchgefühl bestätigen. Bei einer
Fehlentscheidung bekommst du keinen Stern. Nur ein gegessener vergifteter
Döner kostet ein Herz. Nach dem dritten verlorenen Herz endet die Partie.
Mit mindestens sieben Sternen und mindestens einem Herz gewinnst du.

Die zehn Fälle werden für jede Partie neu gewählt und gemischt. Sechs Figuren
geben wechselnde Antworten. Im Spiel werden alle Hinweise und Fälle direkt
mitgeliefert, darum gibt es keinen Server und keinen KI-API-Schlüssel.

## Lokal spielen

Öffne `index.html` in einem aktuellen Browser. Für die beiden lokalen Spiele sind alle Bilder,
Schriften und Sounds lokal vorhanden. Rainbow Rush 3D braucht eine Internetverbindung. Zum Testen mit denselben Pfaden wie auf
GitHub Pages kannst du einen lokalen Webserver starten.

```powershell
python -m http.server 8000 --bind 127.0.0.1
```

Öffne anschließend [die lokale Spielhalle](http://127.0.0.1:8000/).

## Spielregeln testen

```powershell
node --test tests/spiel.test.cjs platz-da/tests/raetsel.test.cjs
```

## Projektdateien

- `index.html`, `spielhalle.css` und `spielhalle.js` bilden die Spielauswahl.
- `platz-da/` enthält das Sitzrätsel mit allen zugehörigen Dateien.
- `doener.html` und `spiel.css` enthalten die Spieloberfläche des Imbisses.
- `faelle.js` enthält die Dialoge und Rundenlogik.
- `spiel.js` verwaltet Spielstand, Sound und Benutzeraktionen.
- `bilder/Grafiken.md` dokumentiert die lokal gespeicherten Spielgrafiken.
- `schriften/` enthält die lokal gespeicherten Pixel-Schriften und deren OFL-Lizenzen.
