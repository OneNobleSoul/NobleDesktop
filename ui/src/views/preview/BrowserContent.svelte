<script lang="ts">
  import ArrowLeft from '@lucide/svelte/icons/arrow-left';
  import Lock from '@lucide/svelte/icons/lock';
  import RotateCw from '@lucide/svelte/icons/rotate-cw';
  import { translator } from '$lib/state/i18n.svelte';

  const t = translator({
    lead: ['Dein Desktop, wie du ihn haben willst.', 'Your desktop, the way you want it.'],
    text: ['Ein Look bringt alles mit: Hintergrund, Dock, Widgets und ein Tier, das auf deinen Fenstern spazieren geht.', 'One look brings everything: wallpaper, dock, widgets and an animal that walks on your windows.'],
    files: ['Dateien', 'Files'],
    readme: ['Liesmich', 'Readme'],
    looks: ['Fertige Looks', 'Ready-made looks'],
    core: ['Kern in Rust', 'Core in Rust'],
    ui: ['Oberfläche in Svelte', 'Interface in Svelte'],
  });
  const rows = [['looks', 'looks'], ['crates', 'core'], ['ui', 'ui']] as const;
</script>

<div class="browser">
  <nav><ArrowLeft /><RotateCw /><p><Lock />github.com/OneNobleSoul/NobleDesktop</p></nav>
  <article>
    <h1><svg viewBox="0 0 20 20" aria-hidden="true"><path d="M3 16V4l14 12V4" /></svg>NobleDesktop</h1>
    <p class="lead">{t('lead')}</p>
    <p>{t('text')}</p>
    <dl>{#each rows as [name, text] (name)}<dt>{name}</dt><dd>{t(text)}</dd>{/each}</dl>
  </article>
</div>

<style>
  .browser { display: flex; flex-direction: column; height: 100%; }
  nav { display: flex; align-items: center; gap: 14px; flex: none; height: 44px; padding: 0 14px; border-bottom: 1px solid var(--w-line); }
  nav :global(svg) { flex: none; width: 15px; height: 15px; color: var(--w-muted); }
  nav p { display: flex; align-items: center; gap: 8px; flex: 1; min-width: 0; height: 29px; padding: 0 12px; border-radius: 15px; background: var(--w-bar); font-size: 13px; white-space: nowrap; overflow: hidden; }
  nav p :global(svg) { width: 12px; height: 12px; }
  article { flex: 1; padding: clamp(20px, 5%, 44px) clamp(24px, 8%, 72px); overflow: hidden; color: var(--w-muted); font-size: 15px; line-height: 1.55; }
  h1 { display: flex; align-items: center; gap: 12px; margin-bottom: 14px; color: var(--w-text); font: 700 34px/1.1 'Bricolage Grotesque Variable', sans-serif; }
  h1 svg { width: 27px; fill: none; stroke: var(--accent); stroke-width: 3.4; stroke-linecap: round; stroke-linejoin: round; }
  .lead { margin-bottom: 6px; color: var(--w-text); font-size: 19px; line-height: 1.35; }
  article > p { max-width: 54ch; }
  dl { display: grid; grid-template-columns: 90px 1fr; margin: 26px 0 0; font-size: 14px; }
  dt, dd { margin: 0; padding: 9px 0; border-top: 1px solid var(--w-line); }
  dt { color: var(--w-text); font-weight: 600; }
</style>
