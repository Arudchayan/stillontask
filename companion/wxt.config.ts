import { defineConfig } from 'wxt';
import { EXTENSION_PUBLIC_KEY } from './scripts/extension-key.mjs';

// Monitoring-only companion (spike S1).
//
// The manifest is deliberately minimal: ONLY storage, tabs and nativeMessaging.
// There are no host permissions, no content scripts and no idle / alarms /
// notifications / declarativeNetRequest / history permissions. Keep it that
// way; `tests`-independent checks in the README describe how to verify the
// built manifest.
export default defineConfig({
  srcDir: 'src',
  imports: false,
  vite: () => ({
    // Chrome 105+ supports modulepreload natively; dropping Vite's polyfill
    // keeps `fetch` (even for local chunk preloading) out of the shipped code.
    build: { modulePreload: { polyfill: false } },
  }),
  manifest: {
    name: 'StillOnTask Companion',
    short_name: 'StillOnTask',
    description: "Shares the active tab's base domain with the StillOnTask desktop app. Monitoring only.",
    permissions: ['storage', 'tabs', 'nativeMessaging'],
    icons: {
      16: 'icon/16.png',
      32: 'icon/32.png',
      48: 'icon/48.png',
      128: 'icon/128.png',
    },
    // Pins the extension ID across Chrome, Edge and Brave for unpacked builds:
    // ID = first 16 bytes of SHA-256(SubjectPublicKeyInfo DER), nibbles -> a-p.
    // Public key only (scripts/extension-key.mjs); see scripts/extension-id.mjs.
    key: EXTENSION_PUBLIC_KEY,
    action: {
      default_title: 'StillOnTask Companion',
      default_icon: {
        16: 'icon/16.png',
        32: 'icon/32.png',
        48: 'icon/48.png',
      },
    },
    // connectNative keeps the MV3 service worker alive; available since Chrome 105.
    minimum_chrome_version: '105',
  },
});
