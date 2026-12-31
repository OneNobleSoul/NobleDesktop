// Calculator with its own parser. Nothing is ever passed to eval.
//
//   sum     = product (('+' | '-') product)*
//   product = unary (('*' | '/' | 'mod' | 'of') unary | implicit factor)*
//   unary   = ('+' | '-') unary | power
//   power   = postfix ('^' unary)?
//   postfix = primary ('!' | '%')*

export type CalcProblem = 'syntax' | 'divideByZero' | 'undefined' | 'unknownName';
export type CalcResult = { ok: true; value: number; /** False for a lone number. */ operation: boolean } | { ok: false; problem: CalcProblem };

export interface CalcOptions {
  /** German notation: 1.234,56 instead of 1,234.56. */
  decimalComma: boolean;
}

type Token = { type: 'number'; value: number } | { type: 'name' | 'op'; value: string };

class Problem extends Error {
  constructor(readonly kind: CalcProblem) {
    super(kind);
  }
}

const CONSTANTS: Record<string, number> = { pi: Math.PI, π: Math.PI, e: Math.E, tau: Math.PI * 2, phi: (1 + Math.sqrt(5)) / 2 };

const FUNCTIONS: Record<string, (...args: number[]) => number> = {
  sqrt: Math.sqrt, wurzel: Math.sqrt, cbrt: Math.cbrt, abs: Math.abs, sin: Math.sin, cos: Math.cos, tan: Math.tan,
  asin: Math.asin, acos: Math.acos, atan: Math.atan, ln: Math.log, log: Math.log10, log2: Math.log2, exp: Math.exp,
  floor: Math.floor, ceil: Math.ceil, min: Math.min, max: Math.max,
  round: (n, digits = 0) => Math.round(n * 10 ** digits) / 10 ** digits,
  deg: (rad) => (rad * 180) / Math.PI,
  rad: (deg) => (deg * Math.PI) / 180,
  avg: (...n) => n.reduce((a, b) => a + b, 0) / n.length,
};

const SAME: Record<string, string> = { '×': '*', '·': '*', '÷': '/', ':': '/', '−': '-', '–': '-' };
const PREFIXES: Record<string, [base: number, digits: string]> = { '0x': [16, '0123456789abcdef'], '0b': [2, '01'], '0o': [8, '01234567'] };
const isDigit = (c: string | undefined) => c !== undefined && c >= '0' && c <= '9';
const isLetter = (c: string | undefined) => c !== undefined && (c === 'π' || (c.toLowerCase() >= 'a' && c.toLowerCase() <= 'z'));

/** Reads a decimal number with thousands separators and exponent. */
function readNumber(text: string, start: number, commaIsDecimal: boolean): { value: number; end: number } {
  const [point, group] = commaIsDecimal ? [',', '.'] : ['.', ','];
  let i = start;
  while (isDigit(text[i])) i++;
  let digits = text.slice(start, i);
  // A separator only groups when exactly three digits follow each time.
  let end = i;
  let grouped = '';
  while (text[end] === group && isDigit(text[end + 1]) && isDigit(text[end + 2]) && isDigit(text[end + 3]) && !isDigit(text[end + 4])) {
    grouped += text.slice(end + 1, end + 4);
    end += 4;
  }
  // In German notation a single `1.234` is more often a decimal than a thousand.
  const isGroup = grouped !== '' && digits.length <= 3 && (group === ',' || grouped.length > 3 || text[end] === point);
  if (isGroup) {
    digits += grouped;
    i = end;
  }
  let fraction = '';
  const decimal = text[i] === point || (!isGroup && text[i] === group) ? i : -1;
  if (decimal >= 0 && isDigit(text[decimal + 1])) {
    i = decimal + 1;
    while (isDigit(text[i])) fraction += text[i++];
  }
  let exponent = '';
  const sign = text[i + 1] === '-' || text[i + 1] === '+' ? 1 : 0;
  if ((text[i] === 'e' || text[i] === 'E') && isDigit(text[i + 1 + sign])) {
    exponent = text.slice(i + 1, i + 1 + sign);
    i += 1 + sign;
    while (isDigit(text[i])) exponent += text[i++];
  }
  return { value: Number(`${digits || '0'}.${fraction || '0'}e${exponent || '0'}`), end: i };
}

function tokenize(text: string, options: CalcOptions): Token[] {
  const tokens: Token[] = [];
  // In `max(1,2)` the comma separates arguments, in `max(1,5; 2)` it is a decimal comma.
  const calls: boolean[] = [];
  let i = 0;
  while (i < text.length) {
    const c = text[i]!;
    if (c === ' ' || c === '\t' || c === '\u00a0' || c === '_') i++;
    else if (c === '0' && PREFIXES[text.slice(i, i + 2).toLowerCase()]) {
      const [base, allowed] = PREFIXES[text.slice(i, i + 2).toLowerCase()]!;
      let end = i + 2;
      while (end < text.length && allowed.includes(text[end]!.toLowerCase())) end++;
      if (end === i + 2) throw new Problem('syntax');
      tokens.push({ type: 'number', value: parseInt(text.slice(i + 2, end), base) });
      i = end;
    } else if (isDigit(c) || ((c === '.' || c === ',') && isDigit(text[i + 1]) && !calls.at(-1))) {
      const separates = calls.at(-1) === true;
      const cut = separates ? firstComma(text, i) : text.length;
      const { value, end } = readNumber(text.slice(0, cut), i, options.decimalComma && !separates);
      tokens.push({ type: 'number', value });
      i = end;
    } else if (isLetter(c)) {
      let end = i;
      while (isLetter(text[end]) || (end > i && isDigit(text[end]))) end++;
      tokens.push({ type: 'name', value: text.slice(i, end).toLowerCase() });
      i = end;
    } else if (c === '*' && text[i + 1] === '*') {
      tokens.push({ type: 'op', value: '^' });
      i += 2;
    } else {
      const op = SAME[c] ?? c;
      if (!'+-*/^!%(),;'.includes(op)) throw new Problem('syntax');
      if (op === '(') calls.push(tokens.at(-1)?.type === 'name' && commaSeparates(text, i));
      if (op === ')') calls.pop();
      tokens.push({ type: 'op', value: op === ';' ? ',' : op });
      i++;
    }
  }
  return tokens;
}

