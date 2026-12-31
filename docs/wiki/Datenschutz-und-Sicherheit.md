# Datenschutz und Sicherheit

## Netzwerk

NobleDesktop baut von sich aus keine Verbindung auf. Es gibt keine Telemetrie und keine
Update-Prüfung. Nur diese Funktionen brauchen das Internet:

- Wetter und Ortssuche bei Open-Meteo, sobald du einen Ort einstellst
- WhatsApp Web und Telegram Web, sobald du sie öffnest
- Links, die du anklickst

## Gespeicherte Daten

Alles liegt in `%APPDATA%\NobleDesktop`.

| Daten | Schutz |
| --- | --- |
| Verlauf der Zwischenablage mit Bildern | verschlüsselt mit Windows DPAPI für dein Benutzerkonto |
| Einstellungen, Notizen, Aufgaben, Erinnerungen, Leseliste, Ablage | Klartext als JSON |
| `nobledesktop.log` | nur Fehlermeldungen |

DPAPI schützt vor anderen Benutzern und beim Kopieren der Datei. Programme, die unter deinem
Konto laufen, können die Daten trotzdem lesen.

## Rechte

Die App läuft ohne Administratorrechte. Nur die Websperre startet dafür kurz eine eigene Kopie, die
die Domains erneut prüft, die `hosts`-Datei schreibt und endet.

Die App liegt in einem Ordner, in den dein Benutzerkonto schreiben darf. Schadsoftware mit deinen
Rechten könnte die Datei austauschen, bevor du die Nachfrage von Windows bestätigst. Bestätige sie
nur, wenn du gerade selbst die Websperre geändert hast.

## Änderungen an Windows

Vor jeder Änderung schreibt NobleDesktop den alten Wert in ein Wiederherstellungsprotokoll. In den
**Einstellungen** steht, was gerade geändert ist. Dort lässt sich alles zurücksetzen, ebenso mit
`nobledesktop --restore`.

---

> [!NOTE]
> **KI-generiert:** Diese Seite hat eine KI (Claude) geschrieben, um Arbeit zu sparen. Sie wird noch überarbeitet und kann Fehler enthalten. Im Zweifel gilt der Code.
