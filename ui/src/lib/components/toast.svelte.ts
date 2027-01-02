import { translator } from '../state/i18n.svelte';

export interface Toast { id: number; text: string; tone: 'info' | 'error'; action?: { label: string; run: () => void } }

export const toasts = $state<Toast[]>([]);
let next = 1;

export function toast(text: string, options: { tone?: Toast['tone']; action?: Toast['action']; ms?: number } = {}): void {
  const id = next++;
  toasts.push({ id, text, tone: options.tone ?? 'info', action: options.action });
  setTimeout(() => dismiss(id), options.ms ?? (options.action ? 8000 : 4000));
}

export function dismiss(id: number): void {
  const i = toasts.findIndex((t) => t.id === id);
  if (i >= 0) toasts.splice(i, 1);
}

/**
 * The backend reports in English. These are the messages people can run into in daily use, word for word.
 * `forms` leads other spellings here.
 */
const known = {
  'only available on Windows': ['Das geht nur unter Windows.', 'This only works on Windows.'],
  'this only works in the main window': ['Das geht nur im Fenster von NobleDesktop.', 'This only works in the window of NobleDesktop.'],
  'access denied': ['Windows hat den Zugriff verweigert.', 'Windows denied access.'],
  'the disk is full': ['Der Datenträger ist voll.', 'The disk is full.'],
  'the file is in use': ['Die Datei wird gerade von einem anderen Programm benutzt.', 'The file is being used by another program.'],
  'not found': ['Das gibt es nicht mehr.', 'This no longer exists.'],
  'nothing to undo': ['Es gibt nichts zum Zurücknehmen.', 'There is nothing to undo.'],

  'a program with a changed volume is not running': [
    'Ein Programm mit geänderter Lautstärke läuft gerade nicht. Sobald es wieder Ton ausgibt, stellt NobleDesktop sie zurück.',
    'A program with a changed volume is not running. NobleDesktop puts it back once it plays sound again.',
  ],
  'nothing is playing': ['Gerade läuft nichts.', 'Nothing is playing.'],
  'the media player does not support this': ['Das kann dieser Player nicht.', 'This player cannot do that.'],
  'the uninstaller of this program is missing': ['Das Deinstallationsprogramm fehlt.', 'The uninstaller is missing.'],
  'Windows does not let apps switch radios': ['Windows lässt das nicht zu. Schalte es in den Windows-Einstellungen um.', 'Windows does not allow this. Switch it in the Windows settings.'],
  'the radio is switched off on the device itself': ['Das ist am Gerät selbst ausgeschaltet, mit einem Schalter oder dem Flugzeugmodus.', 'This is switched off on the device itself, with a switch or airplane mode.'],
  'no screen lets apps change its brightness': ['Dieser Bildschirm lässt seine Helligkeit nur an seinen eigenen Tasten ändern.', 'The brightness of this screen can only be changed with its own buttons.'],
  'Windows did not change the microphone': ['Windows hat das Mikrofon nicht umgeschaltet.', 'Windows did not switch the microphone.'],
  'a muted microphone is not plugged in': ['Ein stummes Mikrofon ist nicht angeschlossen. Sobald du es ansteckst, geht es wieder an.', 'A muted microphone is not connected. It is switched on again as soon as you plug it in.'],
  'this PC does not support sleep': ['Dieser PC kann nicht in den Energiesparmodus.', 'This PC does not support sleep.'],
  'this is not a picture that can be read': ['Dieses Bildformat lässt sich nicht lesen.', 'This kind of picture cannot be read.'],
  'the picture is too large': ['Das Bild ist zu groß.', 'The picture is too large.'],
  'the picture is already too large to be enlarged': ['Das Bild ist schon so groß, dass es nicht weiter vergrößert wird.', 'The picture is already too large to be enlarged further.'],
  'there is no subject to be found in the picture': ['Auf dem Bild ist kein klares Motiv zu erkennen.', 'There is no clear subject in this picture.'],
  'this is not a web address': ['Das ist keine Webadresse. Sie sieht zum Beispiel so aus: example.org', 'This is not a web address. One looks like this: example.org'],
  'the file of this board is damaged': ['Die Datei dieser Pinnwand ist beschädigt.', 'The file of this board is damaged.'],

  // Companion
  'the companion is switched off': ['Der Begleiter ist ausgeschaltet.', 'The companion is switched off.'],
  'the companion is resting': ['Dein Begleiter ruht gerade. Das tut er im Akkubetrieb, im Turbo, während eines Spiels im Vollbild und wenn ihn ein Fenster ganz verdeckt.', 'Your companion is resting. It does so on battery, in turbo, during a fullscreen game and while a window covers it completely.'],

  // Own widgets
  'this is not a widget file': ['Das ist keine Widget-Datei.', 'This is not a widget file.'],
  'the widget is too large': ['Das Widget ist zu groß. Erlaubt sind 2 MB gepackt, 4 MB entpackt und 64 Dateien.', 'The widget is too large. It may have 2 MB packed, 4 MB unpacked and 64 files.'],
  'widget.json is missing': ['Die Datei widget.json fehlt.', 'The file widget.json is missing.'],
  'index.html is missing': ['Die Datei index.html fehlt.', 'The file index.html is missing.'],
  'index.html does not load /noble-1.js': ['index.html bindet /noble-1.js nicht ein.', 'index.html does not load /noble-1.js.'],
  'this widget needs a newer version of NobleDesktop': ['Dieses Widget braucht eine neuere Version von NobleDesktop.', 'This widget needs a newer version of NobleDesktop.'],
  '32 widgets are installed already': ['Mehr als 32 eigene Widgets gehen nicht. Entferne zuerst eins.', 'There can be at most 32 custom widgets. Remove one first.'],
  'the id has changed': ['Die id in widget.json hat sich geändert. Öffne den Ordner neu.', 'The id in widget.json has changed. Open the folder again.'],
  'the file is in a network': ['Die Datei liegt in einem Netzwerk. Kopiere sie zuerst auf diesen PC.', 'The file is in a network. Copy it to this PC first.'],
  'the data of a widget may have 16 KB': ['Ein Widget darf höchstens 16 KB speichern.', 'A widget may store at most 16 KB.'],

  // Discreet mode and text from the screen
  'discreet mode needs Windows 10 version 2004': ['Der Diskret-Modus braucht Windows 10 ab Version 2004.', 'Discreet mode needs Windows 10 version 2004 or later.'],
  'discreet mode does not work over Remote Desktop': ['Über Remotedesktop geht der Diskret-Modus nicht.', 'Discreet mode does not work over Remote Desktop.'],
  'the last picture is less than a second old': ['Warte kurz und versuch es noch einmal.', 'Wait a moment and try again.'],
  'no language for text recognition is installed': ['In Windows ist keine Sprache mit Texterkennung installiert.', 'No language with text recognition is installed in Windows.'],
  'the text is empty or too long': ['Der Text ist leer oder zu lang.', 'The text is empty or too long.'],

  // Screenshots and text snippets
  'the picture arrived damaged': ['Das Bild ist beschädigt angekommen. Mach ein neues Bildschirmfoto.', 'The picture arrived damaged. Please take a new screenshot.'],
  'the picture is gone': ['Das Bild ist nicht mehr da.', 'The picture is no longer there.'],
  'a picture is not saved': ['Ein Bildschirmfoto ist noch nicht gespeichert. Speichere oder schließe es zuerst.', 'A screenshot is not saved yet. Save or close it first.'],
  'a game fills the screen': ['Während ein Spiel den Bildschirm füllt, geht das nicht.', 'This is not possible while a game fills the screen.'],
  'this is not a file with text snippets': ['Das ist keine Datei mit Textbausteinen.', 'This is not a file with text snippets.'],
  'the file is too large': ['Die Datei ist zu groß.', 'The file is too large.'],
  'the virus scanner has blocked the file': ['Dein Virenschutz hat die Datei gesperrt.', 'Your virus scanner has blocked the file.'],

  // Requests to a server
  'no connection': ['Keine Verbindung zum Server.', 'No connection to the server.'],
  'the server took too long': ['Der Server antwortet nicht rechtzeitig. Versuch es später noch einmal.', 'The server takes too long to answer. Please try again later.'],
  'the connection would not be encrypted': ['Diese Verbindung wäre nicht verschlüsselt. Die Adresse muss mit https:// beginnen.', 'This connection would not be encrypted. The address has to start with https://.'],
  'the certificate of the server is not valid': ['Das Zertifikat des Servers ist ungültig.', 'The certificate of the server is not valid.'],
  'the server leads to another address': ['Der Server leitet auf eine andere Adresse weiter.', 'The server leads to another address.'],
  'the answer is too large': ['Die Antwort des Servers ist zu groß.', 'The answer of the server is too large.'],

  // Calendars and workspaces
  'this appointment has no link to a meeting': ['Dieser Termin hat keinen Link zu einem Treffen.', 'This appointment has no link to a meeting.'],
  unconfirmed: ['Dieser Arbeitsbereich kommt aus einer Datei. Prüfe zuerst, was er startet.', 'This workspace comes from a file. Check first what it starts.'],
  'workspaces are switched off': ['Die Arbeitsbereiche sind ausgeschaltet.', 'Workspaces are switched off.'],
  'another workspace is being set up': ['Es wird gerade schon ein Arbeitsbereich eingerichtet.', 'Another workspace is being set up already.'],
  'there are 20 workspaces already': ['Mehr als 20 Arbeitsbereiche gehen nicht. Lösche zuerst einen.', 'There can be at most 20 workspaces. Delete one first.'],
  'a workspace may have 30 entries': ['Ein Arbeitsbereich fasst höchstens 30 Einträge.', 'A workspace holds at most 30 entries.'],
  'the name must have 1 to 60 characters': ['Der Name braucht 1 bis 60 Zeichen.', 'The name needs 1 to 60 characters.'],
  'this cannot be started': ['Das lässt sich nicht starten. Es geht mit Programmen, Ordnern und Webadressen.', 'This cannot be started. Programs, folders and web addresses work.'],
  'these start parameters do not work': ['Startparameter gehen nur bei Programmen mit der Endung .exe und mit höchstens 1000 Zeichen.', 'Start parameters only work for programs ending in .exe and with at most 1000 characters.'],
  'this is not a hotkey': ['Das ist kein Tastenkürzel.', 'This is not a hotkey.'],
  'the windows could not be moved back': ['Die Fenster ließen sich nicht zurückstellen.', 'The windows could not be moved back.'],
  'this hotkey is in use already': ['Dieses Tastenkürzel ist schon vergeben.', 'This hotkey is in use already.'],

  // Backup and report
  'this is not a backup of NobleDesktop': ['Das ist keine Sicherung von NobleDesktop.', 'This is not a backup of NobleDesktop.'],
  'the backup comes from a newer version': ['Diese Sicherung stammt aus einer neueren Version. Aktualisiere NobleDesktop zuerst.', 'This backup comes from a newer version. Update NobleDesktop first.'],
  'the backup is damaged': ['Die Sicherung ist beschädigt.', 'The backup is damaged.'],
  'the backup is too large': ['Zu groß für eine Sicherung (höchstens 4 GB). Lass die Hintergründe und Fotos weg.', 'Too large for a backup (4 GB at most). Leave out the wallpapers and photos.'],
  'choose at least one part': ['Wähle mindestens einen Teil aus.', 'Choose at least one part.'],
  'another backup is running': ['Es läuft schon eine Sicherung.', 'A backup is already running.'],
  'no backup is open': ['Öffne zuerst eine Sicherung.', 'Open a backup first.'],
  'a recording is running': ['Beende zuerst die Aufnahme.', 'Stop the recording first.'],
  'the hub has unsaved work': ['Im Fenster ist noch etwas ungespeichert.', 'There is unsaved work in the window.'],
  'the text is too long': ['Der Text ist zu lang.', 'The text is too long.'],

  // New version
  'GitHub cannot be reached': ['GitHub ist gerade nicht erreichbar.', 'GitHub cannot be reached right now.'],
  'no release has been published yet': ['Es gibt noch keine Veröffentlichung.', 'Nothing has been released yet.'],
  'GitHub asks to try again later': ['GitHub nimmt gerade keine Anfragen mehr an. Versuch es später noch einmal.', 'GitHub accepts no more requests right now. Please try again later.'],
  'there is no update to install': ['Es gibt kein Update zum Installieren.', 'There is no update to install.'],
  'the update has no valid signature': ['Das Update hat keine gültige Signatur. Es wurde gelöscht und nicht gestartet.', 'The update has no valid signature. It was deleted and not started.'],
  'the update could not be started': ['Das Update ließ sich nicht starten.', 'The update could not be started.'],

  // Site blocker
  'the helper of the site blocker is missing': ['Ein Teil der Websperre fehlt. Installiere NobleDesktop noch einmal.', 'A part of the site blocker is missing. Please install NobleDesktop again.'],
  'the helper of the site blocker was changed': ['Eine Datei der Websperre wurde verändert und deshalb nicht gestartet. Installiere NobleDesktop noch einmal.', 'A file of the site blocker was changed and therefore not started. Please install NobleDesktop again.'],
  'the folder of the site blocker is not safe': ['Der Ordner der Websperre ist nicht vor Änderungen geschützt. Deshalb startet NobleDesktop dort nichts mit Administratorrechten.', 'The folder of the site blocker is not protected against changes. NobleDesktop therefore starts nothing there with administrator rights.'],
  'Windows did not grant administrator rights': ['Windows hat keine Administratorrechte erteilt.', 'Windows did not grant administrator rights.'],
  'the block list is too long': ['Die Liste ist zu lang für Windows. Nimm ein paar Seiten heraus.', 'The list is too long for Windows. Please take a few sites out.'],
  'the hosts file is a link and was left alone': ['Die hosts-Datei von Windows ist hier nur eine Verknüpfung. Deshalb ändert NobleDesktop sie nicht.', 'The hosts file of Windows is only a link here. NobleDesktop therefore does not change it.'],
  'the hosts file is stored as UTF-16, which Windows cannot read': ['Die hosts-Datei ist als UTF-16 gespeichert, das liest Windows nicht. Speichere sie im Editor als UTF-8.', 'The hosts file is stored as UTF-16, which Windows does not read. Save it as UTF-8 in Notepad.'],
  'the hosts file is too large': ['Die hosts-Datei ist zu groß. NobleDesktop ändert sie nur bis 32 MB.', 'The hosts file is too large. NobleDesktop only changes it up to 32 MB.'],
} as const satisfies Record<string, readonly [de: string, en: string]>;
const say = translator(known);

