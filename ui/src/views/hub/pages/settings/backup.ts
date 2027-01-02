// Words for what is in a backup and for what is worth knowing about it. Used by the section and both dialogs.
import { formatNumber, local, translator } from '$lib/state/i18n.svelte';
import type { BackupNote, BackupNoteId, BackupPart, BackupPartInfo } from '$lib/types';
import { moduleInfos } from './modules';

/** Above this size the pictures and videos of a new backup are not chosen from the start. */
export const LARGE = 500 * 1024 ** 2;

const one = translator({
  settings: ['Einstellungen', 'Settings'], looks: ['1 Look', '1 look'], notes: ['1 Notiz', '1 note'], lists: ['1 Eintrag in Listen', '1 entry in lists'],
  snippets: ['1 Textbaustein', '1 text snippet'],
  boards: ['1 Pinnwand', '1 board'], media: ['1 Bild oder Video', '1 picture or video'], widgets: ['1 Widget', '1 widget'], workspaces: ['1 Arbeitsbereich', '1 workspace'],
} satisfies Record<BackupPart, [string, string]>);
const many = translator({
  settings: ['Einstellungen', 'Settings'], looks: ['{n} Looks', '{n} looks'], notes: ['{n} Notizen', '{n} notes'], lists: ['{n} Einträge in Listen', '{n} entries in lists'],
  snippets: ['{n} Textbausteine', '{n} text snippets'],
  boards: ['{n} Pinnwände', '{n} boards'], media: ['{n} Bilder und Videos', '{n} pictures and videos'], widgets: ['{n} Widgets', '{n} widgets'], workspaces: ['{n} Arbeitsbereiche', '{n} workspaces'],
} satisfies Record<BackupPart, [string, string]>);

/** `3 notes`, or the name alone when there is nothing to count. */
export const counted = ({ id, items }: Pick<BackupPartInfo, 'id' | 'items'>): string => (items === 1 ? one(id) : many(id, { n: formatNumber(items) }));

const single = translator({
  mediaMissing: ['1 Bild oder Video war nicht lesbar und fehlt.', '1 picture or video could not be read and is missing.'],
  calendars: ['1 Kalender ist nicht in der Datei. Verbinde ihn auf dem neuen PC neu.', '1 calendar is not in the file. Connect it again on the new PC.'],
  damaged: ['1 beschädigter Eintrag wird übersprungen.', '1 damaged entry is skipped.'],
  paths: ['1 App oder Ordner gibt es hier nicht.', '1 app or folder does not exist here.'],
  hotkeys: ['1 Tastenkürzel hat wieder seinen Startwert.', '1 hotkey is back to its default.'],
  monitors: ['1 Widget wurde auf den Hauptbildschirm gesetzt.', '1 widget was moved to the main screen.'],
  pictures: ['1 Bild fehlt in der Sicherung.', '1 picture is missing in the backup.'],
  kept: ['1 Eintrag war hier schon aktuell.', '1 entry was already up to date here.'],
});
const plural = translator({
  mediaMissing: ['{n} Bilder oder Videos waren nicht lesbar und fehlen.', '{n} pictures or videos could not be read and are missing.'],
  calendars: ['{n} Kalender sind nicht in der Datei. Verbinde sie auf dem neuen PC neu.', '{n} calendars are not in the file. Connect them again on the new PC.'],
  damaged: ['{n} beschädigte Einträge werden übersprungen.', '{n} damaged entries are skipped.'],
  paths: ['{n} Apps oder Ordner gibt es hier nicht.', '{n} apps or folders do not exist here.'],
  hotkeys: ['{n} Tastenkürzel haben wieder ihren Startwert.', '{n} hotkeys are back to their default.'],
  monitors: ['{n} Widgets wurden auf den Hauptbildschirm gesetzt.', '{n} widgets were moved to the main screen.'],
  pictures: ['{n} Bilder fehlen in der Sicherung.', '{n} pictures are missing in the backup.'],
  kept: ['{n} Einträge waren hier schon aktuell.', '{n} entries were already up to date here.'],
});
const named = translator({
  services: ['Neue Nachrichtendienste: {items}', 'New message services: {items}'],
  modulesOn: ['Wird eingeschaltet: {items}', 'Will be switched on: {items}'],
  weatherOn: ['Wetter wird eingeschaltet und fragt Open-Meteo.', 'Weather is switched on and asks Open-Meteo.'],
  turboApps: ['Turbo schließt: {items}', 'Turbo closes: {items}'],
  guardCloses: ['Der Wächter darf Tabs schließen.', 'The guard may close tabs.'],
  secretsRecorded: ['Passwörter werden in der Zwischenablage gespeichert.', 'Passwords are kept in the clipboard history.'],
  taskbarHidden: ['Die Windows-Taskleiste wird ausgeblendet.', 'The Windows taskbar will be hidden.'],
  iconsHidden: ['Die Desktop-Symbole werden ausgeblendet, die Dateien bleiben.', 'The desktop icons will be hidden, the files stay.'],
  pointerChanged: ['Windows bekommt einen anderen Mauszeiger.', 'Windows gets another mouse pointer.'],
  widgets: ['Eigene Widgets sind kleine Programme anderer: {items}', 'Custom widgets are small programs by other people: {items}'],
  workspaces: ['Diese Arbeitsbereiche fragen vor dem ersten Start: {items}', 'These workspaces ask before their first start: {items}'],
  unknownParts: ['Aus einer neueren Version, wird übersprungen: {items}', 'From a newer version, skipped: {items}'],
  more: ['{items} und {n} weitere', '{items} and {n} more'],
});

type Counted = keyof typeof isCounted;
const isCounted = { mediaMissing: true, calendars: true, damaged: true, paths: true, hotkeys: true, monitors: true, pictures: true, kept: true } as const satisfies Partial<Record<BackupNoteId, true>>;
const hasOnlyNumber = (id: BackupNoteId): id is Counted => Object.hasOwn(isCounted, id);

const moduleName = (id: string): string => local(moduleInfos.find((m) => m.id === id)?.name ?? id);

/** One sentence. The names in it come from the file, so they are only ever shown as text. */
export function noteText({ id, count, items }: BackupNote): string {
  if (hasOnlyNumber(id)) return count === 1 ? single(id) : plural(id, { n: formatNumber(count) });
  const list = items.map((item) => (id === 'modulesOn' ? moduleName(item) : item)).join(', ');
  return named(id, { items: count > items.length && list ? named('more', { items: list, n: count - items.length }) : list });
}

/** Parts a remark is about. The others count for every import. */
const about: Partial<Record<BackupNoteId, BackupPart>> = {
  services: 'settings', modulesOn: 'settings', weatherOn: 'settings', turboApps: 'settings', guardCloses: 'settings', secretsRecorded: 'settings', taskbarHidden: 'settings',
  iconsHidden: 'settings', pointerChanged: 'settings',
  widgets: 'widgets', workspaces: 'workspaces',
};

/** What matters for these parts. */
export const remarksFor = (remarks: BackupNote[], parts: BackupPart[]): BackupNote[] =>
  remarks.filter(({ id }) => {
    const part = about[id];
    return !part || parts.includes(part);
  });

/** What the user does not get when saying no. No error, because that was the wish. */
export async function unlessCancelled<T>(work: Promise<T>): Promise<T | null> {
  try {
    return await work;
  } catch (e) {
    if (e instanceof Error && e.message === 'cancelled') return null;
    throw e;
  }
}
