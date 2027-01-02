import { describe, expect, it } from 'vitest';
import { builtIn, candidates, fill, isSecret, parts, used } from './fill';

const names = (text: string) => candidates(text).map((c) => c.name);
const likely = (text: string) => candidates(text).filter((c) => c.likely).map((c) => c.name);

/** Texts with braces that are no placeholder. */
const UNTOUCHED = [
  '{"a":1,"b":{"c":[]}}', '{}', '{ a }', '{1..10}', '{a,b}', '{a:b}', '{a.b}',
  '${HOME}/bin', '#{7*7}', '{{7*7}}', '{{config}}', '{{config.items()}}', '{{ziel}}', '{{{ziel}}}', '*{ziel}', '@{ziel}', '%{ziel}', '\\{ziel}',
  '{% for x in y %}{% endfor %}', "awk '{print $1}'", 'find . -exec rm {} \\;', '@{a=1}', '${jndi:ldap://x/a}', '{php}{/php}'.replace('{php}', '{1php}'),
  '{3f2504e0-4f89-11d3-9a0c-0305e82c3301}', '%7B%7D%00%0d%0a', '{ziel', 'ziel}', '{_ziel}', '{-ziel}', `{${'a'.repeat(33)}}`,
];
/** Everything a tester keeps, as one text each. */
const PAYLOADS = [
  ...UNTOUCHED,
  '{"user":"{ziel}","id":{port}}', '<script>alert(1)</script>', "' OR 1=1 -- -", '\\\\srv\\c$\\{ziel}\\$&$1$$', 'a\tb\n\n  c  \n', '\ufeffBOM', 'e\u0301 \u202e \u200b 🦊👩‍💻',
  '\u001b[31m\u0007\u0001', '\\x00\\x41\\u0000', '`id`;$(id)|id&&id', 'HTB{flag_1}', '\\frac{a}{b}', "import {foo} from 'x'",
];

describe('candidates', () => {
  it('leaves braces with a meaning of their own alone', () => {
    for (const text of UNTOUCHED) expect(names(text), text).toEqual([]);
  });
  it('finds each name once, in order and in lower case', () => {
    expect(names('http://{Ziel}:{port}/{pfad}?{ziel}')).toEqual(['ziel', 'port', 'pfad']);
    expect(names('{ziel}{pfad}')).toEqual(['ziel', 'pfad']);
    expect(names('{"id":{id}}')).toEqual(['id']);
    expect(names('{größe_2}{a-b}{x}')).toEqual(['größe_2', 'a-b', 'x']);
    expect(names(`{${'a'.repeat(32)}}`)).toHaveLength(1);
  });
  it('doubts a name right behind a letter or digit', () => {
    expect(likely('HTB{flag} \\frac{a} a{n} 5{m} 𝒜{z}')).toEqual([]);
    expect(names('HTB{flag} \\frac{a} a{n} 5{m} 𝒜{z}')).toHaveLength(5);
    expect(likely("awk '{print}' import {foo} ({bar}) a_{baz}")).toEqual(['print', 'foo', 'bar', 'baz']);
    expect(likely('x{ziel} {ziel}')).toEqual(['ziel']);
  });
  it('skips a name whose lower case form the backend refuses', () => {
    expect(names('{İ}')).toEqual([]);
  });
});

describe('fill', () => {
  it('changes nothing without a field of that name', () => {
    for (const text of PAYLOADS) {
      expect(fill(text, [], { ziel: 'x' })).toBe(text);
      expect(fill(text, ['anders'], { anders: 'x', ziel: 'y' })).toBe(text);
      expect(parts(text, [], {}), text).toEqual([{ text }]);
    }
  });
  it('replaces only what is switched on', () => {
    expect(fill('nmap -p{port} {Ziel} {ziel} {print}', ['ziel', 'port'], { ziel: 'a.b', port: '80' })).toBe('nmap -p80 a.b a.b {print}');
    expect(fill('{"user":"{ziel}","id":{port}}{{ziel}}${ziel}', ['ziel', 'port'], { ziel: 'x', port: '7' })).toBe('{"user":"x","id":7}{{ziel}}${ziel}');
    expect(used('{b} {a} {c}', ['a', 'b', 'gone'])).toEqual(['b', 'a']);
  });
  it('takes a value as it is, whatever stands in it', () => {
    for (const value of PAYLOADS) expect(fill('<{a}|{b}>', ['a', 'b'], { a: value, b: 'B' })).toBe(`<${value}|B>`);
    expect(fill('{a} {b}', ['a', 'b'], { a: '{b}', b: '{a}' })).toBe('{b} {a}');
  });
  it('keeps a name without a value, also one that every object has', () => {
    expect(fill('{Ziel} {constructor}', ['ziel', 'constructor'], {})).toBe('{Ziel} {constructor}');
    expect(parts('x {Ziel}', ['ziel'], { ziel: '' })).toEqual([{ text: 'x ' }, { name: 'ziel', raw: '{Ziel}', value: '' }]);
  });
});

describe('built-in names', () => {
  const now = new Date(2027, 0, 2, 9, 5);
  const value = (name: string, clip: string | null = null) => builtIn(name, now, clip);
  it('work in both languages', () => {
    expect(['datum', 'date', 'uhrzeit', 'time'].map((name) => value(name))).toEqual(['02.01.2027', '2027-01-02', '09:05', '09:05']);
    expect(['zwischenablage', 'clipboard'].map((name) => value(name, ' a\r\nb\r\n\n'))).toEqual([' a\r\nb', ' a\r\nb']);
  });
  it('ask when the clipboard has no text', () => {
    expect([value('clipboard'), value('clipboard', '\n')]).toEqual([null, null]);
    expect(value('ziel', 'x')).toBeUndefined();
  });
});

it('hides what could be a password', () => {
  for (const name of ['passwort', 'password', 'pw', 'db_pass', 'nt-hash', 'api_key', 'pin', 'schlüssel', 'kennwort', 'wlan-kennwort', 'wlanpasswort', 'passwd', 'db_pwd', 'passphrase', 'apikey', 'otp', 'psk', 'credentials', 'geheimnis', 'zugangsdaten']) expect(isSecret(name), name).toBe(true);
  for (const name of ['ziel', 'port', 'keyword', 'pinguin', 'passage', 'hashcat', 'kennung']) expect(isSecret(name), name).toBe(false);
});
