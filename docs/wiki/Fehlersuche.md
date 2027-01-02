# Fehlersuche

## Desktop

**Die Taskleiste ist weg.**
`Win+R` drücken und `%LOCALAPPDATA%\NobleDesktop\nobledesktop.exe --restore` ausführen. Das beendet
die App und setzt alles zurück, was sie in Windows geändert hat. Hilft das nicht, im Task-Manager den
**Windows-Explorer** neu starten.

**Die Symbole auf dem Desktop sind weg.**
Im Hauptfenster auf der Seite **Dock** unter **Desktop** das Ausblenden ausschalten. Solange es an
ist, verschwinden sie auch dann wieder, wenn du sie im Menü von Windows einschaltest. Sind sie danach
noch weg, hilft ein Rechtsklick auf den Desktop: **Ansicht > Desktopsymbole anzeigen**.

**Das Dock verdeckt etwas.**
Auf der Seite **Dock** unter **Maximierte Fenster** lieber **Enden am Dock** wählen.

**Der Hintergrund bleibt schwarz oder ist nicht zu sehen.**
Grafiktreiber aktualisieren. Danach NobleDesktop über das Symbol neben der Uhr beenden und neu starten.

**Ein Spiel ruckelt.**
Im Vollbild pausiert NobleDesktop von selbst. Bei randlosen Fenstern hilft der Turbo-Modus.

**Ein eigenes Widget läuft nicht.**
Auf seinem Platz steht der Grund. Fehlt WebView2 152 oder neuer, warte auf das nächste Update von
Windows. Mehr dazu unter [[Eigene-Widgets]].

## Werkzeuge

**Ein Tastenkürzel reagiert nicht.**
Vermutlich benutzt es schon ein anderes Programm. Unter **Einstellungen > Tastenkürzel** steht das neben dem
Kürzel. Dort ein anderes wählen.

**Ein Download klappt nicht mehr.**
Webseiten ändern sich oft. Klick auf der Seite **Downloads** auf **Nach Update suchen**, das meint yt-dlp.

**Die Benachrichtigungen bleiben leer.**
In den Windows-Einstellungen unter **Datenschutz und Sicherheit > Benachrichtigungen** den Zugriff
erlauben, auch für Desktop-Apps.

**„In Windows ist keine Sprache mit Texterkennung installiert.“**
Das braucht [[Text vom Bildschirm|Werkzeuge]]. In den Windows-Einstellungen bei den Sprachoptionen die
„Optische Zeichenerkennung“ hinzufügen.

**Andere sehen NobleDesktop trotz Diskret-Modus.**
Manches bleibt immer sichtbar. Die Liste steht unter [[Diskret-Modus]].

## Websperre

| Meldung | Abhilfe |
| --- | --- |
| Ein Teil der Websperre fehlt | NobleDesktop noch einmal installieren. Fehlt es danach wieder, sieh im Verlauf deines Virenscanners nach |
| Eine Datei der Websperre wurde verändert und deshalb nicht gestartet | NobleDesktop noch einmal von der Seite [Releases](https://github.com/OneNobleSoul/NobleDesktop/releases) installieren |
| Der Ordner der Websperre ist nicht vor Änderungen geschützt | Den Ordner `C:\Program Files\NobleDesktop` im Explorer löschen und noch einmal sperren. Dabei entsteht er neu |
| Windows hat keine Administratorrechte erteilt | Auf diesem PC ist das für dein Konto nicht erlaubt. Wende dich an die Person, die ihn verwaltet |
| Die hosts-Datei von Windows ist hier nur eine Verknüpfung | NobleDesktop fasst sie dann nicht an. Ein anderes Programm hat sie verlegt |
| Die hosts-Datei ist als UTF-16 gespeichert | Im Editor als Administrator öffnen und als UTF-8 speichern |
| Die Liste ist zu lang für Windows | Ein paar Seiten herausnehmen |

Lädt eine gesperrte Seite trotzdem, steht der Grund meist unter [[Fokus]] bei den Grenzen.

## Updates

| Meldung | Bedeutung |
| --- | --- |
| GitHub ist gerade nicht erreichbar | Internet prüfen und später noch einmal suchen |
| GitHub nimmt gerade keine Anfragen mehr an | Ein paar Minuten warten |
| Es gibt noch keine Veröffentlichung | Es gibt nichts zum Herunterladen |
| Das Update hat keine gültige Signatur | NobleDesktop hat es gelöscht und nicht gestartet. Melde das bitte |
| Beende zuerst die Aufnahme | Das gilt auch vor dem Einspielen einer Sicherung |
| Ein Bildschirmfoto ist noch nicht gespeichert | Das Bild speichern oder schließen. Das gilt auch vor dem Einspielen einer Sicherung |
| Im Fenster ist noch etwas ungespeichert | Im Hauptfenster speichern, dann noch einmal |

## Problem melden

Klick auf der Seite **Über NobleDesktop** auf **Problem melden** oder gib das in der Schnellsuche ein. Auch unter
**Einstellungen > Sicherung** gibt es den Bericht, dort mit **Bericht ansehen**.

1. Warten, bis der Bericht dasteht, und ihn lesen. Du kannst alles darin ändern oder löschen.
2. **Auf GitHub melden** kopiert ihn und öffnet die Seite für neue Meldungen in deinem Browser. Dort
   einfügen und dazuschreiben, was passiert ist. Dafür brauchst du ein Konto bei GitHub.
3. Oder mit **Kopieren** und **Speichern** selbst weitergeben.

Auf GitHub kann ihn jeder lesen. Was im Bericht steht, erklärt [[Datenschutz-und-Sicherheit]].

Startet NobleDesktop gar nicht mehr, liegen die Fehlermeldungen in
`%APPDATA%\NobleDesktop\nobledesktop.log`. Auch diese Datei vor dem Weitergeben durchlesen.

---

> [!NOTE]
> **KI-generiert:** Diese Seite hat eine KI (Claude) geschrieben, um Arbeit zu sparen. Sie wird noch überarbeitet und kann Fehler enthalten. Im Zweifel gilt der Code.
