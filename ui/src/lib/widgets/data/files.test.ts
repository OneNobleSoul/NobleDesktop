import { expect, it } from 'vitest';
import { baseName, fileList, fileType } from './files';

it('reads names and types', () => {
  expect(fileType('Bericht.pdf')).toBe('PDF');
  expect(fileType('archiv.tar.gz')).toBe('GZ');
  expect(fileType('.gitignore')).toBe('');
  expect(fileType('Notiz.markdown')).toBe('');
  expect(baseName('C:\\Users\\Mia\\Fotos\\')).toBe('Fotos');
  expect(baseName('/home/mia/a.txt')).toBe('a.txt');
  expect(fileList('C:\\a\\b.txt\r\nC:\\c\n')).toEqual(['b.txt', 'c']);
});
