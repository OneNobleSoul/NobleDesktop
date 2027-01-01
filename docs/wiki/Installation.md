# Installation

## Voraussetzungen

- Windows 10 (ab 1809) oder Windows 11, 64 Bit
- WebView2. Das ist bei Windows 11 dabei. Fehlt es, lädt der Installer es von Microsoft.

## Installieren

1. `NobleDesktop_<Version>_x64-setup.exe` starten.
2. Windows warnt vermutlich mit „Der Computer wurde durch Windows geschützt“, weil das Setup nicht
   signiert ist. **Weitere Informationen** und dann **Trotzdem ausführen** wählen.
3. Beim ersten Start führt ein kurzer Assistent durch die wichtigsten Einstellungen.

Administratorrechte sind nicht nötig. Die App landet in `%LOCALAPPDATA%\NobleDesktop`.

Bei Veröffentlichungen liegt eine `SHA256SUMS.txt` bei. Prüfen lässt sich das Setup so:

```powershell
Get-FileHash .\NobleDesktop_*_x64-setup.exe -Algorithm SHA256
```

## Entfernen

Über **Einstellungen > Apps**. Die Deinstallation beendet NobleDesktop und stellt vorher alles
wieder her, was die App in Windows geändert hat: Mauszeiger, Taskleiste, Desktop-Symbole, Energieplan,
Bildschirmfarben, Autostart und die Sperrliste. Für die Sperrliste fragt Windows nach
Administratorrechten.

Notizen, Aufgaben, eigene Looks und der Verlauf der Zwischenablage bleiben in
`%APPDATA%\NobleDesktop`. Setze in der Deinstallation das Häkchen zum Löschen der Anwendungsdaten,
wenn sie auch weg sollen.

---

> [!NOTE]
> **KI-generiert:** Diese Seite hat eine KI (Claude) geschrieben, um Arbeit zu sparen. Sie wird noch überarbeitet und kann Fehler enthalten. Im Zweifel gilt der Code.
