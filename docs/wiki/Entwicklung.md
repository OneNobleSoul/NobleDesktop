# Entwicklung

Die Architektur steht in
[docs/ARCHITECTURE.md](https://github.com/OneNobleSoul/NobleDesktop/blob/main/docs/ARCHITECTURE.md).

```bash
npm ci
npm run dev        # Vorschau im Browser mit simuliertem Desktop: http://localhost:1420
npm run check      # Typen
npm test           # UI-Tests
cargo test --workspace
npm run tauri dev  # die echte App, unter Windows
npm run tauri build
```

Gebraucht werden Node 22, Rust (stable) und unter Windows die Visual Studio Build Tools mit C++.

Das kleine Programm der Websperre (`crates/noble-hosts`) baut `src-tauri/build.rs` mit. Ein eigener
Schritt ist nicht nötig.

## Tests auf Wunsch

Einige Tests brauchen ein echtes Windows, einen Bildschirm oder yt-dlp. Sie laufen nur, wenn man sie
ausdrücklich startet:

```bash
# Windows. Diese Tests haben reads_the_real oder on_real_windows im Namen.
cargo test -p noble-win -- --ignored --nocapture --test-threads=1 reads_the_real on_real_windows
cargo test -p nobledesktop -p noble-hosts -- --ignored --nocapture --test-threads=1 reads_the_real on_real_windows
# mit installiertem yt-dlp
cargo test -p nobledesktop downloads -- --ignored
# Linux: startet das echte Programm einmal
xvfb-run -a dbus-run-session -- cargo test -p nobledesktop --test start -- --ignored
```

Ein Teil davon ändert etwas in Windows, der Test der Websperre zum Beispiel die `hosts`-Datei. Nimm dafür
eine virtuelle Maschine.

Das gilt auch für `tools/smoke.ps1`. Das Skript installiert ein Setup, startet die App, macht Screenshots und
deinstalliert wieder. Die Prüfungen einzelner Funktionen liegen in `tools/smoke`, eine Datei je Funktion.

## CI

Der Job „Start“ prüft unter Linux, ob die App überhaupt startet. Der Job „Windows“ baut das Setup und lässt
`tools/smoke.ps1` laufen. Das Skript schreibt am Ende immer seinen Bericht und das Log der App, auch nach einem
unerwarteten Fehler. Die Screenshots stehen auch als Base64 im Log, das Setup nur, wenn kein Speicher für
Artefakte frei ist. Wie man sie zurückholt, steht in `tools/log-files.ps1`.

Den Satz, dass eigene Widgets keinen Zugang zum Internet bekommen, trägt der Test
`nothing_leaves_a_widget_on_real_windows`. Schlägt er fehl, muss der Satz aus App und Wiki verschwinden.

## Veröffentlichen

Jeder Merge in `main` baut ein Release (`.github/workflows/release.yml`): Version bestimmen, testen,
Setup bauen, installieren und ausprobieren, veröffentlichen. Schlägt etwas davon fehl, erscheint nichts.

- Die letzte Stelle der Version zählt von selbst hoch, zum Beispiel von 0.1.0 auf 0.1.1. Für einen
  größeren Schritt die Version in `package.json` und `Cargo.toml` erhöhen.
- Änderungen nur an `docs`, `.github` oder Markdown-Dateien im Hauptordner lösen kein Release aus. Von
  Hand geht es unter **Actions > Release > Run workflow**.
- `[skip ci]` in der Nachricht des Merges verhindert das Release.
- Die App installiert Updates nur, wenn sie deren Signatur prüfen kann. Dafür gehören der öffentliche
  Schlüssel in `src-tauri/update-key.pub` und der geheime als `TAURI_SIGNING_PRIVATE_KEY` in die Secrets des
  Repositorys, mit Passwort auch `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`. Ohne beide Schlüssel verweist die App
  auf die Downloadseite.

## Vorschau und Wiki

Die Vorschau im Browser nimmt Parameter an, zum Beispiel
`http://localhost:1420/?view=preview&look=papierwerk&empty` für einen Look ohne Daten.

Das Wiki entsteht aus `docs/wiki`. Änderungen gehören dorthin, sonst überschreibt sie der nächste Lauf.

---

> [!NOTE]
> **KI-generiert:** Diese Seite hat eine KI (Claude) geschrieben, um Arbeit zu sparen. Sie wird noch überarbeitet und kann Fehler enthalten. Im Zweifel gilt der Code.
