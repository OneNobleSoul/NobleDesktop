import { expect, it } from 'vitest';
import { serviceFrom } from './service';

it('accepts https addresses only', () => {
  expect(serviceFrom('web.threema.ch', [])).toEqual({ id: 'threema', name: 'Threema', url: 'https://web.threema.ch/', enabled: true });
  expect(serviceFrom('https://www.example.org/chat', ['example'])?.id).toBe('example-2');
  for (const bad of ['', 'http://example.org', 'javascript:alert(1)', 'file:///c:/', 'localhost', 'https://a:b@example.org', 'https://']) expect(serviceFrom(bad, [])).toBeNull();
});
