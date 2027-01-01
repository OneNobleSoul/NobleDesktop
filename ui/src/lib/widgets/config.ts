// Typed reading of widget options. Values come from look files, so every one is checked.
import type { WidgetInstance } from '../types';
import { widgetDef, type ConfigField } from './registry';

export function readField(field: ConfigField, config: Record<string, unknown>): string | number | boolean {
  const value = config[field.key];
  switch (field.type) {
    case 'toggle':
      return typeof value === 'boolean' ? value : field.default;
    case 'number':
      return typeof value === 'number' && Number.isFinite(value) ? Math.min(field.max, Math.max(field.min, value)) : field.default;
    case 'choice':
      return field.options.some((o) => o.value === value) ? (value as string) : field.default;
    default:
      return typeof value === 'string' ? value : field.default;
  }
}

/** The options that make sense together with the chosen ones. */
export const shownFields = (fields: ConfigField[], config: Record<string, unknown>): ConfigField[] =>
  fields.filter(({ when }) => {
    const other = when && fields.find((f) => f.key === when.key);
    return !other || readField(other, config) === when.value;
  });

const read = (widget: WidgetInstance, key: string) => {
  const field = widgetDef(widget.kind)?.config.find((f) => f.key === key);
  return field && readField(field, widget.config);
};

export const flag = (widget: WidgetInstance, key: string): boolean => read(widget, key) === true;
export const text = (widget: WidgetInstance, key: string): string => {
  const value = read(widget, key);
  return typeof value === 'string' ? value : '';
};
