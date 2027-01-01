# Fehlersuche

**Die Taskleiste ist weg.**
`Win+R` drücken und `%LOCALAPPDATA%\NobleDesktop\nobledesktop.exe --restore` ausführen. Das beendet
die App und setzt alles zurück, was sie in Windows geändert hat. Hilft das nicht, im Task-Manager den **Windows-Explorer** neu starten.

**Die Symbole auf dem Desktop sind weg.**
Im Hauptfenster auf der Seite **Dock** unter **Desktop** das Ausblenden ausschalten. Solange es an
ist, verschwinden sie auch dann wieder, wenn du sie im Menü von Windows einschaltest. Sind sie danach
noch weg, hilft ein Rechtsklick auf den Desktop: **Ansicht > Desktopsymbole anzeigen**.

**Das Dock verdeckt etwas.**
Auf der Seite **Dock** unter **Maximierte Fenster** lieber **Enden am Dock** wählen.

**Der Hintergrund bleibt schwarz oder ist nicht zu sehen.**
Grafiktreiber aktualisieren. Danach NobleDesktop über das Symbol in der Taskleiste beenden und neu starten.

**Ein Tastenkürzel reagiert nicht.**
Vermutlich benutzt es schon ein anderes Programm. Die Einstellungen zeigen das neben dem Kürzel. Dort
ein anderes wählen.

**Ein Download klappt nicht mehr.**
Webseiten ändern sich oft. Such auf der Seite **Downloads** nach einem Update von yt-dlp.

**Die Benachrichtigungen bleiben leer.**
In den Windows-Einstellungen unter **Datenschutz und Sicherheit > Benachrichtigungen** den Zugriff
erlauben, auch für Desktop-Apps.

**Ein Spiel ruckelt.**
Im Vollbild pausiert NobleDesktop von selbst. Bei randlosen Fenstern hilft der Turbo-Modus.

**Wo steht, was schiefging?**
In `%APPDATA%\NobleDesktop\nobledesktop.log`. Vor dem Weitergeben kurz durchlesen, denn in
Fehlermeldungen können Dateipfade stehen.

---

> [!NOTE]
> **KI-generiert:** Diese Seite hat eine KI (Claude) geschrieben, um Arbeit zu sparen. Sie wird noch überarbeitet und kann Fehler enthalten. Im Zweifel gilt der Code.
