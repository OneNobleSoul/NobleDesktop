// Defaults for the browser demo and for tests. The real defaults come from noble-core;
// a Rust test compares this file's snapshot (defaults.json) with the Rust side.
import raw from './defaults.json';
import type { Settings } from './types';

export const defaultSettings = (): Settings => structuredClone(raw) as unknown as Settings;
