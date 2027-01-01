import { describe, expect, it } from 'vitest';
import { folderName, shorten, trail } from './folders';

const home = 'C:\\Users\\Mia';
const names = (path: string, searched: string[]) => trail(path, searched).map((step) => (typeof step === 'string' ? step : step.de));

describe('trail', () => {
  it('starts with the searched folder around the file', () => {
    const searched = [home, `${home}\\Documents`, 'D:\\'];
    expect(names(`${home}\\Documents\\Kunden\\Meier\\a.pdf`, searched)).toEqual(['Dokumente', 'Kunden', 'Meier']);
    expect(names(`${home.toLowerCase()}\\documents\\a.pdf`, searched)).toEqual(['Dokumente']);
    expect(names(`${home}\\Projekte\\a.pdf`, searched)).toEqual(['Mia', 'Projekte']);
    expect(names('D:\\Fotos\\a.jpg', searched)).toEqual(['D:', 'Fotos']);
  });
  it('shows the whole way when the file is a searched folder itself or lies elsewhere', () => {
    expect(names(`${home}\\Documents`, [`${home}\\Documents`])).toEqual(['C:', 'Users', 'Mia']);
    expect(names(`${home}\\Documents2\\a.pdf`, [`${home}\\Documents`])).toEqual(['C:', 'Users', 'Mia', 'Documents2']);
  });
  it('translates only names Windows translates as well', () => {
    expect(folderName(`${home}\\OneDrive\\Pictures\\`)).toEqual({ de: 'Bilder', en: 'Pictures' });
    expect(folderName('E:\\')).toBe('E:');
    expect(folderName('E:\\Musik')).toBe('Musik');
  });
});

describe('shorten', () => {
  const steps = ['Dokumente', 'Kunden', 'Meier', '2024', 'Rechnungen'];
  it('keeps the start and as much of the end as fits', () => {
    expect(shorten(steps, 100)).toBe('Dokumente › Kunden › Meier › 2024 › Rechnungen');
    expect(shorten(steps, 40)).toBe('Dokumente › … › 2024 › Rechnungen');
    expect(shorten(steps, 5)).toBe('Dokumente › … › Rechnungen');
  });
  it('has nothing to leave out in short paths', () => {
    expect(shorten(['Dokumente'], 3)).toBe('Dokumente');
    expect(shorten(['Dokumente', 'Kunden'], 3)).toBe('Dokumente › Kunden');
    expect(shorten([], 3)).toBe('');
  });
});
