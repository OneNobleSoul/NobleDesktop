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

Einige Tests brauchen ein echtes Windows oder yt-dlp und laufen nur auf Wunsch:

```bash
cargo test -p noble-win -- --ignored --nocapture reads_the_real
cargo test -p nobledesktop downloads -- --ignored
```

`tools/smoke.ps1` installiert ein Setup, startet die App, macht Screenshots und deinstalliert
wieder. Am besten in einer virtuellen Maschine ausführen.

Die CI führt das auf Windows aus. Ist kein Speicher für Artefakte frei, stehen Setup und Screenshots
als Base64 im Log, siehe `tools/log-files.ps1`.

Die Vorschau im Browser nimmt Parameter an, zum Beispiel
`http://localhost:1420/?view=preview&look=papierwerk&empty` für einen Look ohne Daten.

Das Wiki entsteht aus `docs/wiki`. Änderungen gehören dorthin, sonst überschreibt sie der nächste Lauf.

---

> [!NOTE]
> **KI-generiert:** Diese Seite hat eine KI (Claude) geschrieben, um Arbeit zu sparen. Sie wird noch überarbeitet und kann Fehler enthalten. Im Zweifel gilt der Code.
