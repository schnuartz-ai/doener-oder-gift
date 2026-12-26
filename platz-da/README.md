# Platz da!

Öffne [index.html](index.html) im Browser. Das Spiel funktioniert offline auf dem Handy und am PC.

## Spielregeln

Sechs Personen möchten im Bus oder im Kino sitzen. Ziehe einen Kopf auf einen Sitz oder tippe nacheinander auf Kopf und Sitz. Mit der Tastatur wählst du die beiden mit Tab und Enter aus.

- Nachbarn sitzen direkt links oder rechts in derselben Reihe. Fensterplätze im Bus und Randplätze im Kino sind die beiden äußeren Sitze jeder Reihe.
- Ziehe einen sitzenden Kopf auf einen besetzten Platz, um die beiden Personen zu tauschen. Ein neuer Gast schickt die Person auf dem Platz zurück. Zweimaliges Antippen eines sitzenden Kopfes holt ihn ebenfalls zurück.
- **Prüfen** verrät, wie viele Personen zufrieden sind. Jede passende Anordnung zählt. Die Glühbirne zeigt auf Wunsch einen einzelnen passenden Platz.
- Über **Level** erreichst du alle sechs Busfahrten und sechs Kinovorstellungen. Dein Browser merkt sich das zuletzt geöffnete Level, abgeschlossene Rätsel und die Toneinstellung, sofern er lokalen Speicher erlaubt.

## Einzeldatei zum Mitnehmen

Dieser Befehl erzeugt im Spielordner eine eigenständige HTML-Datei mit den Grafiken, Schriften und Lizenzen. Eine bestehende Zieldatei bleibt geschützt. Ein alternativer Dateipfad ist als Argument möglich.

```powershell
node offline.cjs
```

## Entwicklung

- `raetsel.js` enthält die Wünsche, die Platzregeln und die Suche nach gültigen Sitzordnungen.
- `spiel.js` verwaltet Bedienung, Dialoge und Spielstand.
- `spiel.css` enthält die Layouts für Hoch- und Querformat.
- [Grafiken.md](bilder/Grafiken.md) dokumentiert die drei erzeugten Bilder und ihre Prompts.
- [Lilita One](schriften/Lilita-OFL.txt) und [Nunito](schriften/Nunito-OFL.txt) werden als lokale WOFF2-Dateien von Fontsource mitgeliefert.

Die Regeltests laufen mit Node.js ohne zusätzliche Pakete.

```powershell
node --test tests/raetsel.test.cjs
```
