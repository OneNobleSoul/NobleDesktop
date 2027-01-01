<script lang="ts">
  import Plus from '@lucide/svelte/icons/plus';
  import X from '@lucide/svelte/icons/x';
  import Button from '$lib/components/Button.svelte';
  import Field from '$lib/components/Field.svelte';
  import IconButton from '$lib/components/IconButton.svelte';
  import TextField from '$lib/components/TextField.svelte';
  import { attempt } from '$lib/components/toast.svelte';
  import Toggle from '$lib/components/Toggle.svelte';
  import { call } from '$lib/ipc';
  import { app, flushSettings, patch } from '$lib/state/app.svelte';
  import { translator } from '$lib/state/i18n.svelte';
  import type { MessageService } from '$lib/types';
  import { useUnread } from '$lib/widgets/data/sources';
  import Confirm from '../../parts/Confirm.svelte';
  import Section from '../../parts/Section.svelte';
  import { serviceFrom } from './service';

  const t = translator({
    title: ['Nachrichten in eigenen Fenstern', 'Messages in their own windows'],
    hint: ['NobleDesktop öffnet die Webseite des Dienstes. Es sieht deine Nachrichten nicht, nur die Zahl der ungelesenen im Fenstertitel.', 'NobleDesktop opens the website of the service. It does not see your messages, only the number of unread ones in the window title.'],
    on: ['Nachrichten verwenden', 'Use messages'], onHint: ['Zeigt ungelesene Nachrichten in Widget und Dock.', 'Shows unread messages in the widget and the dock.'],
    open: ['Öffnen', 'Open'], unread: ['{n} ungelesen', '{n} unread'],
    enabled: ['{name} verwenden', 'Use {name}'], remove: ['{name} entfernen', 'Remove {name}'],
    ask: ['{name} entfernen?', 'Remove {name}?'], askText: ['Das löscht auch deine Anmeldung bei {name} auf diesem PC. Zum Abschalten reicht der Schalter in der Liste.', 'This also deletes your sign-in to {name} on this PC. To switch it off, use the switch in the list.'], removeNow: ['Entfernen', 'Remove'],
    addTitle: ['Dienst hinzufügen', 'Add a service'], placeholder: ['https://web.example.org', 'https://web.example.org'], address: ['Adresse der Webseite', 'Address of the website'],
    add: ['Hinzufügen', 'Add'], invalid: ['Bitte eine Adresse mit https angeben.', 'Please enter an address with https.'], known: ['Diesen Dienst gibt es schon.', 'This service already exists.'],
  });

  const unread = useUnread();
  const services = $derived(app.settings.messages);
  const active = $derived(app.settings.modules.messages);
  let address = $state('');
  let error = $state('');
  let asking = $state.raw<MessageService | null>(null);
  const save = (messages: MessageService[]) => patch({ messages: $state.snapshot(messages) });
  const host = (url: string) => (URL.canParse(url) ? new URL(url).host : url);
  const count = (id: string) => (active ? (unread.value.find((u) => u.id === id)?.count ?? 0) : 0);

  function add(e: SubmitEvent): void {
    e.preventDefault();
    const service = serviceFrom(address, services.map((s) => s.id));
    if (!service) return void (error = t('invalid'));
    if (services.some((s) => s.url === service.url)) return void (error = t('known'));
    save([...services, service]);
    address = '';
  }
  const remove = (id: string) => save(services.filter((s) => s.id !== id));
  async function open(id: string): Promise<void> {
    await flushSettings();
    await attempt(() => call('messages_open', { id }));
  }
</script>

<Section title={t('title')} hint={t('hint')} id="messages">
  <div>
    <Field label={t('on')} hint={t('onHint')}><Toggle checked={active} label={t('on')} onchange={(messages) => patch({ modules: { messages } })} /></Field>
    {#each services as s (s.id)}
      <Field label={s.name} hint={count(s.id) ? t('unread', { n: count(s.id) }) : host(s.url)}>
        <Button size="sm" disabled={!active || !s.enabled} onclick={() => void open(s.id)}>{t('open')}</Button>
        <Toggle checked={s.enabled} label={t('enabled', { name: s.name })} onchange={(enabled) => save(services.map((x) => (x.id === s.id ? { ...x, enabled } : x)))} />
        <IconButton label={t('remove', { name: s.name })} onclick={() => (asking = s)}><X /></IconButton>
      </Field>
    {/each}
  </div>
</Section>

<Section title={t('addTitle')}>
  <form onsubmit={add}>
    <TextField bind:value={address} label={t('address')} placeholder={t('placeholder')} {error} oninput={() => (error = '')} />
    <Button type="submit" disabled={!address.trim()}><Plus />{t('add')}</Button>
  </form>
</Section>

{#if asking}
  {const service = $derived(asking)}
  <Confirm title={t('ask', { name: service.name })} text={t('askText', { name: service.name })} confirm={t('removeNow')} danger onconfirm={() => remove(service.id)} onclose={() => (asking = null)} />
{/if}

<style>
  form { display: flex; gap: 8px; max-width: 520px; }
  form :global(.field) { flex: 1; }
</style>
