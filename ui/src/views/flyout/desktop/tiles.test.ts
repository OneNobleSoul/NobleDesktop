import { expect, it } from 'vitest';
import { canPin, findTiles, type Tile } from './tiles';

const tile = (name: string, kind: Tile['kind'] = 'file', path = `C:\\Desktop\\${name}`) => ({ name, kind, path }) as Tile;

it('keeps the order until something is typed, then the best match leads', () => {
  const tiles = [tile('Papierkorb', 'bin', ''), tile('Urlaubsplan'), tile('Plan.pdf')];
  expect(findTiles(tiles, '')).toEqual(tiles);
  expect(findTiles(tiles, 'plan').map((x) => x.name)).toEqual(['Plan.pdf', 'Urlaubsplan']);
  expect(findTiles(tiles, 'korb').map((x) => x.kind)).toEqual(['bin']);
});

it('pins only what the dock can start', () => {
  const link = tile('Paint', 'program', 'C:\\Users\\Public\\Desktop\\Paint.lnk');
  expect(canPin(link, [])).toBe(true);
  expect(canPin(tile('Spiel', 'program', 'C:\\Desktop\\Spiel.url'), [])).toBe(false);
  expect(canPin(tile('Tool', 'program', '\\\\server\\desktop\\Tool.exe'), [])).toBe(false);
  expect(canPin(tile('Ordner', 'folder'), [])).toBe(false);
  expect(canPin(tile('Papierkorb', 'bin', ''), [])).toBe(false);
});

it('does not pin a program twice', () => {
  const link = tile('Paint', 'program', 'C:\\Desktop\\Paint.lnk');
  expect(canPin(link, [{ id: '1', name: 'Malen', target: 'c:\\desktop\\paint.lnk' }])).toBe(false);
  expect(canPin(link, [{ id: '1', name: 'Paint', target: 'shell:AppsFolder\\Paint_1!App' }])).toBe(false);
});
