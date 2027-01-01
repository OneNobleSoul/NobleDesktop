// Icons of programs, loaded once per target and shared by dock, mixer and palette.
import { call } from '../ipc';

const LIMIT = 240;

export class IconCache {
  private readonly entries = new Map<string, Promise<string>>();
  constructor(private readonly load: (target: string) => Promise<string>) {}

  /** Data URL, or an empty string when there is no icon. */
  get(target: string): Promise<string> {
    if (!target) return Promise.resolve('');
    const key = target.toLowerCase();
    const known = this.entries.get(key);
    if (known) {
      // Moving it to the end keeps the least recently used entry in front.
      this.entries.delete(key);
      this.entries.set(key, known);
      return known;
    }
    const icon: Promise<string> = this.load(target).catch(() => {
      // The next request may work, for example after an update of the program.
      if (this.entries.get(key) === icon) this.entries.delete(key);
      return '';
    });
    this.entries.set(key, icon);
    if (this.entries.size > LIMIT) this.entries.delete(this.entries.keys().next().value!);
    return icon;
  }
}

const cache = new IconCache((target) => call('app_icon', { target }));
export const appIcon = (target: string): Promise<string> => cache.get(target);
