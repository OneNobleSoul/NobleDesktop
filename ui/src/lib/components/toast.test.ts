import { beforeEach, expect, it } from 'vitest';
import { setLanguage } from '../state/i18n.svelte';
import { attempt, toasts } from './toast.svelte';

const fail = async (message: string) => {
  toasts.length = 0;
  expect(await attempt(() => Promise.reject(new Error(message)))).toBeUndefined();
  return toasts.map((x) => x.text);
};

beforeEach(() => setLanguage('de'));

it('stays quiet when the user said no', async () => {
  expect(await fail('cancelled')).toEqual([]);
});

it('explains known errors in the language of the app', async () => {
  expect(await fail('only available on Windows')).toEqual(['Das geht nur unter Windows.']);
  expect(await fail('SetWindowPos failed (0x80070005)')).toEqual(['Windows hat den Zugriff verweigert.']);
  expect(await fail('C:\\x\\notes.json: There is not enough space on the disk. (os error 112)')).toEqual(['Der Datenträger ist voll.']);
  expect(await fail('C:\\x\\board.json: The process cannot access the file. (os error 32)')).toEqual(['Die Datei wird gerade von einem anderen Programm benutzt.']);
  for (const blocked of ['C:\\x\\snippets.json: The file contains a virus. (os error 225)', 'copying the file failed (0x800700E1)']) {
    expect(await fail(blocked)).toEqual(['Dein Virenschutz hat die Datei gesperrt.']);
  }
  for (const gone of ['not found: abc', 'the file is no longer there', 'this scan is no longer available', 'the window no longer exists', 'C:\\x does not exist']) {
    expect(await fail(gone)).toEqual(['Das gibt es nicht mehr.']);
  }
  setLanguage('en');
  expect(await fail('nothing to undo')).toEqual(['There is nothing to undo.']);
});

it('names the file and the field in errors of a widget', async () => {
  expect(await fail('widget.json: size: must be between 80 and 1200')).toEqual(['In widget.json stimmt etwas nicht: size: must be between 80 and 1200']);
  expect(await fail('bilder/mond.exe: files of this kind are not allowed')).toEqual(['bilder/mond.exe: Diese Art von Datei ist nicht erlaubt.']);
  expect(await fail('CON.js: this name is not allowed')).toEqual(['CON.js: Dieser Name ist nicht erlaubt.']);
});

it('explains what the backend refuses', async () => {
  expect(await fail('refused: 32 widgets are installed already')).toEqual(['Mehr als 32 eigene Widgets gehen nicht. Entferne zuerst eins.']);
  expect(await fail('not found: the widget is no longer open')).toEqual(['Das gibt es nicht mehr.']);
  expect(await fail('there is nothing to undo')).toEqual(['Es gibt nichts zum Zurücknehmen.']);
  expect(await fail('refused: a game fills the screen')).toEqual(['Während ein Spiel den Bildschirm füllt, geht das nicht.']);
  expect(await fail('no connection')).toEqual(['Keine Verbindung zum Server.']);
  expect(await fail('this update no longer exists')).toEqual(['Das gibt es nicht mehr.']);
});

it('does not take names of the language itself for a message', async () => {
  expect(await fail('constructor')).toEqual(['Das hat nicht geklappt: constructor']);
});

it('puts words around everything else', async () => {
  expect(await fail('setting the volume failed (0x88890004)')).toEqual(['Das hat nicht geklappt: setting the volume failed (0x88890004)']);
});
