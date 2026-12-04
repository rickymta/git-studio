// What the toolbar's Pull button does when clicked (picked in its menu, like GitKraken).
// Stored in browser storage under `gitstudio.*`, which persist.ts keeps in ui-state.json.

import { create } from 'zustand';

/**
 * How clicking Pull pulls; `null`: follow the Pull Strategy setting (Preferences → General).
 * Always a pull: Fetch all is in the menu but runs once, so the button never only fetches while
 * it says Pull. A `fetch` saved by older versions is ignored.
 */
export type PullAction = 'merge' | 'ff-only' | 'rebase';

const KEY = 'gitstudio.pullAction';
const ACTIONS: PullAction[] = ['merge', 'ff-only', 'rebase'];

function load(): PullAction | null {
  try {
    const v = localStorage.getItem(KEY);
    return ACTIONS.includes(v as PullAction) ? (v as PullAction) : null;
  } catch {
    return null;
  }
}

interface PullActionStore {
  action: PullAction | null;
  set: (a: PullAction) => void;
}

export const usePullAction = create<PullActionStore>((set) => ({
  action: load(),
  set: (action) => {
    set({ action });
    try {
      localStorage.setItem(KEY, action);
    } catch {
      /* ignore */
    }
  },
}));
