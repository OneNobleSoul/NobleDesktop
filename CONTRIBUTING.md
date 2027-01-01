# Mitmachen

Fehler und Ideen gern als Issue, auf Deutsch oder Englisch. Bei Fehlern helfen Windows-Version,
Schritte zum Nachstellen und der Bericht aus **Einstellungen > Sicherung > Problem melden**. Namen und
Pfade sind darin entfernt, lies ihn vor dem Abschicken trotzdem kurz durch.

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
- Keine neuen Netzwerkzugriffe, die niemand verlangt hat. Entweder ist die Einstellung von Anfang an aus,
  oder die Einrichtung fragt danach. Im Backend läuft jede Anfrage über `noble_win::http`.
- Texte gibt es immer auf Deutsch und Englisch. Fehler aus dem Backend übersetzt `toast.svelte.ts`.
- Ins Log kommen keine Titel, Pfade, Adressen oder Texte.
- Tests, die ein echtes Windows brauchen, sind `#[ignore]` und haben `reads_the_real` oder
  `on_real_windows` im Namen. So findet die CI sie.
- Keine fremden Grafiken. Hintergründe, Tiere und Mauszeiger entstehen im Code.

---

> [!NOTE]
> Dieses Dokument hat eine KI (Claude) geschrieben. Es wird noch überarbeitet.
