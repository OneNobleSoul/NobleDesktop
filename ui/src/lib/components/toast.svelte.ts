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

const t = translator({
  failed: ['Das hat nicht geklappt: {error}', 'That did not work: {error}'],
  windowsOnly: ['Das geht nur unter Windows.', 'This only works on Windows.'],
  denied: ['Windows hat den Zugriff verweigert.', 'Windows denied access.'],
  full: ['Der Datenträger ist voll.', 'The disk is full.'],
  busy: ['Die Datei wird gerade von einem anderen Programm benutzt.', 'The file is being used by another program.'],
  gone: ['Das gibt es nicht mehr.', 'This no longer exists.'],
  nothingToUndo: ['Es gibt nichts zum Zurücknehmen.', 'There is nothing to undo.'],
  silent: ['Gerade läuft nichts.', 'Nothing is playing.'],
  player: ['Das kann dieser Player nicht.', 'This player cannot do that.'],
  uninstaller: ['Das Deinstallationsprogramm fehlt.', 'The uninstaller is missing.'],
  radio: ['Windows lässt das nicht zu. Schalte es in den Windows-Einstellungen um.', 'Windows does not allow this. Switch it in the Windows settings.'],
  radioSwitch: ['Das ist am Gerät selbst ausgeschaltet, mit einem Schalter oder dem Flugzeugmodus.', 'This is switched off on the device itself, with a switch or airplane mode.'],
  brightness: ['Dieser Bildschirm lässt seine Helligkeit nur an seinen eigenen Tasten ändern.', 'The brightness of this screen can only be changed with its own buttons.'],
  microphone: ['Windows hat das Mikrofon nicht umgeschaltet.', 'Windows did not switch the microphone.'],
  microphoneAway: ['Ein stummes Mikrofon ist nicht angeschlossen. Sobald du es ansteckst, geht es wieder an.', 'A muted microphone is not connected. It is switched on again as soon as you plug it in.'],
  sleep: ['Dieser PC kann nicht in den Energiesparmodus.', 'This PC does not support sleep.'],
  picture: ['Dieses Bildformat lässt sich nicht lesen.', 'This kind of picture cannot be read.'],
  pictureSize: ['Das Bild ist zu groß.', 'The picture is too large.'],
  pictureLarge: ['Das Bild ist schon so groß, dass es nicht weiter vergrößert wird.', 'The picture is already too large to be enlarged further.'],
  subject: ['Auf dem Bild ist kein klares Motiv zu erkennen.', 'There is no clear subject in this picture.'],
  address: ['Das ist keine Webadresse. Sie sieht zum Beispiel so aus: example.org', 'This is not a web address. One looks like this: example.org'],
  board: ['Die Datei dieser Pinnwand ist beschädigt.', 'The file of this board is damaged.'],
});

/** The backend reports in English. These are the messages people can run into in daily use. */
const known: [message: RegExp, text: Parameters<typeof t>[0]][] = [
  [/^only available on Windows$/, 'windowsOnly'],
  [/\(0x80070005\)$|\(os error 5\)$/, 'denied'],
  [/\(0x80070070\)$|\(os error 112\)$/, 'full'],
  [/\(0x80070020\)$|\(os error 32\)$/, 'busy'],
  [/^not found: | no longer (exists|there|available)$| does not exist$/, 'gone'],
  [/^nothing to undo$/i, 'nothingToUndo'],
  [/^nothing is playing$/, 'silent'],
  [/^the media player does not support this$/, 'player'],
  [/^the uninstaller of this program is missing$/, 'uninstaller'],
  [/^Windows does not let apps switch radios$/, 'radio'],
  [/^the radio is switched off on the device itself$/, 'radioSwitch'],
  [/^no screen lets apps change its brightness$/, 'brightness'],
  [/^Windows did not change the microphone$/, 'microphone'],
  [/^a muted microphone is not plugged in$/, 'microphoneAway'],
  [/^this PC does not support sleep$/, 'sleep'],
  [/^this is not a picture that can be read$/, 'picture'],
  [/^the picture is too large/, 'pictureSize'],
  [/^the picture is already too large to be enlarged$/, 'pictureLarge'],
  [/^there is no subject to be found in the picture$/, 'subject'],
  [/^this is not a web address$/, 'address'],
  [/^the file of this board is damaged$/, 'board'],
];

/** The message in the language of the user, if it is a known one. */
export function translated(message: string): string | undefined {
  const match = known.find(([pattern]) => pattern.test(message));
  return match && t(match[1]);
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
