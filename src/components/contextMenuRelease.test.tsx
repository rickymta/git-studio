// @vitest-environment jsdom
import { act } from 'react';
import { afterEach, describe, expect, it, vi } from 'vitest';

import { cleanup, render, settle } from '@/test/dom';
import { ContextMenuWrap } from './ui';

const p = Element.prototype as unknown as Record<string, unknown>;
p.scrollIntoView ??= () => {};
p.hasPointerCapture ??= () => false;
p.releasePointerCapture ??= () => {};

afterEach(cleanup);

function mouse(el: Element, type: string, button: number, x: number, y: number) {
  el.dispatchEvent(
    new MouseEvent(type, { bubbles: true, cancelable: true, button, clientX: x, clientY: y }),
  );
}

async function openAt(x: number, y: number) {
  const row = document.querySelector('[data-row]')!;
  await act(async () => mouse(row, 'contextmenu', 2, x, y));
  await settle();
  return [...document.querySelectorAll('[role="menuitem"]')].find((n) => n.textContent === 'Pull')!;
}

async function release(el: Element, button: number, x: number, y: number) {
  await act(async () => mouse(el, 'pointerup', button, x, y));
  await settle();
}

describe('right-clicking a row (the menu opens as the button goes down on macOS)', () => {
  it('does not run the item under the pointer when the button comes back up', async () => {
    const pull = vi.fn();
    await render(
      <ContextMenuWrap items={() => [{ label: 'Pull', onSelect: pull }]}>
        <div data-row>main</div>
      </ContextMenuWrap>,
    );
    const item = await openAt(100, 50);
    expect(item).toBeTruthy();
    await release(item, 2, 103, 52);
    expect(pull).not.toHaveBeenCalled();
    // The menu stays open to pick from.
    expect(document.querySelector('[role="menuitem"]')).toBeTruthy();
  });

  it('still picks an item reached with the button held down, as native menus do', async () => {
    const pull = vi.fn();
    await render(
      <ContextMenuWrap items={() => [{ label: 'Pull', onSelect: pull }]}>
        <div data-row>main</div>
      </ContextMenuWrap>,
    );
    const item = await openAt(100, 50);
    await release(item, 2, 140, 90);
    expect(pull).toHaveBeenCalledOnce();
  });
});
