import { translator } from '$lib/state/i18n.svelte';

export const stageName = translator({
  none: ['Ohne Status', 'No stage'], idea: ['Idee', 'Idea'], doing: ['In Arbeit', 'In progress'], ready: ['Bereit', 'Ready'], done: ['Erledigt', 'Done'],
});
