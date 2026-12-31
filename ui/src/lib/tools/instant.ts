// Answers the palette gives while typing: calculations, units, bases, colours, dates and pasted tokens.
import type { LocalText } from '../types';
import { formatInBase, parseBaseQuery, type Base } from './bases';
import { calculate, type CalcProblem } from './calc';
import { parseColor, toHex, toHsl, toOklch, toRgb } from './color';
import { formatResult } from './format';
import { parseTime } from './time';
import { parsePrefix, timeRows, toolbox, type ToolContext, type ToolResult, type ToolRow } from './toolbox';
import { convert, parseConversion } from './units';

const BASE_NAMES: Record<Base, LocalText> = {
  dec: { de: 'Dezimal', en: 'Decimal' }, hex: 'Hex', bin: { de: 'Binär', en: 'Binary' }, oct: { de: 'Oktal', en: 'Octal' },
};
const RESULT: LocalText = { de: 'Ergebnis', en: 'Result' };
/** Other problems only mean that the text is no calculation. */
const PROBLEMS: Partial<Record<CalcProblem, LocalText>> = {
  divideByZero: { de: 'Durch null lässt sich nicht teilen.', en: 'You cannot divide by zero.' },
  undefined: { de: 'Diese Rechnung hat kein Ergebnis.', en: 'This calculation has no result.' },
};

function color(query: string): ToolRow[] | null {
  const c = parseColor(query);
  if (!c) return null;
  const swatch = toHex(c);
  return [
    { label: 'HEX', value: toHex(c), swatch }, { label: 'RGB', value: toRgb(c), swatch }, { label: 'HSL', value: toHsl(c), swatch }, { label: 'OKLCH', value: toOklch(c), swatch },
  ];
}

function base(query: string): ToolRow[] | null {
  const q = parseBaseQuery(query);
  if (!q) return null;
  const targets: Base[] = q.to ? [q.to] : (['dec', 'hex', 'bin', 'oct'] as const).filter((b) => b !== q.from);
  return targets.map((b) => {
    const value = formatInBase(q.value, b);
    return { label: BASE_NAMES[b], value, copy: value.replaceAll(' ', '') };
  });
}

function number(value: number, unit: string, label: LocalText, { locale }: ToolContext): ToolRow {
  const suffix = unit ? ` ${unit}` : '';
  return { label, value: formatResult(value, locale) + suffix, copy: formatResult(value, locale, false) };
}

function conversion(query: string, context: ToolContext): ToolRow[] | null {
  const c = parseConversion(query);
  const amount = c && calculate(c.amount, { decimalComma: context.locale === 'de' });
  if (!c || !amount || !amount.ok) return null;
  const from = `${formatResult(amount.value, context.locale)} ${c.from.id}`;
  return c.to.map((to) => number(convert(amount.value, c.from, to), to.id, from, context));
}

function calculation(query: string, context: ToolContext): ToolResult | null {
  const r = calculate(query, { decimalComma: context.locale === 'de' });
  const error = r.ok ? undefined : PROBLEMS[r.problem];
  if (error) return { rows: [], error };
  return r.ok && r.operation ? { rows: [number(r.value, '', RESULT, context)] } : null;
}

function date(query: string, context: ToolContext): ToolRow[] | null {
  const parsed = parseTime(query, context.now);
  return parsed && timeRows(parsed, context);
}

const run = (id: string, input: string, context: ToolContext) => toolbox.find((t) => t.id === id)!.run(input, context);

/** Null when the query is an ordinary search. */
export async function instantAnswer(query: string, context: ToolContext): Promise<ToolResult | null> {
  const text = query.trim();
  if (!text) return null;
  const rows = color(text) ?? base(text) ?? conversion(text, context) ?? date(text, context);
  if (rows) return { rows };
  const result = calculation(text, context);
  if (result) return result;
  const direct = parsePrefix(query);
  if (direct) return direct.tool.run(direct.input, context);
  if (/^(bearer\s+)?eyJ[\w-]+\.[\w-]+\.[\w-]*$/i.test(text)) return run('jwt', text, context);
  if (/^[\d.]+\/\d{1,2}$|^[\da-f:]+:[\da-f:]*\/\d{1,3}$/i.test(text)) return run('cidr', text, context);
  return /^[[{][\s\S]*[\]}]$/.test(text) ? run('json', text, context) : null;
}