function firstComma(text: string, from: number): number {
  const at = text.indexOf(',', from);
  return at < 0 ? text.length : at;
}

/** A semicolon anywhere in the brackets means that commas belong to numbers. */
function commaSeparates(text: string, open: number): boolean {
  let depth = 0;
  for (let i = open; i < text.length; i++) {
    if (text[i] === '(') depth++;
    if (text[i] === ')' && --depth === 0) return true;
    if (text[i] === ';' && depth === 1) return false;
  }
  return true;
}

class Parser {
  private at = 0;
  private depth = 0;
  operation = false;
  constructor(private readonly tokens: Token[]) {}

  parse(): number {
    const value = this.sum();
    if (this.at < this.tokens.length) throw new Problem('syntax');
    return value;
  }

  private is(value: string): boolean {
    const t = this.tokens[this.at];
    return t !== undefined && t.type !== 'number' && t.value === value;
  }

  private take(value: string): boolean {
    if (!this.is(value)) return false;
    this.at++;
    return true;
  }

  /** `150 + 19%` means 19 percent of 150, as on every pocket calculator. */
  private percentOf(base: number, start: number, value: number): number {
    const last = this.tokens[this.at - 1];
    const single = this.at - start === 2 && last?.type === 'op' && last.value === '%';
    return single ? base * value : value;
  }

  private sum(): number {
    let left = this.product();
    for (;;) {
      const plus = this.is('+');
      if (!plus && !this.is('-')) return left;
      const start = ++this.at;
      const right = this.percentOf(left, start, this.product());
      this.operation = true;
      left = plus ? left + right : left - right;
    }
  }

  private product(): number {
    let left = this.unary();
    for (;;) {
      if (this.take('*') || this.take('of') || this.take('von')) left *= this.unary();
      else if (this.take('/')) left = divide(left, this.unary());
      else if (this.take('mod') || this.take('%')) {
        const right = this.unary();
        if (right === 0) throw new Problem('divideByZero');
        left %= right;
      } else if (this.startsOperand() && this.tokens[this.at]!.type !== 'number') left *= this.power();
      else return left;
      this.operation = true;
    }
  }

  private startsOperand(offset = 0): boolean {
    const t = this.tokens[this.at + offset];
    if (!t) return false;
    if (t.type === 'number') return true;
    return t.type === 'name' ? !['mod', 'of', 'von'].includes(t.value) : t.value === '(';
  }

  private unary(): number {
    if (this.take('-')) return -this.unary();
    if (this.take('+')) return this.unary();
    return this.power();
  }

  private power(): number {
    const base = this.postfix();
    if (!this.take('^')) return base;
    this.operation = true;
    return base ** this.unary();
  }

  private postfix(): number {
    let value = this.primary();
    for (;;) {
      if (this.take('!')) value = factorial(value);
      // `10 % 3` is a remainder, `10%` a percentage.
      else if (this.is('%') && !this.startsOperand(1)) {
        this.at++;
        value /= 100;
      } else return value;
      this.operation = true;
    }
  }

  private primary(): number {
    if (++this.depth > 200) throw new Problem('syntax');
    try {
      const t = this.tokens[this.at++];
      if (!t) throw new Problem('syntax');
      if (t.type === 'number') return t.value;
      if (t.type === 'name') return this.name(t.value);
      if (t.value !== '(') throw new Problem('syntax');
      const value = this.sum();
      if (!this.take(')') && this.at < this.tokens.length) throw new Problem('syntax');
      return value;
    } finally {
      this.depth--;
    }
  }

  private name(name: string): number {
    const constant = CONSTANTS[name];
    if (constant !== undefined && Object.hasOwn(CONSTANTS, name)) return constant;
    if (!Object.hasOwn(FUNCTIONS, name)) throw new Problem('unknownName');
    if (!this.take('(')) throw new Problem('syntax');
    this.operation = true;
    const args = [this.sum()];
    while (this.take(',')) args.push(this.sum());
    if (!this.take(')') && this.at < this.tokens.length) throw new Problem('syntax');
    return FUNCTIONS[name]!(...args);
  }
}

function divide(a: number, b: number): number {
  if (b === 0) throw new Problem('divideByZero');
  return a / b;
}

function factorial(n: number): number {
  if (n < 0 || !Number.isInteger(n) || n > 170) throw new Problem('undefined');
  let out = 1;
  for (let i = 2; i <= n; i++) out *= i;
  return out;
}

export function calculate(input: string, options: CalcOptions): CalcResult {
  const text = input.trim().replace(/^=|=$/g, '').trim();
  if (!text || text.length > 500) return { ok: false, problem: 'syntax' };
  try {
    const parser = new Parser(tokenize(text, options));
    const value = parser.parse();
    if (!Number.isFinite(value)) return { ok: false, problem: 'undefined' };
    return { ok: true, value: Number(value.toPrecision(14)), operation: parser.operation };
  } catch (e) {
    return { ok: false, problem: e instanceof Problem ? e.kind : 'syntax' };
  }
}
