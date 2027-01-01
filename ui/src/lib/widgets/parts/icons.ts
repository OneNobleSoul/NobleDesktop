// App icons from the backend, kept for the lifetime of the window.
import { call } from '../../ipc';

const LIMIT = 300;
const icons = new Map<string, Promise<string>>();

/** Data URL, or an empty string when the app has no icon. Never rejects. */
export function appIcon(target: string): Promise<string> {
  let icon = icons.get(target);
  if (!icon) {
    icon = target ? call('app_icon', { target }).catch(() => '') : Promise.resolve('');
    if (icons.size >= LIMIT) icons.delete(icons.keys().next().value!);
    icons.set(target, icon);
  }
  return icon;
}
