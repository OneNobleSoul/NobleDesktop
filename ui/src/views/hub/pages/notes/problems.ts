// What went wrong with a calendar, in a sentence.
import { translator } from '$lib/state/i18n.svelte';
import type { CalendarInfo, CalendarProblem } from '$lib/types';

const t = translator({
  address: ['Das ist kein Link zu einem Kalender. Er beginnt mit https:// oder webcal://.', 'This is not a link to a calendar. It starts with https:// or webcal://.'],
  insecure: ['http geht nur im eigenen Netz. Nimm einen Link mit https.', 'http only works in your own network. Use a link with https.'],
  offline: ['Keine Verbindung. Prüfe das Internet und den Link.', 'No connection. Check the internet and the link.'],
  offlineSince: ['Keine Verbindung. Du siehst den Stand von {time}.', 'No connection. You see the state of {time}.'],
  timeout: ['Der Server antwortet nicht rechtzeitig.', 'The server takes too long to answer.'],
  certificate: ['Windows vertraut dem Zertifikat dieses Servers nicht.', 'Windows does not trust the certificate of this server.'],
  denied: ['Der Server verlangt eine Anmeldung. Nimm den geheimen Link, nicht die Adresse der Webseite.', 'The server asks for a sign-in. Use the secret link, not the address of the website.'],
  missing: ['Diesen Kalender gibt es nicht mehr. Vielleicht wurde der Link erneuert.', 'This calendar no longer exists. The link may have been renewed.'],
  status: ['Der Server meldet gerade einen Fehler.', 'The server reports an error right now.'],
  redirect: ['Der Link führt zu einer Adresse, der NobleDesktop nicht folgt.', 'The link leads to an address that NobleDesktop does not follow.'],
  large: ['Der Kalender ist größer als 15 MB.', 'The calendar is larger than 15 MB.'],
  format: ['Hinter dem Link steckt kein Kalender.', 'There is no calendar behind this link.'],
  formatFile: ['In dieser Datei steckt kein Kalender.', 'There is no calendar in this file.'],
  file: ['Nimm eine Datei mit der Endung .ics, die auf diesem PC liegt.', 'Use a file ending in .ics that is on this PC.'],
  fileGone: ['Die Datei ist gerade nicht da. Du siehst den letzten Stand.', 'The file is not there right now. You see the last state.'],
  exists: ['Dieser Kalender ist schon in der Liste.', 'This calendar is already in the list.'],
  limit: ['Mehr als 10 Kalender gehen nicht. Entferne zuerst einen.', 'There can be at most 10 calendars. Remove one first.'],
});

/** Why a calendar could not be added or changed. Empty without a problem. */
export function refusal(problem: CalendarProblem, isFile = false): string {
  return problem ? t(problem === 'format' && isFile ? 'formatFile' : problem) : '';
}

/** What is wrong with one in the list, which still shows what was read last. `time` is the time of that, empty when there is nothing. */
export function trouble({ problem, kind }: Pick<CalendarInfo, 'problem' | 'kind'>, time: string): string {
  if (problem === 'offline' && time) return t('offlineSince', { time });
  return problem === 'file' && time ? t('fileGone') : refusal(problem, kind === 'file');
}
