import { create } from 'zustand';

/**
 * Scale of the interface at 100%: what used to be shown at 90%. Zoom levels are relative to it,
 * so 100% stays the default and Ctrl+0 goes back to it.
 */
export const BASE_SCALE = 0.9;

const ZOOM_KEY = 'gitstudio.zoomLevel';
/** Before BASE_SCALE: the absolute scale (1 = what is now 110%). */
const OLD_ZOOM_KEY = 'gitstudio.zoom';

const MIN = 0.6;
const MAX = 2;

const round = (z: number) => Math.round(Math.min(MAX, Math.max(MIN, z)) * 10) / 10;

/**
 * Zoom level from what was saved: the level itself, else the size picked before BASE_SCALE kept
 * as it looked (90% then is 100% now), else 100%.
 */
export function savedZoom(level: string | null, old: string | null): number {
  const v = Number(level);
  if (level !== null && v >= MIN && v <= MAX) return v;
  const o = Number(old);
  if (old !== null && o > 0) return round(o / BASE_SCALE);
  return 1;
}

function initialZoom() {
  try {
    const z = savedZoom(localStorage.getItem(ZOOM_KEY), localStorage.getItem(OLD_ZOOM_KEY));
    if (localStorage.getItem(OLD_ZOOM_KEY) !== null) {
      localStorage.setItem(ZOOM_KEY, String(z));
      localStorage.removeItem(OLD_ZOOM_KEY);
    }
    return z;
  } catch {
    return 1;
  }
}

/** Zoom shared by the status bar, keyboard shortcuts and Preferences. */
const useZoomStore = create<{ zoom: number; set: (z: number) => void }>((set) => ({
  zoom: initialZoom(),
  set: (z) => {
    const v = round(z);
    set({ zoom: v });
    try {
      localStorage.setItem(ZOOM_KEY, String(v));
    } catch {
      /* ignore */
    }
  },
}));

export function useZoom(): [number, (z: number) => void] {
  const zoom = useZoomStore((s) => s.zoom);
  const set = useZoomStore((s) => s.set);
  return [zoom, set];
}

export function applyZoom(z: number) {
  (document.documentElement.style as CSSStyleDeclaration & { zoom: string }).zoom = String(
    Math.round(z * BASE_SCALE * 1000) / 1000,
  );
}
