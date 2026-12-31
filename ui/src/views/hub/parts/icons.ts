import { call } from '$lib/ipc';

const icons = new Map<string, Promise<string>>();

/** Icon of a program as data URL, or an empty string. Missing icons are normal and no error. */
export function appIcon(target: string): Promise<string> {
  if (!target) return Promise.resolve('');
  let icon = icons.get(target);
  if (!icon) {
    icon = call('app_icon', { target }).catch(() => '');
    icons.set(target, icon);
  }
  return icon;
}
