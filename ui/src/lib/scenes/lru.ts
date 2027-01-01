/** Keeps the most recently used values up to a total weight. */
export class LruCache<T> {
  private items = new Map<string, { value: T; weight: number }>();
  private total = 0;

  constructor(private readonly limit: number, private readonly dropped: (value: T) => void = () => {}) {}

  get(key: string): T | undefined {
    const hit = this.items.get(key);
    if (!hit) return undefined;
    // A Map keeps insertion order, so moving the entry to the end marks it as fresh.
    this.items.delete(key);
    this.items.set(key, hit);
    return hit.value;
  }

  set(key: string, value: T, weight = 1): void {
    this.delete(key);
    this.items.set(key, { value, weight });
    this.total += weight;
    for (const oldest of this.items.keys()) {
      if (this.total <= this.limit || oldest === key) break;
      this.delete(oldest);
    }
  }

  delete(key: string): void {
    const item = this.items.get(key);
    if (!item) return;
    this.items.delete(key);
    this.total -= item.weight;
    this.dropped(item.value);
  }

  clear(): void {
    for (const key of [...this.items.keys()]) this.delete(key);
  }

  get size(): number {
    return this.items.size;
  }
}
