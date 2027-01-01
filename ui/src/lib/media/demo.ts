// Words for the song of the demo, written for it. The demo asks no service.
import type { Locale } from '$lib/state/i18n.svelte';
import type { Found } from './lrclib';

const SONG: Record<Locale, string> = {
  de: `
[00:09.00]Der letzte Wagen rollt ins Licht
[00:14.20]Am Fenster zieht die Stadt vorbei
[00:19.40]Ich zähl die Lampen, bis sie dünner werden
[00:24.80]Und bei der letzten bin ich frei
[00:30.60]
[00:34.00]Nachtzug, nimm mich mit
[00:38.60]Leise, Schritt für Schritt
[00:43.20]Alles, was ich heute nicht mehr trag
[00:48.00]Liegt am Bahnsteig bis zum nächsten Tag
[00:53.80]
[01:01.00]Dein Mantel hängt am Haken neben mir
[01:06.20]Er schaukelt, als ob er noch tanzt
[01:11.40]Der Schaffner fragt nach unsern Karten
[01:16.60]Du sagst, du hast sie längst verpflanzt
[01:22.40]Jetzt wächst am Gleis ein kleiner Garten
[01:27.80]
[01:31.00]Nachtzug, nimm mich mit
[01:35.60]Leise, Schritt für Schritt
[01:40.20]Alles, was ich heute nicht mehr trag
[01:45.00]Liegt am Bahnsteig bis zum nächsten Tag
[01:50.80]
[02:08.00]Und draußen schläft ein Dorf nach dem andern ein
[02:14.20]Ein Hund, ein Teich, ein Fensterschein
[02:20.00]Wir sind zu schnell, um lang zu bleiben
[02:25.60]Und viel zu langsam, um allein zu sein
[02:32.00]
[02:38.00]Nachtzug, halt nicht an
[02:42.60]Bis man das Meer schon riechen kann
[02:47.80]Der Morgen wartet, wo die Schienen enden
[02:53.40]Mit warmem Brot in beiden Händen
[03:00.00]`,
  en: `
[00:09.00]The last coach rolls into the light
[00:14.20]The city slides along the pane
[00:19.40]I count the lamps until they scatter
[00:24.80]And when they stop I breathe again
[00:30.60]
[00:34.00]Night train, take me slow
[00:38.60]Softly as you go
[00:43.20]Everything too heavy for today
[00:48.00]Waits upon the platform where I stay
[00:53.80]
[01:01.00]Your coat is hanging next to mine
[01:06.20]It sways as if it danced till three
[01:11.40]They come to ask us for our tickets
[01:16.60]You say you turned them to a tree
[01:22.40]Now there's a garden by the railway
[01:27.80]
[01:31.00]Night train, take me slow
[01:35.60]Softly as you go
[01:40.20]Everything too heavy for today
[01:45.00]Waits upon the platform where I stay
[01:50.80]
[02:08.00]Outside the villages fall asleep in a row
[02:14.20]A dog, a pond, a window's glow
[02:20.00]We are too fast to make a home here
[02:25.60]And far too slow to be alone
[02:32.00]
[02:38.00]Night train, do not rest
[02:42.60]Till we can smell the sea out west
[02:47.80]The morning waits where every track is ending
[02:53.40]With two warm hands and bread for lending
[03:00.00]`,
};

const TITLES = ['Nachtzug', 'Night Train'];

export const demoSong = (title: string, locale: Locale): Found => ({ synced: TITLES.includes(title) ? SONG[locale] : '', plain: '' });
