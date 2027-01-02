# NobleDesktop

Ein Windows-Desktop, der nach dir aussieht: bewegte Hintergründe, Widgets, Dock, ein Begleiter und
passende Mauszeiger, dazu Werkzeuge für den Alltag. Lokal, ohne Konto, ohne Telemetrie.

> **Testphase.** Es kann noch etwas schiefgehen. Alle Änderungen an Windows lassen sich mit
> `%LOCALAPPDATA%\NobleDesktop\nobledesktop.exe --restore` zurücknehmen.

[English](README.en.md)

![Desktop im Look Nordlicht mit Widgets, Dock und Polarfuchs](docs/bilder/desktop.jpg)

| | |
| --- | --- |
| ![Desktop im Look Papierwerk mit Papier-Widgets](docs/bilder/papierwerk.jpg) | ![Hauptfenster mit der Look-Galerie](docs/bilder/looks.jpg) |

*Browser-Vorschau mit Beispieldaten, Looks „Nordlicht“ und „Papierwerk“.*

## Was drin ist

- **24 Looks**, die Hintergrund, Farben, Glasoberfläche, Effekte, Begleiter, Mauszeiger, Dock und
  Widgets gemeinsam wechseln, auch nach Zeitplan. Eigene Looks lassen sich speichern und teilen.
- **Live-Hintergründe** als Shader, dazu eigene Bilder und Videos. Sie pausieren bei verdeckenden
  Fenstern, Spielen und im Akkubetrieb.
- **Widgets** für Zeit, Wetter, Aufgaben, Gewohnheiten, Medien, System und mehr. Eigene baust du aus
  HTML, CSS und JavaScript.
- **Dock**, das die Taskleiste ersetzen kann, auf Wunsch auf jedem Bildschirm, mit
  Schnelleinstellungen für WLAN, Ton und Helligkeit.
- **Insel** am oberen Bildschirmrand: Musik, Songtext, Anrufe, Termine, Nachrichten und Timer.
- **Arbeitsbereiche**, die mit einem Klick Programme öffnen und ihre Fenster anordnen.
- **Notizen und Kalender:** die Woche planen, Termine aus Google, Outlook, iCloud oder Nextcloud
  daneben sehen und Videotreffen mit einem Klick beitreten.
- **Pinnwand** zum Bildersammeln und Zeichnen, mit Freistellen auf dem eigenen PC.
- **Begleiter:** Katzen, Füchse, Shiba, Kaninchen und Roter Panda laufen über deine Fenster und von
  Bildschirm zu Bildschirm, spielen Ball und tragen Hüte, auf Wunsch zu zweit. Fokus und Gewohnheiten
  bringen Leckerli und damit neue Hüte und Spielsachen.
- **Spiele:** Spielzeit und Pausen, Profile mit eigenem Look und leiseren Programmen je Spiel, eine
  Ansicht für den zweiten Bildschirm, dazu Fadenkreuze, Empfindlichkeits-Rechner und Agenten-Würfel für
  VALORANT.
- **Fokus:** Timer, Sprints für ADHS, Ablenkungsschutz und Webseiten-Blocker.
- **Diskret-Modus**, der die Fenster von NobleDesktop aus Aufnahmen und geteilten Bildschirmen
  heraushält. Ein paar Dinge [bleiben sichtbar](docs/wiki/Diskret-Modus.md).
- **Werkzeuge:** Dateisuche, Bildschirmfotos mit Pfeilen und Schwärzen, Text vom Bildschirm kopieren,
  Textbausteine mit Platzhaltern, verschlüsselter Zwischenablage-Verlauf, Dateiablage, Lautstärke je
  Programm, Bildschirmaufnahme, Downloads mit yt-dlp, Aufräumen, Speicherplatz, Deinstallieren,
  Nachtlicht und Turbo-Modus.
- **Sicherung** aller Einstellungen und Inhalte in einer Datei, zum Aufheben oder für einen neuen PC.

Was du nicht brauchst, schaltest du unter **Einstellungen > Funktionen** aus.

## Installieren

Windows 10 (ab 1809) oder 11, 64 Bit. Setup von der Seite
[Releases](https://github.com/OneNobleSoul/NobleDesktop/releases) laden und starten.
Administratorrechte sind nicht nötig. Das Setup ist nicht signiert, deshalb warnt Windows beim ersten Start.

## Was ins Internet geht

Nichts verlässt den PC außer:

- Wetter bei Open-Meteo und Liedtexte bei lrclib.net, beide anfangs aus
- die Frage nach einer neuen Version bei GitHub, die Einrichtung fragt dich danach
- Abrufe der Kalenderlinks, die du selbst einträgst
- Nachrichtendienste und Webseiten, die du öffnest, Downloads, die du startest, und Links, die du anklickst

## Mehr

- [Handbuch](docs/wiki/Home.md)
- [Datenschutz und Sicherheit](docs/wiki/Datenschutz-und-Sicherheit.md)
- [Mitmachen](CONTRIBUTING.md) und [Architektur](docs/ARCHITECTURE.md)
- [Lizenz: MIT](LICENSE), [Lizenzen der Bestandteile](THIRD_PARTY.md)

---

> [!NOTE]
> Diese Seite und das Handbuch hat eine KI (Claude) geschrieben, um Arbeit zu sparen. Beides wird noch überarbeitet.
