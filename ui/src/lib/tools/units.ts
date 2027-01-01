// Unit conversion. Every unit is a factor to the base unit of its dimension,
// temperatures also have an offset.

export type Dimension = 'length' | 'mass' | 'volume' | 'area' | 'speed' | 'time' | 'data' | 'rate' | 'temperature' | 'energy' | 'power' | 'pressure' | 'angle';

export interface Unit {
  id: string;
  dimension: Dimension;
  factor: number;
  offset: number;
  names: string[];
}

type Row = [id: string, factor: number, names: string, offset?: number];

const TABLE: Record<Dimension, Row[]> = {
  length: [
    ['nm', 1e-9, 'nanometer nanometre'], ['µm', 1e-6, 'um mikrometer micrometer'], ['mm', 1e-3, 'millimeter millimetre'], ['cm', 1e-2, 'zentimeter centimeter centimetre'],
    ['m', 1, 'meter metre meters'], ['km', 1e3, 'kilometer kilometre kilometers'], ['in', 0.0254, 'inch inches zoll "'], ['ft', 0.3048, "fuß fuss foot feet '"],
    ['yd', 0.9144, 'yard yards'], ['mi', 1609.344, 'mile miles meile meilen'], ['nmi', 1852, 'sm seemeile seemeilen'], ['ly', 9.4607304725808e15, 'lichtjahr lichtjahre lightyear lightyears'],
  ],
  mass: [
    ['mg', 1e-6, 'milligramm milligram'], ['g', 1e-3, 'gramm gram grams'], ['kg', 1, 'kilo kilogramm kilogram'], ['t', 1e3, 'tonne tonnen ton tons'],
    ['oz', 0.028349523125, 'unze unzen ounce ounces'], ['lb', 0.45359237, 'lbs pound pounds'], ['st', 6.35029318, 'stone'],
  ],
  volume: [
    ['ml', 1e-3, 'milliliter millilitre'], ['cl', 1e-2, 'zentiliter'], ['l', 1, 'liter litre liters'], ['m³', 1e3, 'm3 kubikmeter'],
    ['tsp', 0.00492892159375, 'teelöffel teaspoon'], ['tbsp', 0.01478676478125, 'esslöffel tablespoon'], ['fl oz', 0.0295735295625, 'floz'],
    ['cup', 0.2365882365, 'cups tasse tassen'], ['pt', 0.473176473, 'pint pints'], ['gal', 3.785411784, 'gallon gallons gallone gallonen'],
  ],
  area: [
    ['cm²', 1e-4, 'cm2'], ['m²', 1, 'm2 qm quadratmeter sqm'], ['a', 100, 'ar'], ['ha', 1e4, 'hektar hectare hectares'], ['km²', 1e6, 'km2'],
    ['ft²', 0.09290304, 'ft2 sqft'], ['ac', 4046.8564224, 'acre acres'],
  ],
  speed: [['m/s', 1, 'mps'], ['km/h', 1 / 3.6, 'kmh kph'], ['mph', 0.44704, 'mi/h'], ['kn', 0.514444444444, 'knoten knots kt']],
  time: [
    ['ms', 1e-3, 'millisekunde millisekunden milliseconds'], ['s', 1, 'sek sekunde sekunden sec second seconds'], ['min', 60, 'minute minuten minutes'],
    ['h', 3600, 'std stunde stunden hour hours'], ['d', 86_400, 'tag tage day days'], ['wk', 604_800, 'woche wochen week weeks'], ['yr', 31_556_952, 'jahr jahre year years'],
  ],
  data: [
    ['bit', 0.125, 'bits'], ['B', 1, 'byte bytes'], ['kB', 1e3, 'kb'], ['MB', 1e6, 'mb megabyte'], ['GB', 1e9, 'gb gigabyte'], ['TB', 1e12, 'tb terabyte'],
    ['KiB', 1024, 'kib'], ['MiB', 1024 ** 2, 'mib'], ['GiB', 1024 ** 3, 'gib'], ['TiB', 1024 ** 4, 'tib'], ['Mbit', 125_000, 'mbit megabit'], ['Gbit', 1.25e8, 'gbit gigabit'],
  ],
  rate: [
    ['kbit/s', 125, 'kbps'], ['Mbit/s', 125_000, 'mbps'], ['Gbit/s', 1.25e8, 'gbps'], ['kB/s', 1e3, 'kb/s'], ['MB/s', 1e6, 'mb/s'], ['GB/s', 1e9, 'gb/s'], ['MiB/s', 1024 ** 2, 'mib/s'],
  ],
  temperature: [['°C', 1, 'c celsius grad', 273.15], ['°F', 5 / 9, 'f fahrenheit', 459.67 * (5 / 9)], ['K', 1, 'k kelvin', 0]],
  energy: [['J', 1, 'j joule'], ['kJ', 1e3, 'kj kilojoule'], ['cal', 4.184, 'kalorie'], ['kcal', 4184, 'kilokalorie kilokalorien'], ['Wh', 3600, 'wh wattstunde wattstunden'], ['kWh', 3.6e6, 'kwh kilowattstunde kilowattstunden']],
  power: [['W', 1, 'w watt'], ['kW', 1e3, 'kw kilowatt'], ['PS', 735.49875, 'ps'], ['hp', 745.69987158227, 'horsepower']],
  pressure: [['Pa', 1, 'pa pascal'], ['hPa', 100, 'hpa mbar'], ['bar', 1e5, 'bar'], ['psi', 6894.757293168, 'psi'], ['atm', 101_325, 'atm']],
  angle: [['°', Math.PI / 180, 'deg'], ['rad', 1, 'radiant radian']],
};

