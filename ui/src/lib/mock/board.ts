import type { BoardDoc, BoardImage } from '../types';
import type { Emit, Handlers } from './features';

export function boardMock(
  _emit: Emit,
  _empty: boolean,
): Handlers<
  | 'board_list' | 'board_load' | 'board_save' | 'board_delete' | 'board_inbox' | 'board_image_add' | 'board_image_url' | 'board_image_save'
  | 'board_image_copy' | 'board_image_cutout' | 'board_image_enlarge' | 'board_export' | 'web_open'
> {
  const boards = new Map<string, BoardDoc>();
  const pictures = new Map<string, string>();
  const add = (url: string, source: string): BoardImage => {
    const file = `${crypto.randomUUID()}.png`;
    pictures.set(file, url);
    return { file, width: 640, height: 480, source };
  };
  return {
    board_list: () => [...boards.values()].map(({ id, name, paper, createdAt, updatedAt }) => ({ id, name, paper, createdAt, updatedAt })),
    board_load: ({ id }) => {
      const doc = boards.get(id);
      if (!doc) throw new Error(`not found: ${id}`);
      return structuredClone(doc);
    },
    board_save: ({ doc }) => {
      const saved = { ...structuredClone(doc), id: doc.id || crypto.randomUUID(), createdAt: doc.createdAt || Date.now(), updatedAt: Date.now() };
      boards.set(saved.id, saved);
      const { id, name, paper, createdAt, updatedAt } = saved;
      return { id, name, paper, createdAt, updatedAt };
    },
    board_delete: ({ id }) => void boards.delete(id),
    board_inbox: () => [],
    board_image_add: ({ data, path, source }) => add(data ?? path ?? '', source),
    board_image_url: ({ file }) => pictures.get(file) ?? '',
    board_image_save: () => null,
    board_image_copy: () => {},
    board_image_cutout: ({ file }) => add(pictures.get(file) ?? '', ''),
    board_image_enlarge: ({ file }) => add(pictures.get(file) ?? '', ''),
    board_export: () => null,
    web_open: () => {},
  };
}
