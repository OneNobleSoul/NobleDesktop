# Werkzeuge

## Schnellsuche

`Strg+Alt+Leertaste` öffnet sie. Sie findet Programme, Dateien, Looks, Arbeitsbereiche, Textbausteine und
Befehle, und sie rechnet.

| Taste | Wirkung bei einer Datei |
| --- | --- |
| `Enter` | öffnen |
| `Strg+Enter` | im Ordner zeigen |
| `Strg+P` | Pfad kopieren |
| `Strg+S` | in die Ablage legen |

Mit `Tab` wechselst du zwischen Ordnern, Bildern, Musik und so weiter. Gelesen werden nur Name, Größe und
Datum. Welche Ordner dazugehören, steht unter **Einstellungen > Suche**. Einen Look, der nicht gefällt,
nimmt `Strg+Z` gleich wieder zurück.

## Bildschirmfoto

1. `Strg+Alt+P` drücken.
2. Einen Rahmen ziehen. `A` nimmt den ganzen Bildschirm, `Esc` bricht ab.
3. Das Bild öffnet sich in einem eigenen Fenster. Dort bearbeitest, kopierst oder speicherst du es.

Es geht auch über das Symbol neben der Uhr, die Schnellsuche und **Aufnahme und Ablage > Foto**.

| Werkzeug | Taste |
| --- | --- |
| Zuschneiden | `C` |
| Pfeil | `A` |
| Linie | `L` |
| Rahmen | `R` |
| Text | `T` |
| Markieren | `M` |
| Schwärzen | `B` |
| Verpixeln | `P` |

| Taste | Wirkung |
| --- | --- |
| `Strg+C` | kopieren |
| `Strg+S` | speichern |
| `Strg+Z` und `Strg+Y` | rückgängig und wiederholen |
| `Strg+Mausrad` | vergrößern und verkleinern |
| `Strg+0` und `Strg+1` | einpassen und 100 % |

- Gespeichert wird nur, wenn du es sagst, als PNG in `Bilder\NobleDesktop`. Den Ordner änderst du auf der Seite.
- Ein kopiertes Bild steht in keinem Verlauf, auch nicht in dem von Windows.
- **Ungespeicherte Bilder liegen nur im Arbeitsspeicher.** Fährst du Windows herunter, sind sie weg. Dasselbe gilt
  für `nobledesktop --quit` und wenn du das Setup von Hand startest. Beendest du die App über das Symbol neben der
  Uhr, fragt sie vorher.
- Für Geheimes nimm **Schwärzen** und zieh den Balken größer als das Wort. Darunter ist die Datei wirklich schwarz.
  **Verpixeln** ist nur für Unwichtiges.
- Schwärze vor dem ersten Speichern. OneDrive, Dateiversionsverlauf und Sicherungen können ältere Fassungen behalten.
- Dock, Insel und Begleiter fehlen auf dem Bild, bis du **Dock, Insel und Begleiter mit aufs Bild** einschaltest.
  Widgets sind immer drauf. Im [[Diskret-Modus]] fehlen alle Fenster von NobleDesktop.
- Über Remotedesktop und in Windows 10 vor Version 2004 lassen sich eigene Fenster nicht heraushalten.
- Geschützte Fenster sind schwarz. Auf Bildschirmen mit HDR kann die Helligkeit abweichen.
- Füllt ein Spiel einen Bildschirm, geht es nicht, siehe [[Spiele]].
- Höchstens sechs Bilder sind gleichzeitig offen.

## Text vom Bildschirm

Damit kopierst du Text, den man nicht markieren kann, zum Beispiel aus einem Bild oder Video.

1. `Strg+Alt+X` drücken.
2. Einen Rahmen um den Text ziehen. `Esc` bricht ab.
3. Der Text liegt in der Zwischenablage.

Ein kleiner Hinweis zeigt, wie viele Zeichen es sind. Klick darauf, dann kannst du den Text bearbeiten und
als **Zeilen**, **Tabelle** oder **Eine Zeile** kopieren. Das geht zehn Minuten lang.

- Die Erkennung läuft auf deinem PC. Das Bild wird nicht gespeichert.
- Der Text kommt in den Verlauf der Zwischenablage. Sieht er nach einem Passwort aus oder stammt er aus
  einem ausgenommenen Programm, bleibt er draußen.
- Windows braucht eine Sprache mit „Optische Zeichenerkennung“. Fehlt sie, führt ein Klick in die
  Einstellungen von Windows. Füge dort bei den Optionen der Sprache die Zeichenerkennung hinzu.
- Mischst du Sprachen, hilft eine feste **Sprache** statt **Automatisch**. Die Wahl steht unter
  **Aufnahme und Ablage > Texterkennung**.
- Die Erkennung macht Fehler, vor allem bei kleiner Schrift und in Tabellen. Eine kurze Zahl am Ende einer
  Zeile kann ganz fehlen. Lies Zahlen nach.
