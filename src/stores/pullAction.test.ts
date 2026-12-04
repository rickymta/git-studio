// @vitest-environment jsdom
import { afterEach, describe, expect, it, vi } from 'vitest';

const KEY = 'gitstudio.pullAction';

async function loaded(saved: string | null) {
  if (saved === null) localStorage.removeItem(KEY);
  else localStorage.setItem(KEY, saved);
  vi.resetModules();
  return (await import('./pullAction')).usePullAction.getState().action;
}

afterEach(() => localStorage.clear());

describe('what clicking Pull does', () => {
  it('keeps a saved pull strategy', async () => {
    expect(await loaded('rebase')).toBe('rebase');
    expect(await loaded('ff-only')).toBe('ff-only');
  });

  it('never only fetches: a saved "fetch" falls back to the Pull Strategy setting', async () => {
    expect(await loaded('fetch')).toBeNull();
    expect(await loaded(null)).toBeNull();
  });
});
