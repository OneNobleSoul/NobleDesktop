# Sicherung und Umzug

Eine Sicherung ist eine einzige ZIP-Datei mit dem, was du in NobleDesktop angelegt hast. Heb sie auf oder
nimm sie mit auf einen neuen PC.

## Sicherung erstellen

1. **Einstellungen > Sicherung** öffnen und auf **Sicherung erstellen** klicken.
2. Anhaken, was mit soll.
3. Mit **Speichern unter** einen Ort wählen, am besten nicht nur auf diesem PC.

| Dabei | Nie dabei |
| --- | --- |
| Einstellungen und aktuelles Aussehen | Kalenderlinks |
| Eigene Looks | Verlauf der Zwischenablage |
| Notizen | Ablage |
| Aufgaben, Gewohnheiten, Erinnerungen, Leseliste | Anmeldungen bei Nachrichtendiensten |
| Pinnwände mit Bildern | Downloads |
| Eigene Hintergründe und Fotos | Spielzeit |
| Eigene Widgets | |
| Arbeitsbereiche | Gespeicherte Bildschirmfotos |
| Textbausteine | |

Spielprofile gehören zu den Einstellungen, die Leckerli des Begleiters zu den Aufgaben. Erstellst du die Sicherung
beim Spielen, steht dein eigener Look darin und nicht der vom Spielprofil.

Sind Hintergründe und Fotos zusammen größer als 500 MB, fehlt dort anfangs der Haken. Mehr als 4 GB passen
nicht in eine Sicherung.

**Die Datei ist nicht verschlüsselt.** Wer sie hat, kann deine Notizen und Textbausteine lesen. Willst du sie
in der Cloud oder auf einem Stick ablegen, pack sie vorher mit einem Passwort ein, zum Beispiel mit 7-Zip.
Vor dem Einspielen packst du sie wieder aus.

Für ein Skript oder die Aufgabenplanung gibt es einen Befehl, siehe [[Tastenkürzel-und-Befehle]].

## Sicherung einspielen

1. **Einstellungen > Sicherung** öffnen, auf **Sicherung einspielen** klicken und die Datei wählen.
2. Anhaken, was du übernehmen willst.
3. Die Art wählen:
   - **Ergänzen:** Was hier schon da ist, bleibt. Bei Notizen, Pinnwänden und Textbausteinen gewinnt
     die neuere Fassung. Einstellungen werden immer ganz übernommen.
   - **Ersetzen:** Die gewählten Bereiche werden ausgetauscht. Was nur auf diesem PC ist, ist danach weg.
     Gesammelte Leckerli bleiben trotzdem.
4. Die Liste **Gut zu wissen** lesen.
5. Auf **Einspielen und neu starten** klicken. NobleDesktop startet kurz neu.

Unter **Gut zu wissen** steht, was sich auf diesem PC ändert und was in der Datei fehlt. Zum Beispiel:

- Funktionen, das Wetter oder Nachrichtendienste werden eingeschaltet.
- Turbo schließt bestimmte Programme, oder der Wächter darf Tabs schließen.
- Passwörter werden in der Zwischenablage gespeichert.
- Die Windows-Taskleiste oder die Desktop-Symbole werden ausgeblendet.
- Windows bekommt einen anderen Mauszeiger.
- Eigene Widgets von anderen sind dabei.
- Arbeitsbereiche sind dabei, die vor dem ersten Start fragen.

Spiel nur Dateien ein, denen du traust.

Vier Dinge bleiben so, wie sie auf diesem PC sind: ob NobleDesktop mit Windows startet, ob es nach
Updates sucht, der Diskret-Modus und deine vorhandenen Nachrichtendienste.

## Auf einen neuen PC umziehen

1. Auf dem alten PC eine Sicherung erstellen und die Datei kopieren.
2. Auf dem neuen PC NobleDesktop installieren.
3. Im ersten Schritt der Einrichtung auf **Ich habe eine Sicherung** klicken und die Datei wählen.

Übernimmst du dabei die Einstellungen, entfällt der Rest der Einrichtung. NobleDesktop sucht dann nicht von
allein nach Updates, bis du es unter **Einstellungen > Allgemein** einschaltest.

Danach noch von Hand:

- Kalender neu verbinden
- bei Nachrichtendiensten neu anmelden
- Arbeitsbereiche prüfen und freigeben. Ihre Tastenkürzel vergibst du neu

Pfade in deine eigenen Ordner passen auch, wenn du auf dem neuen PC anders heißt. Fehlen dort Programme
oder Ordner, sagt dir NobleDesktop das nach dem Einspielen.

## Rückgängig

Der Stand vor dem Einspielen bleibt 30 Tage auf dem PC. So lange steht unter **Einstellungen > Sicherung**
der Knopf **Rückgängig machen**. Auch das lässt sich wieder umkehren, mit **Doch wieder einspielen**.

Der alte Stand braucht Platz und enthält auch, was du seitdem gelöscht hast. **Jetzt löschen** entfernt ihn
sofort. Danach gibt es kein Zurück mehr.

Steht dort **Noch nicht eingespielt**, hat Windows eine Datei nicht freigegeben. Es ist dann alles wie
vorher. NobleDesktop versucht es beim nächsten Start noch einmal.

---

> [!NOTE]
> **KI-generiert:** Diese Seite hat eine KI (Claude) geschrieben, um Arbeit zu sparen. Sie wird noch überarbeitet und kann Fehler enthalten. Im Zweifel gilt der Code.
