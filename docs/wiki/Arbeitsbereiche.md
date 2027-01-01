# Arbeitsbereiche

> [!NOTE]
> **KI-generiert:** Diese Seite hat eine KI (Claude) geschrieben, um Arbeit zu sparen. Sie wird noch überarbeitet und kann Fehler enthalten. Im Zweifel gilt der Code.

Ein Arbeitsbereich öffnet mit einem Klick Programme, Ordner und Webseiten, schiebt die Fenster an
ihren Platz und wechselt auf Wunsch den Look.

## Anlegen

Fenster so anordnen, wie sie später stehen sollen, dann im Hub unter **Arbeitsbereiche** auf
**Jetzige Anordnung merken**. Die Liste zeigt alle offenen Fenster, minimierte sind nicht angehakt.
Die Titel der Fenster stehen nur zur Auswahl da und werden nicht gespeichert.

Mit **Selbst zusammenstellen** geht es auch ohne offene Fenster. Beim Bearbeiten lassen sich Name,
Platz, Bildschirm, Startparameter, Look und Tastenkürzel ändern.

| Grenze | Wert |
| --- | --- |
| Arbeitsbereiche | 20 |
| Einträge je Arbeitsbereich | 30 |

## Starten

| Weg | So geht es |
| --- | --- |
| Hub | **Starten** |
| Dock | vorher mit der Stecknadel anheften |
| Suche | Name eintippen |
| Tastenkürzel | im Arbeitsbereich festlegen |
| Kommandozeile | `nobledesktop --workspace <Name>` |

Was schon offen ist, wird nur verschoben und nicht noch einmal gestartet. Davon gibt es zwei Ausnahmen:

- Webseiten öffnen sich immer, im Standardbrowser.
- Nennen die Startparameter eine Datei oder einen Ordner, zählt ein offenes Fenster nur, wenn sein
  Titel den Namen enthält oder es beim letzten Start dazugehörte. Sonst würde ein Editor mit einem
  anderen Projekt verschoben.

Auf das Fenster eines Programms wartet NobleDesktop bis zu 30 Sekunden. Was dann fehlt, steht im Hub.

**Rückgängig** bringt Fenster und Look dahin zurück, wo sie vor dem Start waren. Gestartete Programme
bleiben offen. Nach einem Neustart von NobleDesktop geht das nicht mehr.

## Mehrere Bildschirme

Ein Platz gehört zu einem Bildschirm und ist ein Anteil seiner Fläche, passt also auch nach einem
Wechsel von Auflösung oder Skalierung. Fehlt der Bildschirm, kommt das Fenster auf einen anderen.

## Arbeitsbereiche aus einer Datei

Ein Arbeitsbereich, der aus einer Datei kommt, startet nichts von allein. Vor dem ersten Start zeigt
NobleDesktop jedes Programm mit ganzem Pfad und allen Startparametern und fragt nach. Ein
Tastenkürzel aus der Datei wird nicht übernommen.

## Was nicht geht

| Fall | Grund |
| --- | --- |
| Programme mit Administratorrechten verschieben | Windows erlaubt es nicht |
| Fenster auf anderen virtuellen Desktops | NobleDesktop sieht nur den aktuellen |
| Web-Apps eines Browsers | sie zählen als Fenster des Browsers |
| Tabs in Browser, Explorer oder Editor | gemerkt wird das Fenster, nicht der Inhalt |
