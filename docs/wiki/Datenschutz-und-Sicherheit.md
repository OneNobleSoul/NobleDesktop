# Datenschutz und Sicherheit

## Netzwerk

Es gibt keine Telemetrie und keine Update-Prüfung. Nur diese Funktionen brauchen das Internet:

- Wetter und Ortssuche bei Open-Meteo, sobald du einen Ort einstellst
- Nachrichtendienste wie WhatsApp Web und Telegram Web. Hast du einen Dienst einmal geöffnet,
  verbindet er sich danach bei jedem Start, damit ungelesene Nachrichten gezählt werden. Das endet,
  wenn du ihn ausschaltest oder entfernst. In diesen Fenstern prüft SmartScreen von Microsoft die
  Adressen, wie im Browser Edge.
- Songtexte, wenn du sie einschaltest: Titel, Interpret, Album und Länge der Lieder gehen an lrclib.net
- Bilder aus dem Netz für die Pinnwand: die Seiten, die du selbst öffnest. Das Fenster hat ein eigenes
  Browserprofil und keinen Zugriff auf Funktionen von NobleDesktop
- Downloads: yt-dlp ruft die Adresse ab, die du einfügst. Für die Installation nutzt winget die
  Quellen von Microsoft und GitHub
- Links, die du anklickst

Die eigenen Fenster laufen in WebView2, dem Browser-Baustein von Windows. Welche Daten Microsoft
dafür selbst erhebt, legen die Diagnoseeinstellungen von Windows fest.

## Gespeicherte Daten

| Daten | Ort | Schutz |
| --- | --- | --- |
| Verlauf der Zwischenablage mit Bildern | `%APPDATA%\NobleDesktop` | verschlüsselt mit Windows DPAPI für dein Benutzerkonto |
| Einstellungen, Notizen, Aufgaben, Gewohnheiten, Erinnerungen, Leseliste, Ablage | `%APPDATA%\NobleDesktop` | Klartext als JSON |
| Pinnwände mit ihren Bildern | `%APPDATA%\NobleDesktop\boards` | Klartext, Bilder als normale Dateien |
| Anmeldungen und Cookies im Fenster für Bilder aus dem Netz | `%APPDATA%\NobleDesktop\web` | wie in einem Browserprofil |
| Fehlermeldungen in `nobledesktop.log` | `%APPDATA%\NobleDesktop` | Klartext |
| Anmeldungen der Nachrichtendienste | `%APPDATA%\NobleDesktop\messages` | wie in einem Browserprofil |
| Browserprofil der eigenen Fenster, darin das letzte Wetter und bis zu 40 Songtexte | `%LOCALAPPDATA%\io.github.onenoblesoul.nobledesktop` | Klartext |
| Bildschirmaufnahmen | `Videos\NobleDesktop` | keiner, normale Videodateien |

Neben vielen Dateien liegt eine Kopie mit der Endung `.bak`. Sie rettet die Daten, wenn eine Datei
beschädigt wird. Löschst du etwas, verschwindet es auch aus der Kopie. Entfernst du einen
Nachrichtendienst, löscht die App auch seine Anmeldung auf diesem PC.

Die Dateisuche merkt sich Namen, Größe und Datum nur im Arbeitsspeicher. Benachrichtigungen von Windows
und die Namen auf deinem Desktop bleiben ebenfalls dort. Nichts davon kommt in eine Datei.

DPAPI schützt vor anderen Benutzern und beim Kopieren der Datei. Programme, die unter deinem
Konto laufen, können die Daten trotzdem lesen.

Passwörter erkennt der Verlauf an der Markierung, die Passwortmanager setzen, und an ihrem Aufbau.
Das Zweite ist eine Schätzung: Kurze Passwörter und solche ohne Sonderzeichen können im Verlauf
landen.

## Rechte

Die App läuft ohne Administratorrechte. Nur die Websperre startet dafür kurz eine eigene Kopie, die
die Domains erneut prüft, die `hosts`-Datei schreibt und endet.

Die App liegt in einem Ordner, in den dein Benutzerkonto schreiben darf. Schadsoftware mit deinen
Rechten könnte die Datei austauschen, bevor du die Nachfrage von Windows bestätigst. Bestätige sie
nur, wenn du gerade selbst die Websperre geändert hast.

## Änderungen an Windows

Vor jeder Änderung schreibt NobleDesktop den alten Wert in ein Wiederherstellungsprotokoll. In den
**Einstellungen** steht, was gerade geändert ist. Dort lässt sich alles zurücksetzen, ebenso mit
`%LOCALAPPDATA%\NobleDesktop\nobledesktop.exe --restore`. Der Befehl beendet dafür die laufende App.

---

> [!NOTE]
> **KI-generiert:** Diese Seite hat eine KI (Claude) geschrieben, um Arbeit zu sparen. Sie wird noch überarbeitet und kann Fehler enthalten. Im Zweifel gilt der Code.
