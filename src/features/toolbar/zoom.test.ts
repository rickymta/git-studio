// @vitest-environment jsdom
import { afterEach, describe, expect, it, vi } from 'vitest';

import { applyZoom, BASE_SCALE, savedZoom } from './zoom';

afterEach(() => localStorage.clear());

describe('interface size', () => {
  it('is 10% smaller at 100% than it used to be', () => {
    expect(BASE_SCALE).toBe(0.9);
    applyZoom(1);
    expect(document.documentElement.style.getPropertyValue('zoom')).toBe('0.9');
    applyZoom(1.2);
    expect(document.documentElement.style.getPropertyValue('zoom')).toBe('1.08');
  });

  it('starts at 100%', () => {
    expect(savedZoom(null, null)).toBe(1);
  });

  it('keeps a level saved by this version', () => {
    expect(savedZoom('1.3', '0.7')).toBe(1.3);
  });

  it('keeps the size picked before, as it looked', () => {
    // 90% then is the new 100%.
    expect(savedZoom(null, '0.9')).toBe(1);
    expect(savedZoom(null, '1')).toBe(1.1);
    expect(savedZoom(null, '0.6')).toBe(0.7);
  });

  it('moves the old setting to the new key once', async () => {
    localStorage.setItem('gitstudio.zoom', '0.9');
    vi.resetModules();
    const { useZoom } = await import('./zoom');
    expect(useZoom).toBeTypeOf('function');
    expect(localStorage.getItem('gitstudio.zoomLevel')).toBe('1');
    expect(localStorage.getItem('gitstudio.zoom')).toBeNull();
  });
});
