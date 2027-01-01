# Eigene Widgets

> [!NOTE]
> **KI-generiert:** Diese Seite hat eine KI (Claude) geschrieben, um Arbeit zu sparen. Sie wird noch überarbeitet und kann Fehler enthalten. Im Zweifel gilt der Code.

Ein eigenes Widget ist eine kleine Webseite in einer Datei mit der Endung `.noblewidget`. Du kannst
solche Dateien von anderen öffnen oder selbst eine bauen. Dafür reichen HTML, CSS und JavaScript.

## Widgets von anderen

Im Hauptfenster unter **Widgets** auf **Datei öffnen** klicken oder die Datei auf die Seite ziehen. Vor dem
Hinzufügen zeigt NobleDesktop Namen, Version und Autor. Der Autor steht nur in der Datei, geprüft hat
ihn niemand.

NobleDesktop gibt eigenen Widgets keinen Zugang zum Internet, zu deinen Dateien und zur
Zwischenablage. Was sie sehen und können:

- Farben, Schriften und Sprache deines Desktops und ihre eigenen Einstellungen
- was jede Webseite sieht, etwa Zeitzone, Größe des Bildschirms und Version des Browsers
- die Maus, aber nur über ihrer eigenen Fläche
- rechnen und zeichnen. Ein schlecht gemachtes Widget kann so Strom kosten und den PC bremsen

Ein Widget, das nicht mehr reagiert oder zu viel auf einmal will, hält NobleDesktop an. Auf seinem
Platz steht dann der Grund, und **Neu laden** startet es noch einmal.

Eigene Widgets brauchen WebView2 152 oder neuer. Windows aktualisiert es normalerweise von selbst.

## Das erste eigene Widget

Lege einen Ordner mit zwei Dateien an.

`widget.json`:

```json
{
  "format": 1,
  "id": "hallo",
  "name": "Hallo",
  "version": "1.0",
  "size": { "w": 240, "h": 160 },
  "options": [
    { "key": "name", "type": "text", "label": "Name", "default": "Welt" }
  ]
}
```

`index.html`:

```html
<!doctype html>
<meta charset="utf-8">
<style>
  body { display: grid; place-content: center; height: 100vh; margin: 0; color: var(--text); font: 600 24px var(--font); }
</style>
<p></p>
<script src="/noble-1.js"></script>
<script type="module">
  noble.on('state', ({ options }) => {
    document.querySelector('p').textContent = `Hallo ${options.name}`;
  });
</script>
```

1. Im Hauptfenster unter **Widgets** auf **Ordner testen** klicken und den Ordner wählen.
2. **Hinzufügen**, dann **Auf den Desktop**.
3. Etwas ändern und in der Liste auf **Neu laden** klicken. Fehler im Code stehen rot auf dem Widget.
4. Mit **Weitergeben** wird aus dem Ordner eine Datei für andere.

**Neu laden** gibt es, bis NobleDesktop beendet wird. Danach den Ordner noch einmal öffnen.

