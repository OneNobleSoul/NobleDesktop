// Where an element of this window lies on its monitor, in CSS pixels.

export interface Area { x: number; y: number; w: number; h: number }

type FullScreen = Screen & { availLeft?: number; availTop?: number };

/**
 * Position of the page on the monitor and the size of the monitor. Chromium gives both in the same
 * coordinates, also with different scale factors, so no backend call is needed.
 * `demo` is the browser preview, where the page plays the whole monitor.
 */
export function monitorView(demo: boolean, taskbar: { x: number; y: number }): Area {
  if (demo) return { x: 0, y: 0, w: window.innerWidth, h: window.innerHeight };
  const s = window.screen as FullScreen;
  return {
    x: window.screenX - (s.availLeft ?? 0) + taskbar.x,
    y: window.screenY - (s.availTop ?? 0) + taskbar.y,
    w: s.width,
    h: s.height,
  };
}

/** The part of the picture behind an element. Parts outside of the monitor show its edge. */
export function sourceArea(element: Area, view: Area, picture: { width: number; height: number }): Area {
  const sx = picture.width / view.w;
  const sy = picture.height / view.h;
  const w = Math.min(picture.width, Math.max(1, element.w * sx));
  const h = Math.min(picture.height, Math.max(1, element.h * sy));
  return {
    x: Math.min(picture.width - w, Math.max(0, (element.x + view.x) * sx)),
    y: Math.min(picture.height - h, Math.max(0, (element.y + view.y) * sy)),
    w,
    h,
  };
}