export const units: Unit[] = (Object.keys(TABLE) as Dimension[]).flatMap((dimension) =>
  TABLE[dimension].map(([id, factor, names, offset = 0]) => ({ id, dimension, factor, offset, names: names.split(' ') })),
);

const lookup = new Map<string, Unit>();
for (const unit of units) for (const name of [unit.id, ...unit.names]) if (!lookup.has(name)) lookup.set(name, unit);
for (const unit of units) if (!lookup.has(unit.id.toLowerCase())) lookup.set(unit.id.toLowerCase(), unit);

export const findUnit = (name: string): Unit | undefined => lookup.get(name.trim()) ?? lookup.get(name.trim().toLowerCase());

/** What people usually want to know when they only type `5 mi`. */
const COUNTERPARTS: Record<string, string[]> = {
  km: ['mi'], mi: ['km'], m: ['ft'], ft: ['m'], cm: ['in'], in: ['cm'], yd: ['m'], mm: ['in'], nmi: ['km'],
  kg: ['lb'], lb: ['kg'], g: ['oz'], oz: ['g'], st: ['kg'], l: ['gal'], gal: ['l'], ml: ['fl oz'], 'fl oz': ['ml'], cup: ['ml'], pt: ['ml'], tbsp: ['ml'], tsp: ['ml'],
  'm²': ['ft²'], 'ft²': ['m²'], ha: ['m²', 'ac'], ac: ['ha'], 'km²': ['ha'], 'km/h': ['mph', 'm/s'], mph: ['km/h'], 'm/s': ['km/h'], kn: ['km/h'],
  '°C': ['°F'], '°F': ['°C'], K: ['°C'], kcal: ['kJ'], kJ: ['kcal'], kWh: ['kJ'], PS: ['kW'], hp: ['kW'], kW: ['PS'], bar: ['psi'], psi: ['bar'], atm: ['bar'],
  GB: ['GiB'], GiB: ['GB'], TB: ['TiB'], TiB: ['TB'], MB: ['MiB'], MiB: ['MB'], 'Mbit/s': ['MB/s'], 'Gbit/s': ['MB/s'], 'MB/s': ['Mbit/s'], d: ['h'], wk: ['d'], h: ['min'],
};

export const convert = (value: number, from: Unit, to: Unit): number =>
  Number(((value * from.factor + from.offset - to.offset) / to.factor).toPrecision(12));

export interface Conversion {
  /** The amount as typed, for example `3,5` or `2*4`. */
  amount: string;
  from: Unit;
  to: Unit[];
}

/** Reads `5 km in mi`, `72°F`, `3 GB to MiB`. Without a target the usual counterparts are used. */
export function parseConversion(input: string): Conversion | null {
  const text = input.trim();
  if (text.length > 80) return null;
  const parts = /^(.*?\S)\s*(?:->|→|=|\s(?:in|to|nach|zu|as|als)\s)\s*(\S.*)$/i.exec(text);
  const target = parts ? findUnit(parts[2]!) : undefined;
  if (parts && !target) return null;
  const source = splitAmount(parts ? parts[1]! : text);
  if (!source) return null;
  if (target) return source.unit.dimension === target.dimension ? { amount: source.amount, from: source.unit, to: [target] } : null;
  const to = (COUNTERPARTS[source.unit.id] ?? []).map((id) => findUnit(id)!);
  return to.length ? { amount: source.amount, from: source.unit, to } : null;
}

function splitAmount(text: string): { amount: string; unit: Unit } | null {
  // The longest unit name at the end wins, so `5 fl oz` is not read as ounces.
  for (let i = 1; i < text.length; i++) {
    const before = text[i - 1]!;
    if (!/[\d)\s]/.test(before)) continue;
    const unit = findUnit(text.slice(i));
    const amount = text.slice(0, i).trim();
    if (unit && /^[-+(.,\d]/.test(amount) && /[\d)]$/.test(amount)) return { amount, unit };
  }
  return null;
}
