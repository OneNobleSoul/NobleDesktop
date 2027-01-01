export type Sketch = 'time' | 'number' | 'dial' | 'month' | 'weather' | 'list' | 'text' | 'media' | 'graph' | 'bars' | 'photo' | 'grid' | 'moon';

export const sketches: Record<string, Sketch> = {
  clock: 'time', worldClock: 'time', countdown: 'number', focus: 'number', analogClock: 'dial', calendar: 'month', weather: 'weather',
  tasks: 'list', reading: 'list', reminders: 'list', messages: 'list', clipboard: 'list', shelf: 'list', note: 'text', media: 'media',
  system: 'graph', network: 'graph', disks: 'bars', mixer: 'bars', photo: 'photo', launcher: 'grid', moon: 'moon', habits: 'month', water: 'number', board: 'photo', quote: 'text',
  playtime: 'bars', crosshair: 'dial', agents: 'text',
};

/** Kind of drawing that stands for a widget in a miniature. */
export const sketchOf = (kind: string): Sketch => sketches[kind] ?? 'list';
