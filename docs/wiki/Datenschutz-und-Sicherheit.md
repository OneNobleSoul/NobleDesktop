# Datenschutz und Sicherheit

## Netzwerk

Es gibt keine Telemetrie und kein Konto. Nur diese Funktionen brauchen das Internet:

| Funktion | Wohin | Wann |
| --- | --- | --- |
| Wetter | Open-Meteo bekommt deinen Ort, auf etwa einen Kilometer gerundet | wenn du es einschaltest |
| Ortssuche | Open-Meteo bekommt das Wort, das du suchst | wenn du suchst |
| Songtexte | lrclib.net bekommt Titel, Interpret, Album und Länge der Lieder | wenn du sie einschaltest |
| Suche nach Updates | GitHub | etwa einmal am Tag, die Einrichtung fragt dich danach. Dazu, wenn du selbst suchst oder installierst |
| Kalender | die Server der Links, die du einträgst | etwa alle 30 Minuten |
| Nachrichtendienste | WhatsApp Web, Telegram Web und Seiten, die du hinzufügst | siehe unten |
| Bilder aus dem Netz | die Seiten, die du öffnest | wenn du sie öffnest |
| Downloads | die Adresse, die du einfügst | wenn du sie startest. Für die Installation nutzt winget Quellen von Microsoft und GitHub |
| Links | die Seite dahinter, in deinem Browser | wenn du sie anklickst oder einen Arbeitsbereich mit ihnen startest |

Wer gefragt wird, sieht dabei deine IP-Adresse.

Hast du einen Nachrichtendienst einmal geöffnet, verbindet er sich danach bei jedem Start, damit
ungelesene Nachrichten gezählt werden. Das endet, wenn du ihn ausschaltest oder entfernst. In diesen
Fenstern prüft SmartScreen von Microsoft die Adressen, wie im Browser Edge. Weder diese Fenster noch das für
Bilder aus dem Netz haben Zugriff auf Funktionen von NobleDesktop.

Widgets von anderen gibt NobleDesktop keinen Zugang zum Internet, siehe [[Eigene-Widgets]].

Spielprofile, die Ansicht für den zweiten Bildschirm, Belohnungen, Bildschirmfotos und Textbausteine brauchen kein
Internet. Liegt dein Ordner **Bilder** in OneDrive, lädt OneDrive gespeicherte Bildschirmfotos aber hoch.

Die eigenen Fenster laufen in WebView2, dem Browser-Baustein von Windows. Welche Daten Microsoft
dafür selbst erhebt, legen die Diagnoseeinstellungen von Windows fest.

## Gespeicherte Daten

Was ohne ganzen Pfad dasteht, liegt in `%APPDATA%\NobleDesktop`.

| Daten | Ort | Schutz |
| --- | --- | --- |
| Verlauf der Zwischenablage mit Bildern | `clipboard.bin` und `clipboard` | verschlüsselt mit Windows DPAPI für dein Benutzerkonto |
| Kalenderlinks und geladene Termine | Dateien, die mit `calendar` anfangen | ebenso |
| Einstellungen, Notizen, Aufgaben, Gewohnheiten, Erinnerungen, Leseliste, Ablage, Arbeitsbereiche, Liste der Downloads, eigene Looks | Dateien mit der Endung `.json` | Klartext |
| Spielzeit je Tag und Spiel, die letzten 90 Tage | `playtime.json` | Klartext |
| Textbausteine | `snippets.json` | keiner. Der Text steht dort als Base64, das ist keine Verschlüsselung |
| Leckerli des Begleiters, dazu Fokusminuten und erledigte Gewohnheiten der letzten 90 Tage | `rewards.json` | Klartext |
| Dein Look von vor dem Spiel, solange ein Spielprofil einen anderen zeigt | `game-profile.json` | Klartext |
| Pinnwände mit ihren Bildern | `boards` | Klartext, Bilder als normale Dateien |
| Eigene Widgets und was sie gespeichert haben | `widgets` | Klartext |
| Stand vor einer eingespielten Sicherung, 30 Tage lang | `undo` | Klartext |
| Fehlermeldungen | `nobledesktop.log` | Klartext. Namen, Pfade und Adressen entfernt NobleDesktop vorher |
| Anmeldungen der Nachrichtendienste | `messages` | wie in einem Browserprofil |
| Anmeldungen und Cookies im Fenster für Bilder aus dem Netz | `web` | wie in einem Browserprofil |
| Browserprofil der eigenen Fenster, darin das letzte Wetter und bis zu 40 Songtexte | `%LOCALAPPDATA%\io.github.onenoblesoul.nobledesktop` | Klartext |
| Bildschirmaufnahmen | `Videos\NobleDesktop` | keiner, normale Videodateien |
| Gespeicherte Bildschirmfotos | `Bilder\NobleDesktop` oder dein eigener Ordner | keiner, normale Bilddateien |
| Sicherungen | wo du sie speicherst | keiner, siehe [[Sicherung-und-Umzug]] |

