import type { Tool } from './marks';

/** One letter for each tool. */
export const TOOL_KEYS: Record<Tool, string> = { crop: 'c', arrow: 'a', line: 'l', box: 'r', text: 't', highlight: 'm', black: 'b', mosaic: 'p' };
const TOOLS = new Map(Object.entries(TOOL_KEYS).map(([tool, key]) => [key, tool as Tool]));

export type Command =
  | { do: 'copy' | 'save' | 'undo' | 'redo' | 'fit' | 'full' | 'closer' | 'further' | 'apply' | 'escape' | 'nothing' }
  | { do: 'use'; tool: Tool };

/**
 * What a key does in the editor. `nothing` is a key of the browser that must not act, such as loading the page
 * again, which would lose every mark. `typing`: the focus is in a text, and the usual keys belong to it. Without
 * something `selected` there, Ctrl+C can only mean the picture.
 */
export function commandOf(e: Pick<KeyboardEvent, 'key' | 'ctrlKey' | 'altKey' | 'shiftKey' | 'repeat'>, typing: boolean, selected = false): Command | undefined {
  const key = e.key.toLowerCase();
  if (key === 'f5' || key === 'f3' || key === 'f7') return { do: 'nothing' };
  // Ctrl and Alt together is AltGr.
  if (e.altKey) return undefined;
  if (e.ctrlKey) {
    if (['r', 'p', 'f', 'g', 'u', 'j'].includes(key)) return { do: 'nothing' };
    if (key === 's') return { do: e.repeat ? 'nothing' : 'save' };
    if (typing && (key !== 'c' || selected)) return undefined;
    switch (key) {
      case 'c': return { do: e.repeat ? 'nothing' : 'copy' };
      case 'z': return { do: e.shiftKey ? 'redo' : 'undo' };
      case 'y': return { do: 'redo' };
      case '0': return { do: 'fit' };
      case '1': return { do: 'full' };
      case '+': case '=': return { do: 'closer' };
      case '-': return { do: 'further' };
      default: return undefined;
    }
  }
  if (typing) return undefined;
  if (key === 'escape') return { do: 'escape' };
  if (key === 'enter') return { do: 'apply' };
  const tool = TOOLS.get(key);
  return tool && { do: 'use', tool };
}
