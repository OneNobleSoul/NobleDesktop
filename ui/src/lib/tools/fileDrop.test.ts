import { afterEach, expect, it } from 'vitest';
import { onFileDrop, refuseDrop } from './fileDrop';

function send(type: 'dragover' | 'drop', target: Element, types: string[]): Event {
  const event = new Event(type, { bubbles: true, cancelable: true });
  Object.defineProperty(event, 'dataTransfer', { value: { types, files: [], dropEffect: 'copy' } });
  target.dispatchEvent(event);
  return event;
}
const stops: (() => void)[] = [];
function listen(): void {
  for (const type of ['dragover', 'drop'] as const) {
    window.addEventListener(type, refuseDrop);
    stops.push(() => window.removeEventListener(type, refuseDrop));
  }
}
afterEach(() => {
  for (const stop of stops.splice(0)) stop();
  document.body.innerHTML = '';
});

it('refuses files and links that nobody takes', () => {
  document.body.innerHTML = '<main></main><input>';
  listen();
  for (const type of ['dragover', 'drop'] as const) {
    for (const [selector, types] of [['main', ['Files']], ['input', ['Files']], ['main', ['text/uri-list']]] as const) {
      const event = send(type, document.querySelector(selector)!, [...types]);
      expect(event.defaultPrevented).toBe(true);
      expect((event as DragEvent).dataTransfer!.dropEffect).toBe('none');
    }
  }
});

it('still lets text be dragged into fields', () => {
  document.body.innerHTML = '<input>';
  listen();
  expect(send('drop', document.querySelector('input')!, ['text/plain']).defaultPrevented).toBe(false);
});

it('does not touch what a page handles itself', () => {
  stops.push(onFileDrop({ hover: () => {}, drop: () => {} }));
  listen();
  const event = send('dragover', document.body, ['Files']);
  expect((event as DragEvent).dataTransfer!.dropEffect).toBe('copy');
});
