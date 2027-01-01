<script lang="ts">
  import Bluetooth from '@lucide/svelte/icons/bluetooth';
  import BluetoothOff from '@lucide/svelte/icons/bluetooth-off';
  import EyeOff from '@lucide/svelte/icons/eye-off';
  import Moon from '@lucide/svelte/icons/moon';
  import PanelBottomOpen from '@lucide/svelte/icons/panel-bottom-open';
  import PanelsTopLeft from '@lucide/svelte/icons/panels-top-left';
  import Timer from '@lucide/svelte/icons/timer';
  import TriangleAlert from '@lucide/svelte/icons/triangle-alert';
  import Wifi from '@lucide/svelte/icons/wifi';
  import WifiOff from '@lucide/svelte/icons/wifi-off';
  import Zap from '@lucide/svelte/icons/zap';
  import { attempt } from '$lib/components/toast.svelte';
  import { call } from '$lib/ipc';
  import { app, enabled, patch } from '$lib/state/app.svelte';
  import { translator } from '$lib/state/i18n.svelte';
  import { live } from '$lib/tools/live';
  import type { DiscreetState, HubPage, TurboState, WindowsSettingsPage, Workspace, WorkspaceState } from '$lib/types';
  import { useMinutes, useSeconds } from '$lib/widgets/data/now.svelte';
  import { useFocus } from '$lib/widgets/data/sources';
  import { inPeriod } from './period';
  import type { System } from './system.svelte';
  import Tile from './Tile.svelte';

  interface Props { system: System; hide: () => void }
  let { system, hide }: Props = $props();

  const t = translator({
    tiles: ['Schalter', 'Switches'],
    on: ['An', 'On'], off: ['Aus', 'Off'],
    asking: ['Einen Moment', 'One moment'],
    wifi: ['WLAN', 'Wi-Fi'], offline: ['Nicht verbunden', 'Not connected'], wifiMore: ['WLAN in den Windows-Einstellungen', 'Wi-Fi in the Windows settings'],
    bluetooth: ['Bluetooth', 'Bluetooth'], bluetoothMore: ['Bluetooth in den Windows-Einstellungen', 'Bluetooth in the Windows settings'],
    night: ['Nachtlicht', 'Night light'], nightMore: ['Nachtlicht einstellen', 'Night light settings'],
    from: ['Ab {time}', 'From {time}'], until: ['Bis {time}', 'Until {time}'], evening: ['Am Abend', 'In the evening'],
    focus: ['Fokus', 'Focus'], focusMore: ['Fokus öffnen', 'Open focus'], paused: ['Pausiert', 'Paused'],
    left: ['Noch {n} Min.', '{n} min left'], rest: ['Pause, {n} Min.', 'Break, {n} min'],
    turbo: ['Turbo', 'Turbo'], turboMore: ['Turbo einstellen', 'Turbo settings'],
    discreet: ['Diskret', 'Discreet'], discreetMore: ['Diskret-Modus einstellen', 'Discreet mode settings'], inCall: ['An im Anruf', 'On in call'], partly: ['Nicht ganz', 'Not complete'],
    discreetTitle: ['Nimmt NobleDesktop aus Aufnahmen und geteilten Bildschirmen heraus', 'Leaves NobleDesktop out of recordings and shared screens'],
    workspace: ['Jetzt starten', 'Start now'], workspaceTitle: ['Öffnet die Programme dieses Arbeitsbereichs und ordnet die Fenster an', 'Opens the programs of this workspace and arranges the windows'], workspaceMore: ['Arbeitsbereiche öffnen', 'Open workspaces'],
    tray: ['Infobereich', 'Tray icons'], trayText: ['Kurz zeigen', 'Show briefly'],
    trayTitle: ['Holt die Taskleiste für ein paar Sekunden zurück, zum Beispiel für die Symbole neben der Uhr', 'Brings the taskbar back for a few seconds, for example for the icons next to its clock'],
  });

  let turbo = $state.raw<TurboState>();
  $effect(() => live('turbo', () => call('turbo_state'), (next) => void (turbo = next)));

  let discreet = $state.raw<DiscreetState>();
  $effect(() => live('discreet', () => call('discreet_state'), (next) => void (discreet = next)));
  const discreetText = $derived(t(discreet?.status === 'partly' ? 'partly' : discreet?.status !== 'on' ? 'off' : discreet.reason === 'call' ? 'inCall' : 'on'));

  let workspaces = $state.raw<Workspace[]>([]);
  let setup = $state.raw<WorkspaceState>();
  $effect(() => live('workspaces', () => call('workspaces_list'), (next) => void (workspaces = next)));
  $effect(() => live('workspace:state', () => call('workspace_state'), (next) => void (setup = next)));
  const recent = $derived(enabled('workspaces') ? workspaces.find((w) => w.id === setup?.last) : undefined);

  const focus = useFocus(() => enabled('focus'));
  const session = $derived(focus.value);
  const now = useSeconds(() => session.running);
  const night = $derived(app.settings.nightLight);

  const wifiText = $derived(system.busy('wifi') ? t('asking') : system.wifi.on ? system.wifi.name || t('offline') : t('off'));
  const minute = useMinutes();
  const nightText = $derived.by(() => {
    if (!night.enabled) return t('off');
    if (night.mode !== 'schedule') return t(night.mode === 'sun' ? 'evening' : 'on');
    return inPeriod(new Date(minute.ms), night.from, night.to) ? t('until', { time: night.to }) : t('from', { time: night.from });
  });
  const focusText = $derived.by(() => {
    if (session.phase === 'idle') return t('off');
    if (!session.running) return t('paused');
    return t(session.phase === 'work' ? 'left' : 'rest', { n: Math.max(1, Math.ceil((session.endsAt - now.ms) / 60_000)) });
  });

  async function leave(work: () => Promise<void>): Promise<void> {
    if (await attempt(() => work().then(() => true))) hide();
  }
  const windows = (label: string, page: WindowsSettingsPage) => ({ label, run: () => void leave(() => call('open_windows_settings', { page })) });
  const hub = (label: string, page: HubPage, tab?: string) => ({ label, run: () => void leave(() => call('open_hub', { page, tab })) });
