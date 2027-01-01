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
  for (const gone of ['not found: abc', 'the file is no longer there', 'this scan is no longer available', 'the window no longer exists', 'C:\\x does not exist']) {
    expect(await fail(gone)).toEqual(['Das gibt es nicht mehr.']);
  }
  setLanguage('en');
  expect(await fail('nothing to undo')).toEqual(['There is nothing to undo.']);
});

it('puts words around everything else', async () => {
  expect(await fail('setting the volume failed (0x88890004)')).toEqual(['Das hat nicht geklappt: setting the volume failed (0x88890004)']);
});
