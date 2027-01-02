# Fokus

Timer, Wächter, Erinnerungen, Gewohnheiten und Nachtlicht liegen auf der Seite **Fokus**. Die Websperre
hat eine eigene Seite.

## Timer

| Modus | Gedacht für | Am Anfang eingestellt |
| --- | --- | --- |
| Pomodoro | Arbeitsphasen mit kurzen und langen Pausen | 25 Minuten, 5 Pause, nach 4 Runden 15 |
| Sprint | sehr kurze Runden, etwa bei ADHS oder wenn der Anfang schwerfällt | 10 Minuten, 3 Pause |
| Tief | eine lange Phase ohne Unterbrechung | 90 Minuten |

Unter **Zeiten anpassen** änderst du die Minuten. Für Phasen, die bis zum Ende laufen, sammelst du Leckerli, siehe
[[Begleiter]].

## Gewohnheiten

Unter **Gewohnheiten** legst du fest, was du täglich tun willst und wie oft. Abhaken geht dort und im
Widget. Heute unterbricht eine Serie erst, wenn der Tag vorbei ist.

Das Wasser-Widget ist auch eine Gewohnheit. In seinen Einstellungen wählst du die Größe deines Glases, von
200 ml bis 1 Liter. Es beginnt mit rund zwei Litern am Tag. Dein eigenes Ziel in Gläsern stellst du unter
**Gewohnheiten** ein.

## Wächter

Der Wächter erkennt Ablenkungen am Fenstertitel oder am Programm. Er ist aus, bis du ihn einschaltest. Der
Begleiter warnt zuerst. Was danach passiert, stellst du unter **Wenn du abschweifst** ein: nur der Hinweis,
das Fenster minimieren oder den Browser-Tab schließen.

## Websperre

Die Websperre blockiert Webseiten in jedem Browser, auch wenn NobleDesktop nicht läuft.

1. Im Hauptfenster auf die Seite **Websperre** gehen.
2. Eine Vorlage anklicken, zum Beispiel **Soziale Netze**, oder eigene Adressen eintragen.
3. Auf **Liste sperren** klicken. Später heißt der Knopf **Übernehmen**.
4. Windows fragt nach Administratorrechten. Bestätigen.
5. Offene Tabs neu laden.

**Alles freigeben** hebt die Sperre auf. Deine Liste bleibt dabei stehen.

Die Sperre steht in der `hosts`-Datei von Windows. Nur ein Administrator darf sie ändern, deshalb kommt
die Frage jedes Mal. NobleDesktop selbst bekommt diese Rechte nicht. Ein kleines Programm schreibt die Liste
und beendet sich gleich wieder. Es ändert nur den eigenen Abschnitt der Datei.

### Die Frage von Windows

Windows nennt den Herausgeber unbekannt, denn das kleine Programm ist nicht signiert. Klick auf
„Weitere Details“ und vergleiche den Pfad:

| Wann | Dieser Pfad muss dort stehen |
| --- | --- |
| beim ersten Mal | `%LOCALAPPDATA%\NobleDesktop\helper\nobledesktop-hosts.exe`, ausgeschrieben mit deinem Benutzerordner |
| danach | `C:\Program Files\NobleDesktop\nobledesktop-hosts.exe` |

Steht dort etwas anderes, lehn ab. Lehn auch ab, wenn du gerade nichts an der Websperre geändert hast.

Beim ersten Mal kopiert sich das Programm in den zweiten Ordner. Den kann kein Programm ohne
Administratorrechte ändern. Nach einem Update kann noch einmal der erste Pfad erscheinen. Welche Gefahr beim
ersten Mal bleibt, steht unter [[Datenschutz-und-Sicherheit]].

Das Programm bleibt liegen, auch wenn nichts gesperrt ist. **Alles zurücksetzen** unter
**Einstellungen > Sicherung** und die Deinstallation entfernen es.

### Grenzen

- Browser mit eigenem verschlüsseltem DNS können die Sperre umgehen. Lädt eine Seite trotzdem, schalte
  dort „Sicheres DNS“ aus.
- Virenscanner achten auf die `hosts`-Datei. Sie können warnen oder die Änderung verhindern.

## Nachtlicht

Das Nachtlicht färbt den Bildschirm wärmer: sofort, nach Uhrzeit oder bei Sonnenuntergang. Es ist
unabhängig vom Nachtlicht in Windows. Schalte nur eines von beiden ein.

---

> [!NOTE]
> **KI-generiert:** Diese Seite hat eine KI (Claude) geschrieben, um Arbeit zu sparen. Sie wird noch überarbeitet und kann Fehler enthalten. Im Zweifel gilt der Code.