Ein größeres Beispiel ist die
[Sanduhr](https://github.com/OneNobleSoul/NobleDesktop/tree/main/examples/widgets/sanduhr). Sie hat
Einstellungen, reagiert auf einen Klick und merkt sich, wann sie umgedreht wurde.

## widget.json

| Feld | Inhalt |
| --- | --- |
| `format` | immer `1` |
| `id` | 1 bis 48 Zeichen aus `a-z`, `0-9` und `-`. Eine Datei mit derselben `id` ersetzt das alte Widget |
| `name` | 1 bis 60 Zeichen |
| `version` | 1 bis 20 Zeichen, etwa `1.0` |
| `size` | Größe am Anfang, `w` von 80 bis 1200 und `h` von 80 bis 960 |
| `min`, `max` | kleinste und größte Größe, sonst die Hälfte und das Doppelte |
| `description` | bis 300 Zeichen |
| `author` | bis 60 Zeichen |
| `surface` | `false` startet ohne den Hintergrund des Looks. Umschalten kann man ihn immer |
| `options` | bis zu 12 Einstellungen |

Texte dürfen in zwei Sprachen dastehen: `{ "de": "Sanduhr", "en": "Hourglass" }`.

### Einstellungen

Jede braucht `key`, `type`, `label` und `default`. Das Feld dazu zeigt NobleDesktop, das Widget
bekommt nur den Wert.

| `type` | Wert | Dazu |
| --- | --- | --- |
| `text` | eine Zeile Text | |
| `lines` | mehrere Zeilen Text | `hint`, eine kurze Erklärung |
| `toggle` | `true` oder `false` | |
| `number` | ganze Zahl | `min` und `max` |
| `choice` | einer der Werte | `options`, eine Liste aus `value` und `label` |
| `date` | `2027-12-24` oder leer | |
| `timezone` | `Europe/Berlin` oder leer | |

Mit `"when": { "key": "art", "value": "eigene" }` erscheint eine Einstellung nur, solange eine
Auswahl (`choice`) diesen Wert hat. Die Auswahl muss weiter oben stehen.

## noble-1.js

Jede `index.html` muss `/noble-1.js` laden. Danach gibt es `noble`:

| Aufruf | Zweck |
| --- | --- |
| `noble.on('state', fn)` | ruft `fn` mit dem Zustand auf, sofort und nach jeder Änderung |
| `noble.on('store', fn)` | ruft `fn` mit dem auf, was gespeichert ist, oder mit `null` |
| `noble.save(wert)` | speichert einen Wert, der in JSON passt, höchstens 16 KB |
| `noble.state` | der letzte Zustand |

Im Zustand steht:

| Feld | Inhalt |
| --- | --- |
| `options` | die Einstellungen |
| `language` | `de` oder `en` |
| `scheme` | `dark` oder `light` |
| `paused` | `true`, wenn niemand den Desktop sieht oder Strom gespart wird. Dann Uhren und Animationen anhalten |
| `theme` | alle Farben und Schriften als Text, etwa `theme['--accent']` |
| `instance` | Kennung dieses Platzes auf dem Desktop |

Der gespeicherte Wert gilt für alle Plätze desselben Widgets. Speichert einer, bekommen die anderen
`store`. Er kommt immer vor dem ersten `state` und bleibt bei einer neuen Version erhalten.

### Farben und Schriften

Sie stehen als CSS-Variablen bereit und ändern sich mit dem Look:

| Variable | Zweck |
| --- | --- |
| `--text`, `--muted` | Text und leiser Text |
| `--accent`, `--accent2` | Akzentfarben |
| `--on-accent` | Text auf `--accent` |
| `--bg`, `--surface` | Hintergrund und Fläche |
| `--radius` | Rundung der Ecken |
| `--font`, `--font-display` | Schrift für Text und für Überschriften |

Für halb durchsichtige Farben gibt es `--text-rgb`, `--bg-rgb`, `--surface-rgb`, `--accent-rgb` und
`--accent2-rgb`: `rgb(var(--text-rgb) / 0.2)`. Der Hintergrund der Seite bleibt durchsichtig, solange
du keinen setzt.

### Maus

Klicken, Ziehen und Scrollen kommen als normale Ereignisse an: `click`, `pointerdown`, `pointermove`,
`pointerup`, `pointercancel` und `wheel`. Drei Dinge sind anders als im Browser:

- Statt `:hover` bekommen Knöpfe und Links das Attribut `data-hover`. Andere Elemente bekommen es mit
  `data-click`, die ganze Seite (`html`) hat es, solange die Maus über dem Widget ist.
- Es gibt keine Tastatur. Textfelder, Auswahllisten und Schieberegler des Browsers gehen deshalb nicht.
- Die rechte Maustaste und langes Drücken gehören dem Desktop.

## Grenzen

| Was | Grenze |
| --- | --- |
| Datei | 2 MB gepackt, 4 MB entpackt, 64 Dateien, 4 Ordner tief |
| Dateiarten | `html`, `css`, `js`, `json`, `svg`, `png`, `jpg`, `jpeg`, `webp`, `gif`, `woff2`, `txt`, `md` |
| Vorschaubild | `preview.png`, `.webp` oder `.jpg` bis 256 KB und 2048 Pixel je Seite |
| Installierte Widgets | 32 |
| Start | 15 Sekunden |
| Antworten | Wer zweimal nacheinander 5 Sekunden lang nicht reagiert, wird angehalten |
| Dateien laden | 300 in 10 Sekunden |

Das Vorschaubild steht in der Galerie und in der Frage vor dem Hinzufügen. Gut passt das Format von
`size`, mit eigenem Hintergrund.

Nicht möglich sind Anfragen ins Internet, auch nicht mit `fetch` an eigene Dateien, weitere Seiten,
Rahmen (`iframe`), Worker, `localStorage`, Dialoge wie `alert`, Ton und der Wechsel auf eine andere
Seite. Daten gehören deshalb in eine `.js`-Datei.

## Wenn etwas nicht klappt

| Meldung | Abhilfe |
| --- | --- |
| In widget.json stimmt etwas nicht | Dahinter steht das Feld, das gemeint ist |
| index.html bindet /noble-1.js nicht ein | `<script src="/noble-1.js"></script>` einfügen, mit dem Schrägstrich |
| Diese Art von Datei ist nicht erlaubt | Die Datei aus dem Ordner nehmen. Was mit einem Punkt beginnt, wird übersprungen |
| Dieses Widget ist nicht gestartet | `/noble-1.js` kam nicht an die Reihe. Es muss vor den eigenen Skripten stehen |
| Dieses Widget reagiert nicht mehr | Eine Schleife läuft endlos oder zu lange |
| Dieses Widget wollte zu viel auf einmal | Zu viele Dateien oder Nachrichten in kurzer Zeit |
| Dieses Widget hat seine Seite verlassen | Ein Link oder `location` öffnet eine andere Seite |
| Nur „Script error.“ steht auf dem Widget | Die eigenen Skripte mit `type="module"` laden, dann steht dort der ganze Fehler |
