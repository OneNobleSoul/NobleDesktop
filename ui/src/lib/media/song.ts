// What the player says about a song, reduced to what a lyrics service can find.
import type { MediaState } from '$lib/types';

export interface Song { title: string; artist: string; album: string; /** 0 when the player does not tell. */ seconds: number }

/** Shorter and longer things are jingles, podcasts and mixes. */
const MIN_SEC = 30;
const MAX_SEC = 20 * 60;

/** Some browsers only report the number they are registered with. */
const BROWSER = /chrom|edge|firefox|opera|brave|vivaldi|browser|waterfox|librewolf|\bzen\b|\barc\b|^[0-9a-f]{16}$/i;
const SITES = 'youtube(?: music)?|spotify|soundcloud|deezer|bandcamp|apple music|amazon music|tidal|vimeo|twitch|google chrome|microsoft edge|mozilla firefox|opera|brave|vivaldi';
const TAB_END = new RegExp(`\\s+[-–—|•·]\\s+(?:${SITES})\\s*$`, 'i');

const GUEST = 'feat\\.?|ft\\.?|featuring';
/** Says how a recording was released, not which song it is. */
const EDITION = `official|offiziell\\w*|video|videoclip|audio|lyrics?|songtexte?|visuali[sz]er|remaster(?:ed)?|remastering|hd|hq|4k|uhd|explicit|clean|mono|stereo|bonus track|(?:album|single|original) (?:version|mix)|(?:radio|single) edit|out now|m/?v`;
const IN_BRACKETS = new RegExp(`\\s*[([{](?=[^()[\\]{}]*[)\\]}])(?:(?:${GUEST}|with|prod\\.?|from)\\s[^()[\\]{}]*|[^()[\\]{}]*(?<![\\p{L}\\p{N}])(?:${EDITION})(?![\\p{L}\\p{N}])[^()[\\]{}]*)[)\\]}]`, 'giu');
const AFTER_DASH = new RegExp(`\\s+[-–—|]\\s+(?:[^-–—|]*\\s)?(?:${EDITION})(?![\\p{L}\\p{N}])[^-–—|]*$`, 'iu');
const GUESTS = new RegExp(`\\s+(?:${GUEST})\\s+.*$`, 'i');
const DASH = /\s+[-–—]\s+/;

/** Applies all patterns until nothing changes. A title that consists of noise only stays as it is. */
function strip(text: string, patterns: RegExp[]): string {
  for (;;) {
    const next = patterns.reduce((rest, pattern) => rest.replace(pattern, '').trim() || rest, text);
    if (next === text) return text;
    text = next;
  }
}

const squeeze = (text: string): string => text.normalize('NFC').replace(/[\s\u200b\u00a0]+/g, ' ').trim().slice(0, 200);

/** `Harbour Lights - Remastered 2009` and `Song (feat. Someone) [Official Video]` without their ends. */
export const cleanTitle = (title: string): string => strip(squeeze(title), [TAB_END, IN_BRACKETS, AFTER_DASH, GUESTS]).replace(/^["“„](.+)["”“]$/, '$1');

/** `Some BandVEVO`, `Some Band - Topic`: names of channels, not of artists. */
export function cleanArtist(artist: string): string {
  const name = squeeze(artist).replace(/\s+[-–—]\s+Topic$/i, '');
  const channel = /^(\S+?)\s?VEVO$/i.exec(name)?.[1];
  return channel ? channel.replace(/(\p{Ll})(\p{Lu})/gu, '$1 $2') : strip(name, [GUESTS, /\s+Official(?: Channel| Music)?$/i]);
}

/** Only letters and digits, for comparing names. */
export const plainName = (text: string): string => text.normalize('NFKD').toLowerCase().replace(/[^\p{L}\p{N}]+/gu, '');

/** The first of several artists. */
export const leadArtist = (artist: string): string => artist.split(/\s*[,;]\s*|\s+(?:&|x|\/|and|und)\s+/i).find((name) => name.trim()) ?? artist;

/**
 * Null when this is no song. Browsers report every video, so there it has to look like music:
 * with an album, from the channel of an artist, or titled `Artist - Title`.
 */
export function songOf(media: MediaState): Song | null {
  const seconds = Math.round(media.durationMs / 1000);
  if (!media.available || (seconds > 0 && (seconds < MIN_SEC || seconds > MAX_SEC))) return null;

  const inBrowser = BROWSER.test(media.app);
  const channel = squeeze(media.artist);
  let artist = cleanArtist(channel);
  let title = squeeze(media.title).replace(/^[▶►♪♫\s]+/u, '');
  if (inBrowser) title = title.replace(/^\(\d+\)\s+/, '');
  title = cleanTitle(title.replace(/\.(?:mp3|flac|m4a|ogg|opus|wav|wma)$/i, ''));

  let known = !inBrowser || media.album !== '' || artist !== channel;
  const [first = '', ...rest] = title.split(DASH);
  if (rest.length && !media.album) {
    const names = [first, rest.join(' - ')] as const;
    const own = names.findIndex((name) => artist && plainName(name) === plainName(artist));
    if (own >= 0 || !artist || !known) {
      title = names[own === 1 ? 0 : 1];
      if (own < 0) artist = cleanArtist(first);
      known = true;
    }
  }
  return known && plainName(title) && plainName(artist) ? { title, artist, album: squeeze(media.album), seconds } : null;
}
