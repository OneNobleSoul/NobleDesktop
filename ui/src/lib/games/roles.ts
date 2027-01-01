import CloudFog from '@lucide/svelte/icons/cloud-fog';
import ScanEye from '@lucide/svelte/icons/scan-eye';
import Shield from '@lucide/svelte/icons/shield';
import Swords from '@lucide/svelte/icons/swords';
import type { Component } from 'svelte';
import type { LocalText } from '../types';
import type { Role } from './agents';

export const roleInfo: Record<Role, { name: LocalText; plural: LocalText; icon: Component }> = {
  duelist: { name: { de: 'Duellant', en: 'Duelist' }, plural: { de: 'Duellanten', en: 'Duelists' }, icon: Swords },
  initiator: { name: { de: 'Initiator', en: 'Initiator' }, plural: { de: 'Initiatoren', en: 'Initiators' }, icon: ScanEye },
  controller: { name: { de: 'Taktiker', en: 'Controller' }, plural: { de: 'Taktiker', en: 'Controllers' }, icon: CloudFog },
  sentinel: { name: { de: 'Wächter', en: 'Sentinel' }, plural: { de: 'Wächter', en: 'Sentinels' }, icon: Shield },
};
