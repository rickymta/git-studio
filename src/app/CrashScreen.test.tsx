// @vitest-environment jsdom
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

import { api } from '@/lib/ipc';
import { useLangStore } from '@/lib/i18n';
import { button, cleanup, render, text } from '@/test/dom';
import { CrashBoundary } from './CrashScreen';

function Broken(): never {
  throw new TypeError('branch is undefined');
}

let logged: { source: string; detail: string }[];

beforeEach(() => {
  logged = [];
  vi.spyOn(api, 'logCrash').mockImplementation(async (source, detail) => {
    logged.push({ source, detail });
    return null;
  });
  // React reports the caught error on the console as well.
  vi.spyOn(console, 'error').mockImplementation(() => {});
});

afterEach(async () => {
  await cleanup();
  vi.restoreAllMocks();
  useLangStore.setState({ lang: 'en' });
});

describe('an error while drawing the interface', () => {
  it('shows what happened and a way back instead of a blank window', async () => {
    await render(
      <CrashBoundary>
        <Broken />
      </CrashBoundary>,
    );
    expect(text()).toContain('GitStudio could not show this screen');
    expect(text()).toContain('branch is undefined');
    expect(button('Reload GitStudio')).toBeTruthy();
  });

  it('writes the error and where it came from to the crash log', async () => {
    await render(
      <CrashBoundary>
        <Broken />
      </CrashBoundary>,
    );
    expect(logged).toHaveLength(1);
    expect(logged[0]!.source).toBe('interface');
    expect(logged[0]!.detail).toContain('TypeError: branch is undefined');
    expect(logged[0]!.detail).toContain('Broken');
  });

  it('speaks the chosen language', async () => {
    useLangStore.setState({ lang: 'vi' });
    await render(
      <CrashBoundary>
        <Broken />
      </CrashBoundary>,
    );
    expect(button('Tải lại GitStudio')).toBeTruthy();
  });

  it('stays out of the way when nothing fails', async () => {
    await render(<CrashBoundary>all good</CrashBoundary>);
    expect(text()).toBe('all good');
    expect(logged).toHaveLength(0);
  });
});
