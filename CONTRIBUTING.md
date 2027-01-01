# Mitmachen

Fehler und Ideen gern als Issue, auf Deutsch oder Englisch. Bei Fehlern helfen Windows-Version,
Schritte zum Nachstellen und `%APPDATA%\NobleDesktop\nobledesktop.log`. Prüfe das Log vorher auf
private Dateipfade.

## Entwickeln

```bash
npm ci
npm run dev          # Vorschau im Browser, auch ohne Windows
npm run tauri dev    # die echte App
```

Vor einem Pull Request:

```bash
npm run check && npm test
cargo fmt --all && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace
```

## Regeln

- Der Aufbau steht in [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md).
- Jede Änderung an Windows kommt vorher ins Wiederherstellungsprotokoll und muss rückgängig zu machen sein.
- Keine neuen Netzwerkzugriffe ohne Einstellung, die von Anfang an aus ist.
- Texte gibt es immer auf Deutsch und Englisch.
- Keine fremden Grafiken. Hintergründe, Tiere und Mauszeiger entstehen im Code.

---

> [!NOTE]
> Dieses Dokument hat eine KI (Claude) geschrieben. Es wird noch überarbeitet.
