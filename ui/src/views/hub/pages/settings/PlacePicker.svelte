<script lang="ts">
  import MapPin from '@lucide/svelte/icons/map-pin';
  import X from '@lucide/svelte/icons/x';
  import Button from '$lib/components/Button.svelte';
  import IconButton from '$lib/components/IconButton.svelte';
  import TextField from '$lib/components/TextField.svelte';
  import { app, patch } from '$lib/state/app.svelte';
  import { translator } from '$lib/state/i18n.svelte';
  import { searchPlaces, type Place } from '$lib/widgets/weather';

  const t = translator({
    place: ['Ort oder Postleitzahl', 'Town or postcode'], search: ['Suchen', 'Search'], searching: ['Sucht', 'Searching'],
    note: ['Die Suche schickt das Wort an Open-Meteo.', 'The search sends the word to Open-Meteo.'],
    none: ['Kein Ort gefunden.', 'No place found.'], failed: ['Die Suche ist gerade nicht erreichbar. {error}', 'The search cannot be reached right now. {error}'],
    clear: ['Ort vergessen', 'Forget place'], none2: ['Noch kein Ort festgelegt', 'No place set yet'],
  });

  let query = $state('');
  let busy = $state(false);
  let error = $state('');
  let found = $state.raw<Place[] | null>(null);
  const w = $derived(app.settings.weather);
  const known = $derived(w.lat !== 0 || w.lon !== 0);

  async function search(e: SubmitEvent): Promise<void> {
    e.preventDefault();
    busy = true;
    error = '';
    found = null;
    try {
      found = await searchPlaces(query);
    } catch (e) {
      error = t('failed', { error: e instanceof Error ? e.message : '' });
    }
    busy = false;
  }
  function choose(place: Place): void {
    patch({ weather: { label: place.name, lat: place.lat, lon: place.lon } });
    found = null;
    query = '';
  }
</script>

<div class="now">
  <MapPin /><strong>{known ? w.label || `${w.lat.toFixed(2)}, ${w.lon.toFixed(2)}` : t('none2')}</strong>
  {#if known}<IconButton size={28} label={t('clear')} onclick={() => patch({ weather: { label: '', lat: 0, lon: 0, enabled: false } })}><X /></IconButton>{/if}
</div>
<form onsubmit={search}>
  <TextField bind:value={query} label={t('place')} placeholder={t('place')} {error} oninput={() => (error = '')} />
  <Button type="submit" disabled={busy || query.trim().length < 2}>{t(busy ? 'searching' : 'search')}</Button>
</form>
{#if found?.length}
  <ul>
    {#each found as place (place.id)}
      <li><button type="button" onclick={() => choose(place)}><strong>{place.name}</strong>{[place.region, place.country].filter(Boolean).join(', ')}</button></li>
    {/each}
  </ul>
{:else}
  <p aria-live="polite">{found ? t('none') : t('note')}</p>
{/if}

<style>
  .now { display: flex; align-items: center; gap: 10px; min-height: 28px; font-size: 16px; }
  .now > :global(svg) { width: 18px; height: 18px; color: var(--accent); }
  form { display: flex; align-items: flex-start; gap: 8px; max-width: 460px; }
  form :global(.field) { flex: 1; }
  form :global(.btn) { height: 34px; }
  ul { max-width: 460px; margin: 0; padding: 0; list-style: none; }
  li button { display: flex; align-items: baseline; gap: 10px; width: 100%; min-height: 38px; padding: 8px 12px; border: 0; border-radius: 10px; background: transparent; color: var(--muted); text-align: left; }
  li button:hover { background: var(--hover); }
  li strong { color: var(--text); font-weight: 650; }
  p { color: var(--muted); font-size: 13px; }
</style>
