import { browser } from 'wxt/browser';
import { defineBackground } from 'wxt/utils/define-background';
import { HOST_NAME } from '../companion/protocol';
import {
  STORAGE_KEYS,
  observeNow,
  updateBadge,
  writeStatus,
} from '../companion/browser';
import { CompanionConnection, type NativePortLike } from '../companion/connection';

/**
 * Monitoring-only companion service worker (MV3, module type).
 *
 * All browser events only signal "recompute the snapshot"; the connection
 * manager coalesces them (75 ms), dedupes and rate-limits frames. Nothing is
 * persisted except the connection status and the user's ignored-domain list.
 */
export default defineBackground({
  type: 'module',
  main() {
    // Listeners are registered synchronously so events wake the worker.
    const connection = new CompanionConnection({
      connectNative: connectNativePort,
      getObservation: observeNow,
      onStatus: async (status) => {
        await Promise.all([writeStatus(status), updateBadge(status.connection)]);
      },
      version: browser.runtime.getManifest().version,
      hostName: HOST_NAME,
    });

    const recompute = () => connection.notifyChange();

    browser.tabs.onActivated.addListener(recompute);
    browser.tabs.onUpdated.addListener((_tabId, changeInfo) => {
      // Title/favicon-only updates never change an observation.
      if (changeInfo.url !== undefined || changeInfo.status === 'complete' || changeInfo.audible !== undefined) {
        recompute();
      }
    });
    browser.windows.onFocusChanged.addListener(recompute);
    browser.tabs.onRemoved.addListener(recompute);
    browser.windows.onRemoved.addListener(recompute);
    browser.runtime.onStartup.addListener(recompute);
    browser.runtime.onInstalled.addListener(recompute);
    browser.storage.onChanged.addListener((changes, areaName) => {
      if (areaName === 'local' && STORAGE_KEYS.ignoredDomains in changes) recompute();
    });

    // Worker start / wake: connect, send hello, take a fresh snapshot, send it.
    connection.start();
  },
});

/**
 * Adapts Chrome/Firefox's `runtime.Port` to `NativePortLike`.
 * Reading `runtime.lastError` in `onDisconnect` prevents Chrome's unchecked
 * error noise; the error text itself is ignored (no logging).
 */
function connectNativePort(hostName: string): NativePortLike {
  const port = browser.runtime.connectNative(hostName);
  return {
    postMessage: (message) => port.postMessage(message),
    disconnect: () => {
      try {
        port.disconnect();
      } catch {
        // Already disconnected.
      }
    },
    onMessage: {
      addListener: (listener) =>
        port.onMessage.addListener((message: unknown) => {
          listener(message);
        }),
    },
    onDisconnect: {
      addListener: (listener) =>
        port.onDisconnect.addListener(() => {
          // Reading lastError here prevents Chrome's "Unchecked runtime.lastError" noise.
          void browser.runtime.lastError;
          listener();
        }),
    },
  };
}