/** Messages that come in more than one form. The first match counts. */
const forms: [message: RegExp, same: keyof typeof known][] = [
  [/\(0x80070005\)$|\(os error 5\)$/, 'access denied'],
  [/\(0x80070070\)$|\(os error 112\)$/, 'the disk is full'],
  [/\(0x80070020\)$|\(os error 32\)$/, 'the file is in use'],
  [/\(0x800700E1\)$|\(os error 225\)$/, 'the virus scanner has blocked the file'],
  [/^not found: | no longer (exists|there|available)$| does not exist$/, 'not found'],
  [/^(there is )?nothing to undo$/i, 'nothing to undo'],
  [/^the picture is too large/, 'the picture is too large'],
];

const t = translator({
  failed: ['Das hat nicht geklappt: {error}', 'That did not work: {error}'],
  manifest: ['In widget.json stimmt etwas nicht: {detail}', 'Something in widget.json is wrong: {detail}'],
  fileKind: ['{path}: Diese Art von Datei ist nicht erlaubt.', '{path}: Files of this kind are not allowed.'],
  fileName: ['{path}: Dieser Name ist nicht erlaubt.', '{path}: This name is not allowed.'],
  renamed: ['Sie muss {name} heißen.', 'It has to be called {name}.'],
});

/** Messages about a file of the user. The named groups go into the text. */
const details: [message: RegExp, text: Parameters<typeof t>[0]][] = [
  [/^widget\.json: (?<detail>.+)$/s, 'manifest'],
  [/^(?<path>.+): files of this kind are not allowed$/, 'fileKind'],
  [/^(?<path>.+): this name is not allowed$/, 'fileName'],
  [/^the file has to be called (?<name>\S+)$/, 'renamed'],
];

/** The message in the language of the user, if it is a known one. */
export function translated(message: string): string | undefined {
  const plain = message.replace(/^refused: /, '');
  if (Object.hasOwn(known, plain)) return say(plain as keyof typeof known);
  const form = forms.find(([pattern]) => pattern.test(plain));
  if (form) return say(form[1]);
  for (const [pattern, text] of details) {
    const match = pattern.exec(plain);
    if (match) return t(text, match.groups);
  }
  return undefined;
}

/** What the backend answers when the user says no, for example to the administrator prompt. */
const CANCELLED = 'cancelled';

/** Runs an action and shows its error instead of failing silently. Saying no is not an error. */
export async function attempt<T>(work: () => Promise<T>): Promise<T | undefined> {
  try {
    return await work();
  } catch (e) {
    const message = e instanceof Error ? e.message : String(e);
    if (message !== CANCELLED) toast(translated(message) ?? t('failed', { error: message }), { tone: 'error', ms: 7000 });
    return undefined;
  }
}
