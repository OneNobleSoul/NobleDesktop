import type { BackupPart, CursorShape, DockEdge, FontFamily, LocalText, Material } from '$lib/types';

// Words for choices that appear on more than one page.

export const materialNames: Record<Material, LocalText> = {
  clearGlass: { de: 'Klarglas', en: 'Clear glass' }, frostedGlass: { de: 'Milchglas', en: 'Frosted glass' }, smokedGlass: { de: 'Rauchglas', en: 'Smoked glass' },
  tintedGlass: { de: 'Getöntes Glas', en: 'Tinted glass' }, liquidGlass: { de: 'Flüssiges Glas', en: 'Liquid glass' }, prismGlass: { de: 'Prismenglas', en: 'Prism glass' },
  paper: { de: 'Papier', en: 'Paper' }, brushedMetal: { de: 'Gebürstetes Metall', en: 'Brushed metal' }, chrome: { de: 'Chrom', en: 'Chrome' },
  gold: 'Gold', carbon: 'Carbon', flat: { de: 'Schlicht', en: 'Plain' },
};

export const fontNames: Record<FontFamily, LocalText> = {
  sans: { de: 'Klar', en: 'Clean' }, rounded: { de: 'Rund', en: 'Rounded' }, serif: { de: 'Serifen', en: 'Serif' }, mono: { de: 'Feste Breite', en: 'Monospace' }, pixel: 'Pixel',
};

export const cursorNames: Record<CursorShape, LocalText> = {
  system: 'Windows', arrow: { de: 'Pfeil', en: 'Arrow' }, heart: { de: 'Herz', en: 'Heart' }, star: { de: 'Stern', en: 'Star' }, paw: { de: 'Pfote', en: 'Paw' },
  dot: { de: 'Punkt', en: 'Dot' }, crosshair: { de: 'Fadenkreuz', en: 'Crosshair' }, pixel: 'Pixel', blade: { de: 'Klinge', en: 'Blade' },
};

export const edgeNames: Record<DockEdge, LocalText> = {
  bottom: { de: 'Unten', en: 'Bottom' }, left: { de: 'Links', en: 'Left' }, right: { de: 'Rechts', en: 'Right' }, top: { de: 'Oben', en: 'Top' },
};

export const backupPartNames: Record<BackupPart, LocalText> = {
  settings: { de: 'Einstellungen und aktuelles Aussehen', en: 'Settings and current appearance' }, looks: { de: 'Eigene Looks', en: 'Own looks' }, notes: { de: 'Notizen', en: 'Notes' },
  lists: { de: 'Aufgaben, Gewohnheiten, Erinnerungen, Leseliste', en: 'Tasks, habits, reminders, reading list' }, snippets: { de: 'Textbausteine', en: 'Text snippets' }, boards: { de: 'Pinnwände mit Bildern', en: 'Boards with pictures' },
  media: { de: 'Eigene Hintergründe und Fotos', en: 'Own wallpapers and photos' }, widgets: { de: 'Eigene Widgets', en: 'Custom widgets' }, workspaces: { de: 'Arbeitsbereiche', en: 'Workspaces' },
};

export const hideIconsName: LocalText = { de: 'Desktop-Symbole ausblenden', en: 'Hide desktop icons' };
/** Without the dock there is no button, but the search has the same panel. */
export const hideIconsHint = (dock: boolean): LocalText =>
  dock
    ? { de: 'Die Dateien bleiben, wo sie sind. Du öffnest sie über „Desktop“ im Dock.', en: 'The files stay where they are. You open them with “Desktop” in the dock.' }
    : { de: 'Die Dateien bleiben, wo sie sind. Du öffnest sie in der Suche über „Desktop öffnen“.', en: 'The files stay where they are. You open them in the search with “Open desktop”.' };
