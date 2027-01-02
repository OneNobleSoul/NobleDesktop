# Tastenkürzel und Befehle

## Tastenkürzel

| Kürzel | Wirkung |
| --- | --- |
| `Strg+Alt+Leertaste` | Schnellsuche |
| `Strg+Alt+V` | Zwischenablage |
| `Strg+Alt+S` | Dateiablage |
| `Strg+Alt+A` | Lautstärkemixer |
| `Strg+Alt+C` | Schnelleinstellungen |
| `Strg+Alt+B` | Pinnwand |
| `Strg+Alt+F` | Fokus starten oder anhalten |
| `Strg+Alt+L` | nächster Look |
| `Strg+Alt+G` | Diskret-Modus an oder aus |
| `Strg+Alt+X` | Text vom Bildschirm kopieren |
| `Strg+Alt+P` | Bildschirmfoto |
| `Strg+Alt+H` | alles ausblenden |

**Alles ausblenden** nimmt NobleDesktop vom Bildschirm und bringt Taskleiste und Desktop-Symbole zurück.
Nochmal drücken holt es wieder.

Unter **Einstellungen > Tastenkürzel** änderst du alle Kürzel. Jeder Arbeitsbereich kann ein eigenes haben,
das legst du beim Bearbeiten des Arbeitsbereichs fest. War `Strg+Alt+P` vor dem Update schon belegt, hat das
Bildschirmfoto noch kein Kürzel.

## Befehle

Die App liegt in `%LOCALAPPDATA%\NobleDesktop`. Die Befehle wirken auch, wenn sie schon läuft.

| Befehl | Wirkung |
| --- | --- |
| `nobledesktop` | öffnet das Hauptfenster |
| `nobledesktop --hub <Seite>` | öffnet eine bestimmte Seite, siehe unten |
| `nobledesktop --look <id>` | wendet einen Look an, zum Beispiel `nordlicht` |
| `nobledesktop --next-look` | nächster Look |
| `nobledesktop --focus [pomodoro\|sprint\|deep]` | startet den Fokus-Timer |
| `nobledesktop --turbo <on\|off>` | schaltet Turbo |
| `nobledesktop --discreet <on\|off>` | schaltet den Diskret-Modus |
| `nobledesktop --copy-text` | lässt dich einen Rahmen ziehen und kopiert den Text darin |
| `nobledesktop --screenshot` | lässt dich einen Rahmen ziehen und öffnet das Bildschirmfoto |
| `nobledesktop --beside <on\|off>` | öffnet oder schließt die Ansicht für den zweiten Bildschirm |
| `nobledesktop --workspace <Name>` | startet einen Arbeitsbereich |
| `nobledesktop --flyout <Name>` | öffnet ein kleines Fenster: `clipboard`, `shelf`, `mixer`, `palette`, `quick`, `text` oder `desktop` |
| `nobledesktop --backup <Datei>` | schreibt eine Sicherung ohne eigene Hintergründe und Fotos |
| `nobledesktop --quit` | beendet die App |
| `nobledesktop --restore` | beendet die App und setzt alles in Windows zurück |
| `nobledesktop --help` | zeigt diese Liste auf Englisch |
| `nobledesktop --version` | zeigt die Version |

- Namen mit Leerzeichen gehören in Anführungszeichen: `--workspace "Mein Projekt"`.
- Gibt es den Arbeitsbereich nicht, öffnet sich die Seite **Arbeitsbereiche**.
- `--backup` braucht einen ganzen Pfad wie `D:\Sicherung\noble.zip`. Gibt es die Datei schon, wird sie ersetzt.
- `--restore` schaltet in den Einstellungen auch ab, was Windows beim nächsten Start wieder ändern würde:
  den Mauszeiger, das Ausblenden von Taskleiste und Symbolen, das Nachtlicht und den Start mit Windows.
  `--restore --keep-settings` lässt die Einstellungen stehen. Beim nächsten Start ändert NobleDesktop
  Windows dann wieder.

Seiten für `--hub`: `looks`, `wallpaper`, `surface`, `widgets`, `companion`, `dock`, `focus`, `notes`, `board`,
`workspaces`, `games`, `downloads`, `capture`, `cleanup`, `disk`, `apps`, `blocker`, `settings`, `about`.

---

> [!NOTE]
> **KI-generiert:** Diese Seite hat eine KI (Claude) geschrieben, um Arbeit zu sparen. Sie wird noch überarbeitet und kann Fehler enthalten. Im Zweifel gilt der Code.
