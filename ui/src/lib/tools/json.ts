export type JsonResult = { ok: true; pretty: string; compact: string; kind: 'object' | 'array' | 'value'; entries: number } | { ok: false; line: number; column: number };

export function formatJson(text: string, indent = 2): JsonResult {
  try {
    const value: unknown = JSON.parse(text);
    const isArray = Array.isArray(value);
    const isObject = typeof value === 'object' && value !== null && !isArray;
    return {
      ok: true,
      pretty: JSON.stringify(value, null, indent),
      compact: JSON.stringify(value),
      kind: isArray ? 'array' : isObject ? 'object' : 'value',
      entries: isArray ? value.length : isObject ? Object.keys(value).length : 0,
    };
  } catch {
    return { ok: false, ...locate(text, firstError(text)) };
  }
}

function locate(text: string, at: number): { line: number; column: number } {
  const before = text.slice(0, at).split('\n');
  return { line: before.length, column: before.at(-1)!.length + 1 };
}

/** Browsers describe the position of an error differently, so a small scanner finds it. */
function firstError(text: string): number {
  let i = 0;
  const space = () => {
    while (' \t\n\r'.includes(text[i] ?? 'x')) i++;
  };
  const token = (pattern: RegExp): boolean => {
    pattern.lastIndex = i;
    const hit = pattern.exec(text);
    if (hit) i += hit[0].length;
    return hit !== null;
  };
  const key = (): boolean => {
    if (!string()) return false;
    space();
    if (text[i] !== ':') return false;
    i++;
    return true;
  };
  const string = () => token(/"(?:[^"\\\u0000-\u001f]|\\(?:["\\/bfnrt]|u[0-9a-fA-F]{4}))*"/y);

  // Every open bracket waits on a stack, so depth is not limited by recursion.
  const open: ('{' | '[')[] = [];
  for (;;) {
    space();
    const c = text[i];
    let closed = true;
    if (c === '{' || c === '[') {
      i++;
      space();
      if (text[i] === (c === '{' ? '}' : ']')) i++;
      else {
        open.push(c);
        closed = false;
        if (c === '{' && !key()) return i;
      }
    } else if (!string() && !token(/-?(?:0|[1-9]\d*)(?:\.\d+)?(?:[eE][-+]?\d+)?|true|false|null/y)) return i;

    while (closed) {
      space();
      const parent = open.at(-1);
      if (!parent) return i;
      if (text[i] === (parent === '{' ? '}' : ']')) {
        i++;
        open.pop();
      } else if (text[i] === ',') {
        i++;
        space();
        if (parent === '{' && !key()) return i;
        closed = false;
      } else return i;
    }
  }
}