Neben vielen Dateien liegt eine Kopie mit der Endung `.bak`. Sie rettet die Daten, wenn eine Datei
beschädigt wird. Löschst du etwas, verschwindet es auch aus der Kopie. Entfernst du einen
Nachrichtendienst, löscht die App auch seine Anmeldung auf diesem PC.

Nur im Arbeitsspeicher und nie in einer Datei liegen:

- Namen, Größe und Datum der Dateien für die Suche
- die Namen auf deinem Desktop
- Benachrichtigungen anderer Programme
- Fenstertitel, die der Wächter prüft
- das Bild bei **Text vom Bildschirm** und das Bildschirmfoto unter **So sehen es andere**
- Bildschirmfotos, die du noch nicht gespeichert hast
- Werte, die du bei einem Platzhalter eines Textbausteins eintippst

DPAPI hält andere Benutzer ab und hilft, wenn jemand nur die Datei kopiert. Programme, die unter deinem
Konto laufen, können die Daten trotzdem lesen.

Passwörter erkennt der Verlauf an der Markierung, die Passwortmanager setzen, und an ihrem Aufbau.
Das Zweite ist eine Schätzung: Kurze Passwörter und solche ohne Sonderzeichen können im Verlauf
landen.

## Problembericht

Einen Bericht erstellst du selbst, und NobleDesktop schickt ihn nirgendwohin. Darin stehen Versionen,
Bildschirme, Grafikkarte, eingeschaltete Funktionen, Anzahlen wie „12 Notizen“ und die letzten Zeilen
aus `nobledesktop.log`. Namen, Pfade und Adressen werden entfernt. Das klappt nicht in jedem Fall, lies
ihn vor dem Weitergeben durch.

## Rechte

Die App läuft ohne Administratorrechte. Nur die Websperre braucht sie, und zwar für ein eigenes kleines
Programm, das nichts anderes kann als seinen Abschnitt in der `hosts`-Datei zu schreiben.

Weder das Setup noch dieses Programm sind von einem Herausgeber signiert. Windows kann dir deshalb nicht
sagen, von wem sie stammen.

NobleDesktop vergleicht das Programm vor jedem Kopieren mit einer Prüfsumme. Danach liegt es in einem Ordner,
den nur Administratoren ändern dürfen. Eine Gefahr bleibt: NobleDesktop selbst liegt in einem Ordner, in den
dein Benutzerkonto schreiben darf. Schadsoftware, die schon unter deinem Konto läuft, kann dir bei der
allerersten Frage von Windows etwas unterschieben. Wie du die Frage prüfst, steht unter [[Fokus]].

## Spiele

NobleDesktop erkennt ein Spiel am Namen in der Liste der laufenden Programme. Spielprofile und die Ansicht für den
zweiten Bildschirm öffnen und verändern das Spiel nicht, und NobleDesktop drückt in einem Spiel keine Tasten.

## Änderungen an Windows

Vor jeder Änderung schreibt NobleDesktop den alten Wert in ein Wiederherstellungsprotokoll. Unter
**Einstellungen > Sicherung** steht, was gerade geändert ist. Dazu gehört auch die Lautstärke, die ein Spielprofil bei
anderen Programmen ändert. **Alles zurücksetzen** macht es rückgängig, ebenso
`%LOCALAPPDATA%\NobleDesktop\nobledesktop.exe --restore`. Der Befehl beendet dafür die laufende App.

---

> [!NOTE]
> **KI-generiert:** Diese Seite hat eine KI (Claude) geschrieben, um Arbeit zu sparen. Sie wird noch überarbeitet und kann Fehler enthalten. Im Zweifel gilt der Code.
