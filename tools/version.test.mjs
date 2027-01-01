import assert from 'node:assert/strict';
import test from 'node:test';
import { next } from './version.mjs';

test('the first release takes the version of the repository', () => {
  assert.equal(next('0.1.0', []), '0.1.0');
  assert.equal(next('0.1.0', ['nightly', 'v0.9', 'v1.0.0-beta']), '0.1.0');
});

test('every further one counts up from the newest', () => {
  assert.equal(next('0.1.0', ['v0.1.0']), '0.1.1');
  assert.equal(next('0.1.0', ['v0.1.9', 'v0.1.10', 'v0.1.2']), '0.1.11');
});

test('a raised version wins', () => {
  assert.equal(next('0.2.0', ['v0.1.10']), '0.2.0');
  assert.equal(next('0.2.0', ['v0.1.10', 'v0.2.0']), '0.2.1');
});

test('nonsense in the repository is an error', () => assert.throws(() => next('latest', [])));
