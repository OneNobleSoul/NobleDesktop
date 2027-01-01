import { describe, expect, it } from 'vitest';
import { convert, findUnit, parseConversion, units } from './units';

const run = (input: string) => {
  const c = parseConversion(input);
  return c ? c.to.map((to) => [convert(Number(c.amount), c.from, to), to.id]) : null;
};

describe('units', () => {
  it.each([
    ['5 km in mi', 3.10685596119, 'mi'], ['72 f in c', 22.2222222222, '°C'], ['0°C to K', 273.15, 'K'], ['-40 °F nach °C', -40, '°C'],
    ['3 GB in MB', 3000, 'MB'], ['1 GiB in MiB', 1024, 'MiB'], ['90 min in h', 1.5, 'h'], ['100 mbit/s in mb/s', 12.5, 'MB/s'],
    ['6 ft in in', 72, 'in'], ['10 zoll in cm', 25.4, 'cm'], ['5 fl oz in ml', 147.867647813, 'ml'], ['150 PS in kW', 110.3248125, 'kW'], ['180° in rad', 3.14159265359, 'rad'],
  ])('%s', (input, value, unit) => {
    const [[got, id]] = run(input) as [[number, string]];
    expect(id).toBe(unit);
    expect(got).toBeCloseTo(value, 8);
  });

  it('suggests counterparts without a target', () => {
    expect(run('10 mi')).toEqual([[16.09344, 'km']]);
    expect(run('36 km/h')!.map((r) => r[1])).toEqual(['mph', 'm/s']);
  });

  it('refuses mixed dimensions and plain text', () => {
    expect(parseConversion('5 km in kg')).toBeNull();
    expect(parseConversion('5 km in foo')).toBeNull();
    expect(parseConversion('meeting in m')).toBeNull();
    expect(parseConversion('km')).toBeNull();
    expect(parseConversion('')).toBeNull();
  });

  it('keeps capital letters apart where they matter', () => {
    expect(findUnit('MB')?.id).toBe('MB');
    expect(findUnit('mbit')?.id).toBe('Mbit');
    expect(findUnit('ms')?.dimension).toBe('time');
  });

  it('converts back and forth without drift', () => {
    for (const a of units) for (const b of units) if (a.dimension === b.dimension) expect(convert(convert(12.5, a, b), b, a) / 12.5).toBeCloseTo(1, 4);
  });
});