</script>

<div class="tiles" role="group" aria-label={t('tiles')}>
  {#if !system.known}
    <Tile icon={Wifi} name={t('wifi')} text={t('asking')} on={false} disabled onclick={() => {}} />
    <Tile icon={Bluetooth} name={t('bluetooth')} text={t('asking')} on={false} disabled onclick={() => {}} />
  {/if}
  {#if system.wifi.available}
    <Tile
      icon={system.wifi.on ? Wifi : WifiOff} name={t('wifi')} on={system.wifi.on} text={wifiText}
      onclick={() => void system.switchRadio('wifi', !system.wifi.on)} more={windows(t('wifiMore'), 'network')}
    />
  {/if}
  {#if system.bluetooth.available}
    <Tile
      icon={system.bluetooth.on ? Bluetooth : BluetoothOff} name={t('bluetooth')} on={system.bluetooth.on} text={t(system.busy('bluetooth') ? 'asking' : system.bluetooth.on ? 'on' : 'off')}
      onclick={() => void system.switchRadio('bluetooth', !system.bluetooth.on)} more={windows(t('bluetoothMore'), 'bluetooth')}
    />
  {/if}
  {#if enabled('nightLight')}
    <Tile icon={Moon} name={t('night')} on={night.enabled} text={nightText} onclick={() => patch({ nightLight: { enabled: !night.enabled } })} more={hub(t('nightMore'), 'focus', 'night')} />
  {/if}
  {#if enabled('focus')}
    <Tile icon={Timer} name={t('focus')} on={session.phase !== 'idle'} text={focusText} onclick={() => void attempt(() => call('focus_toggle'))} more={hub(t('focusMore'), 'focus', 'timer')} />
  {/if}
  <Tile icon={Zap} name={t('turbo')} on={turbo?.on ?? false} text={t(turbo?.on ? 'on' : 'off')} onclick={() => void attempt(() => call('turbo_set', { on: !turbo?.on }))} more={hub(t('turboMore'), 'cleanup', 'turbo')} />
  {#if discreet && discreet.status !== 'unsupported'}
    {const isOn = $derived(discreet.status !== 'off')}
    <Tile
      icon={discreet.status === 'partly' ? TriangleAlert : EyeOff} name={t('discreet')} title={t('discreetTitle')} on={isOn} warn={discreet.status === 'partly'} text={discreetText}
      onclick={() => void attempt(() => call('discreet_set', { on: !isOn }))} more={hub(t('discreetMore'), 'settings', 'privacy')}
    />
  {/if}
  {#if recent}
    <Tile
      icon={PanelsTopLeft} name={recent.name} title={t('workspaceTitle')} text={t(setup?.running ? 'asking' : 'workspace')} disabled={!!setup?.running}
      onclick={() => void leave(() => call('workspace_start', { id: recent.id }))} more={hub(t('workspaceMore'), 'workspaces')}
    />
  {/if}
  {#if enabled('dock') && app.settings.dock.hideTaskbar}
    <!-- The taskbar takes the focus only from the program in front, so the panel closes afterwards. -->
    <Tile icon={PanelBottomOpen} name={t('tray')} text={t('trayText')} title={t('trayTitle')} onclick={() => void leave(() => call('taskbar_peek'))} />
  {/if}
</div>

<style>
  .tiles { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 8px; }
</style>
