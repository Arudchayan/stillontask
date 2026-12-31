/**
 * Browser glue: the only companion module that touches WebExtension APIs.
 * Kept deliberately small; all decision logic lives in the pure modules.
 */
import { browser } from 'wxt/browser';
import { buildObservation, type ObserverSnapshot, type TabSnapshot, type WindowKind } from './observer';
import type { ObservationContent } from './protocol';
import type { CompanionStatus, ConnectionState } from './status';

/** `storage.local` keys owned by the companion. */
export const STORAGE_KEYS = {
  status: 'companionStatus',
  ignoredDomains: 'ignoredDomains',
} as const;

function toWindowKind(type: string | undefined): WindowKind {
  switch (type) {
    case 'normal':
    case 'popup':
    case 'panel':
    case 'app':
    case 'devtools':
      return type;
    default:
      return 'other';
  }
}

async function getLastFocusedWindow() {
  try {
    return await browser.windows.getLastFocused();
  } catch {
    // No browser window is open.
    return null;
  }
}

/** Reads the last focused browser window and its active tab (no URLs are stored). */
export async function captureSnapshot(): Promise<ObserverSnapshot> {
  const win = await getLastFocusedWindow();
  if (!win) return { window: null, tab: null };

  const kind = toWindowKind(win.type);
  const snapshot: ObserverSnapshot = {
    window: { focused: win.focused === true, incognito: win.incognito === true, kind },
    tab: null,
  };

  // Skip incognito windows entirely: their tabs are never inspected.
  if (snapshot.window?.incognito || kind !== 'normal' || win.id === undefined) {
    return snapshot;
  }

  try {
    const tabs = await browser.tabs.query({ active: true, windowId: win.id });
    const tab = tabs[0];
    if (tab) {
      const tabSnapshot: TabSnapshot = {
        active: tab.active === true,
        incognito: tab.incognito === true,
        url: tab.url,
        audible: tab.audible === true,
        discarded: tab.discarded === true,
      };
      snapshot.tab = tabSnapshot;
    }
  } catch {
    snapshot.tab = null;
  }
  return snapshot;
}

/** Reads the user's ignored-domain list (array of strings; anything else is dropped). */
export async function readIgnoredDomains(): Promise<string[]> {
  try {
    const stored = await browser.storage.local.get(STORAGE_KEYS.ignoredDomains);
    const raw: unknown = stored[STORAGE_KEYS.ignoredDomains];
    if (!Array.isArray(raw)) return [];
    return raw.filter((entry): entry is string => typeof entry === 'string');
  } catch {
    return [];
  }
}

/** Full observation recompute: snapshot + ignored list -> reportable content. */
export async function observeNow(): Promise<ObservationContent> {
  const [snapshot, ignored] = await Promise.all([captureSnapshot(), readIgnoredDomains()]);
  return buildObservation(snapshot, ignored);
}

export async function writeStatus(status: CompanionStatus): Promise<void> {
  try {
    await browser.storage.local.set({ [STORAGE_KEYS.status]: status });
  } catch {
    // Storage failures are non-fatal.
  }
}

/** Small toolbar badge: `!` only while the app is not running. */
export async function updateBadge(connection: ConnectionState): Promise<void> {
  try {
    await browser.action.setBadgeText({ text: connection === 'app_not_running' ? '!' : '' });
    if (connection === 'app_not_running') {
      await browser.action.setBadgeBackgroundColor({ color: '#b45309' });
    }
  } catch {
    // Badge is cosmetic.
  }
}
