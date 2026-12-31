import { translated } from '$lib/components/toast.svelte';
import { translator } from '$lib/state/i18n.svelte';

/** Every code of `noble_core::downloads::problem` and of the app itself. */
export const problems = {
  link: ['Das ist kein Link zu einer Webseite. Er beginnt mit https://', 'This is not a link to a web page. It starts with https://'],
  unsupported: ['Auf dieser Seite findet yt-dlp kein Video. Nimm den Link der Seite, auf der das Video selbst läuft.', 'yt-dlp finds no video on this page. Use the link of the page where the video itself plays.'],
  empty: ['Hinter diesem Link steckt kein Video, das sich speichern lässt.', 'There is no video behind this link that can be saved.'],
  playlist: ['Das ist eine Liste mit mehreren Videos. Öffne ein Video daraus und nimm dessen Link.', 'This is a list of several videos. Open one of them and use its link.'],
  live: ['Das läuft gerade live oder beginnt erst noch. Speichern geht, sobald es als Aufzeichnung da ist.', 'This is live right now or has yet to begin. You can save it as soon as there is a recording.'],
  gone: ['Dieses Video gibt es nicht mehr, oder der Link ist unvollständig.', 'This video no longer exists, or the link is incomplete.'],
  login: ['Dieses Video gibt es nur mit Anmeldung. NobleDesktop meldet sich nirgends für dich an.', 'This video needs an account. NobleDesktop never signs in for you.'],
  region: ['Dieses Video ist in deinem Land nicht verfügbar.', 'This video is not available in your country.'],
  drm: ['Dieses Video ist kopiergeschützt und lässt sich nicht speichern.', 'This video is copy-protected and cannot be saved.'],
  blocked: ['Die Seite lehnt gerade ab. Warte ein paar Minuten und versuch es nochmal.', 'The site refuses right now. Wait a few minutes and try again.'],
  offline: ['Die Verbindung zur Seite klappt nicht. Prüf dein Internet und versuch es nochmal.', 'The site cannot be reached. Check your internet connection and try again.'],
  timeout: ['Die Seite antwortet nicht. Versuch es nochmal.', 'The site does not answer. Try again.'],
  format: ['In dieser Form gibt es das Video nicht. Wähl eine andere Qualität.', 'The video is not available like this. Choose another quality.'],
  outdated: ['Damit kommt yt-dlp nicht zurecht. Oft hilft eine neue Version: unten auf „Nach Update suchen“ klicken.', 'yt-dlp cannot handle this. A newer version often helps: click “Look for an update” below.'],
  convert: ['Das Umwandeln hat nicht geklappt.', 'The conversion did not work.'],
  ffmpeg: ['Dafür fehlt ffmpeg.', 'ffmpeg is needed for this.'],
  full: ['Auf dem Laufwerk ist kein Platz mehr.', 'There is no space left on the drive.'],
  folder: ['In den Ordner für Downloads lässt sich nichts speichern. Wähl unten einen anderen.', 'Nothing can be saved in the folder for downloads. Choose another one below.'],
  tool: ['yt-dlp ist nicht installiert.', 'yt-dlp is not installed.'],
  broken: ['yt-dlp startet nicht. Prüf, ob dein Virenscanner es aufhält, oder installier es neu.', 'yt-dlp does not start. Check whether your virus scanner stops it, or install it again.'],
  interrupted: ['NobleDesktop wurde beendet, bevor der Download fertig war.', 'NobleDesktop was closed before the download had finished.'],
  off: ['Downloads sind ausgeschaltet.', 'Downloads are switched off.'],
  installing: ['Das Fenster mit der Installation ist noch offen.', 'The window of the installation is still open.'],
  winget: ['Auf diesem PC fehlt winget, mit dem Windows Programme installiert.', 'This PC does not have winget, which Windows installs programs with.'],
} as const satisfies Record<string, readonly [string, string]>;

const t = translator(problems);
const other = translator({ text: ['yt-dlp meldet: {text}', 'yt-dlp says: {text}'] });

/** A sentence for a code. Anything else is a message of yt-dlp or of Windows. */
export function problemText(problem: string): string {
  if (Object.hasOwn(problems, problem)) return t(problem as keyof typeof problems);
  return translated(problem) ?? other('text', { text: problem });
}
