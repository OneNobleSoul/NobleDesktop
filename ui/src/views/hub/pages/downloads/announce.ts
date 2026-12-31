import { toast } from '$lib/components/toast.svelte';
import { on } from '$lib/ipc';
import { translator } from '$lib/state/i18n.svelte';
import { hub, open } from '../../state/hub.svelte';

const t = translator({
  done: ['Fertig heruntergeladen: {title}', 'Finished downloading: {title}'],
  failed: ['Der Download hat nicht geklappt: {title}', 'The download did not work: {title}'],
  show: ['Zeigen', 'Show'],
});

/** Says on the other pages of the hub that a download is over. Outside of the hub the backend does. */
export function announceDownloads(): () => void {
  let active = new Set<string>();
  return on('downloads', (list) => {
    const before = active;
    active = new Set(list.filter((d) => ['waiting', 'running', 'converting'].includes(d.state)).map((d) => d.id));
    if (hub.page === 'downloads') return;
    for (const { id, state, title } of list) {
      if (!before.has(id) || (state !== 'done' && state !== 'failed')) continue;
      toast(t(state, { title }), { tone: state === 'done' ? 'info' : 'error', action: { label: t('show'), run: () => open('downloads') } });
    }
  });
}
