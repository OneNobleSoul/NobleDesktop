# Installation

## Voraussetzungen

- Windows 10 (ab 1809) oder Windows 11, 64 Bit
- WebView2. Das ist bei Windows 11 dabei. Fehlt es, lädt der Installer es von Microsoft.

Zwei Funktionen brauchen mehr: der [[Diskret-Modus]] Windows 10 ab Version 2004, [[Eigene-Widgets]]
ein aktuelles WebView2.

## Installieren

1. `NobleDesktop_<Version>_x64-setup.exe` von der Seite
   [Releases](https://github.com/OneNobleSoul/NobleDesktop/releases) laden und starten.
2. Windows warnt vermutlich mit „Der Computer wurde durch Windows geschützt“. Das Setup ist nicht
   signiert, deshalb kennt Windows den Herausgeber nicht. **Weitere Informationen** und dann
   **Trotzdem ausführen** wählen.
3. Nach dem ersten Start folgt die Einrichtung.

Administratorrechte sind nicht nötig. Die App landet in `%LOCALAPPDATA%\NobleDesktop`.

Bei Veröffentlichungen liegt eine `SHA256SUMS.txt` bei. So vergleichst du das Setup damit:

```powershell
Get-FileHash .\NobleDesktop_*_x64-setup.exe -Algorithm SHA256
```

## Einrichtung

Die Einrichtung hat drei Schritte. Alles lässt sich später ändern.

1. **Sprache.** Kommst du von einem anderen PC, klick hier auf **Ich habe eine Sicherung**. Mehr dazu
   unter [[Sicherung-und-Umzug]].
2. **Erster Look.**
3. **Was soll laufen?** Hier schaltest du Dock, Begleiter und Mauszeiger ab, wenn du sie nicht magst.
   Auch **Desktop-Symbole ausblenden** ist schon an, die Dateien bleiben dabei, wo sie sind.
   **Mit Windows starten** ist aus. **Nach Updates suchen** ist an.

Erst nach **Desktop einrichten** fragt NobleDesktop zum ersten Mal bei GitHub nach.

## Updates

NobleDesktop fragt etwa einmal am Tag bei GitHub, ob es eine neue Version gibt. Das schaltest du unter
**Einstellungen > Allgemein** mit **Nach Updates suchen** ein und aus. Von allein installiert sich nichts.

Gibt es eine neue Version, meldet sich NobleDesktop einmal mit einer Benachrichtigung. Auf der Seite
**Über NobleDesktop** steht sie unter **Updates**. Mit **Jetzt suchen** fragst du dort selbst nach.

- **Installieren** erscheint nur bei Versionen mit einer Signatur, die NobleDesktop prüfen kann. Es lädt
  das Setup, prüft die Signatur und startet es. NobleDesktop schließt sich dafür kurz und öffnet sich
  danach wieder.
- Ohne Signatur steht dort **Zur Downloadseite**. Lade das neue Setup von Hand und starte es. Es
  ersetzt die alte Version. Deine Daten und Einstellungen bleiben.

Windows kennt den Herausgeber auch mit dieser Signatur nicht. Sie zeigt nur, dass das Setup aus derselben
Hand kommt wie dein NobleDesktop.

Läuft gerade eine Aufnahme oder Sicherung, oder ist etwas ungespeichert, startet kein Update.

Version 0.1.0 sucht noch nicht nach Updates. Installiere die neue Version einmal von Hand.

## Entfernen

In den Einstellungen von Windows unter **Apps**. Die Deinstallation beendet NobleDesktop und stellt vorher
wieder her, was die App in Windows geändert hat: Mauszeiger, Taskleiste, Desktop-Symbole, Energieplan,
Bildschirmfarben, Autostart und die Websperre. Für die Websperre fragt Windows nach Administratorrechten.

Notizen, Aufgaben, eigene Looks und alle anderen Daten bleiben in `%APPDATA%\NobleDesktop`. Setze in der
Deinstallation das Häkchen zum Löschen der Anwendungsdaten, wenn sie auch weg sollen.

---

> [!NOTE]
> **KI-generiert:** Diese Seite hat eine KI (Claude) geschrieben, um Arbeit zu sparen. Sie wird noch überarbeitet und kann Fehler enthalten. Im Zweifel gilt der Code.