- Manche Programme verbergen ihre Fenster vor Bildschirmfotos. Aus ihnen geht es nicht.
- Füllt ein Spiel einen Bildschirm, geht es ebenfalls nicht.

## Zwischenablage

`Strg+Alt+V` öffnet den Verlauf mit Suche und Anheften. Er ist verschlüsselt gespeichert. Am Anfang behält er
500 Einträge und löscht sie nach 30 Tagen, Angeheftetes bleibt.

Was nach einem Passwort oder Schlüssel aussieht, lässt er aus. Diese Erkennung ist nur eine Schätzung.
Programme, aus denen nie etwas gemerkt werden soll, trägst du unter **Aufnahme und Ablage >
Zwischenablage** ein. Bekannte Passwortmanager stehen schon dort.

Was du öfter brauchst, legst du mit **Als Baustein merken** als Textbaustein ab.

## Textbausteine

Ein Textbaustein ist ein Text, den du immer wieder brauchst, zum Beispiel ein Gruß, eine Adresse oder ein Befehl. Du
legst sie unter **Aufnahme und Ablage > Textbausteine** an.

1. `Strg+Alt+Leertaste` drücken und einen Teil von Titel, Text oder Stichwort tippen.
2. `Enter` fügt den Baustein in das Programm ein, in dem du gerade warst. `Strg+Enter` kopiert ihn nur.

Platzhalter füllen sich beim Einfügen:

| Platzhalter | Wird zu |
| --- | --- |
| `{datum}` | Datum von heute, zum Beispiel 02.01.2027 |
| `{uhrzeit}` | Uhrzeit, zum Beispiel 14:05 |
| `{zwischenablage}` | Text, den du zuletzt kopiert hast |
| `{ziel}` oder ein anderer Name | NobleDesktop fragt dich danach |

Unter **Beim Einfügen ersetzen** steht jeder gefundene Name. Schaltest du ihn aus, bleibt er so im Text stehen. Mehr
als zwölf Platzhalter je Baustein gehen nicht.

**Textbausteine sind nicht verschlüsselt.** Passwörter gehören in einen Passwortmanager. Was du bei einem Platzhalter
eintippst, schreibt NobleDesktop in keine Datei. Es schlägt den Wert wieder vor, bis die App endet oder du auf
**Werte vergessen** klickst.

- In Terminals führt NobleDesktop die letzte Zeile nicht aus, du drückst selbst `Enter`. Bei mehreren Zeilen fragt es
  vorher, denn jede davor startet sofort. Ein Terminal in einem anderen Programm, etwa in einem Editor, erkennt es
  nicht und fragt dort auch nicht.
- Programme mit Administratorrechten nehmen keine Tasten an. Drück dort selbst `Strg+V`.
- In einem Spiel wird der Text nur kopiert.
- Ein Baustein ersetzt, was gerade in der Zwischenablage liegt. In einem Verlauf steht er nicht.
- **Exportieren** schreibt alle in eine lesbare Datei. **Importieren** ergänzt fehlende und lässt vorhandene stehen.

## Ablage

`Strg+Alt+S` öffnet die Ablage. Park dort Dateien und zieh sie woanders wieder heraus. Die Dateien bleiben,
wo sie sind.

## Lautstärke

`Strg+Alt+A` öffnet den Mixer mit einem Regler für jedes Programm.

## Aufnahme

Unter **Aufnahme und Ablage > Aufnahme** nimmst du den Bildschirm oder ein Fenster auf, mit oder
ohne Ton. Dateien landen in `Videos\NobleDesktop`.

## Downloads

Link einfügen, Qualität wählen, fertig. Das macht [yt-dlp](https://github.com/yt-dlp/yt-dlp). Es gehört
nicht zu NobleDesktop, die Seite installiert es auf Wunsch über winget.

Nach einem Neustart stehen abgebrochene Downloads als **Unterbrochen** in der Liste und starten erst, wenn
du es willst. Lade nur herunter, was du darfst.

## Platz schaffen

- **Aufräumen** zeigt erst, was gelöscht würde, und löscht nur die ausgewählten Bereiche.
- **Speicherplatz** zeigt als Kacheln, welche Ordner groß sind.
- **Programme** startet das Deinstallationsprogramm der jeweiligen Anwendung.

## Turbo

Turbo beendet ausgewählte Programme, pausiert Animationen und schaltet auf Höchstleistung. Danach gilt
wieder der alte Energieplan. Du findest ihn unter **Aufräumen**.

## Nachrichten

WhatsApp Web und Telegram Web laufen in eigenen Fenstern. Die Funktion ist aus, bis du sie unter
**Aufnahme und Ablage > Nachrichten** einschaltest. Die Seiten haben keinen Zugriff auf Funktionen von
NobleDesktop.

---

> [!NOTE]
> **KI-generiert:** Diese Seite hat eine KI (Claude) geschrieben, um Arbeit zu sparen. Sie wird noch überarbeitet und kann Fehler enthalten. Im Zweifel gilt der Code.
