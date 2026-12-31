// Post-build guard: the companion is monitoring-only and its extension ID is
// pinned by the manifest `key`. Fails the build if the generated manifest gains
// permissions, host permissions or content scripts, or loses/drifts from the
// pinned public key.
import { existsSync, readFileSync, statSync } from 'node:fs';
import { join } from 'node:path';
import { EXTENSION_PUBLIC_KEY } from './extension-key.mjs';
import { PINNED_EXTENSION_ID, extensionIdFromPublicKey } from './extension-id.mjs';

const outDir = join(process.cwd(), '.output', 'chrome-mv3');
const manifestPath = join(outDir, 'manifest.json');
const manifest = JSON.parse(readFileSync(manifestPath, 'utf8'));
const pkg = JSON.parse(readFileSync(join(process.cwd(), 'package.json'), 'utf8'));

const problems = [];
const expectedPermissions = ['nativeMessaging', 'storage', 'tabs'];
const actualPermissions = [...(manifest.permissions ?? [])].sort();

if (manifest.manifest_version !== 3) problems.push(`manifest_version is ${manifest.manifest_version}, expected 3`);
if (manifest.name !== 'StillOnTask Companion') problems.push(`unexpected name ${JSON.stringify(manifest.name)}`);
if (manifest.version !== pkg.version) problems.push(`manifest version ${manifest.version} does not match package.json ${pkg.version}`);
if (JSON.stringify(actualPermissions) !== JSON.stringify(expectedPermissions)) {
  problems.push(`permissions are ${JSON.stringify(actualPermissions)}, expected exactly ${JSON.stringify(expectedPermissions)}`);
}
for (const key of [
  'host_permissions',
  'optional_permissions',
  'optional_host_permissions',
  'content_scripts',
  'web_accessible_resources',
  'declarative_net_request',
  'chrome_url_overrides',
  'externally_connectable',
  'commands',
  'omnibox',
]) {
  if (key in manifest) problems.push(`forbidden manifest key present: ${key}`);
}
const background = manifest.background;
if (background?.service_worker !== 'background.js' || background?.type !== 'module') {
  problems.push(`background must be a module service worker (background.js), got ${JSON.stringify(background)}`);
}
if (manifest.action?.default_popup !== 'popup.html') problems.push('action.default_popup must be popup.html');

// Brand icons: the Blood-rendered StillOnTask mark at 16/32/48/128 px.
const iconSizes = ['16', '32', '48', '128'];
for (const size of iconSizes) {
  const rel = `icon/${size}.png`;
  if (manifest.icons?.[size] !== rel) problems.push(`manifest.icons[${size}] must be ${rel}`);
  if (manifest.action?.default_icon?.[size] !== rel && !(size === '128' && manifest.action?.default_icon === undefined)) {
    if (size !== '128') problems.push(`action.default_icon[${size}] must be ${rel}`);
  }
  if (!existsSync(join(outDir, 'icon', `${size}.png`))) problems.push(`missing built icon icon/${size}.png`);
}

// Pinned extension ID: manifest.key must be the pinned public key and derive
// the pinned Chromium ID (the same ID Chrome, Edge and Brave compute).
const pinnedOrigin = `chrome-extension://${PINNED_EXTENSION_ID}/`;
if (extensionIdFromPublicKey(EXTENSION_PUBLIC_KEY) !== PINNED_EXTENSION_ID) {
  problems.push('scripts/extension-key.mjs does not derive PINNED_EXTENSION_ID');
}
if (manifest.key !== EXTENSION_PUBLIC_KEY) {
  problems.push('manifest.key is missing or does not match scripts/extension-key.mjs');
} else {
  let derived = '';
  try {
    derived = extensionIdFromPublicKey(manifest.key);
  } catch (error) {
    problems.push(`manifest.key is invalid: ${error instanceof Error ? error.message : String(error)}`);
  }
  if (derived !== '' && derived !== PINNED_EXTENSION_ID) {
    problems.push(`manifest.key derives extension ID ${derived}, expected ${PINNED_EXTENSION_ID}`);
  }
}
// Drift guard: when the Rust host crate is in the same checkout, its compiled
// origin allowlist must contain the pinned origin.
const authRs = join(process.cwd(), '..', 'crates', 'stillontask-nm', 'src', 'auth.rs');
if (existsSync(authRs) && !readFileSync(authRs, 'utf8').includes(`"${pinnedOrigin}"`)) {
  problems.push(`crates/stillontask-nm/src/auth.rs does not allowlist ${pinnedOrigin}`);
}
const installScript = join(process.cwd(), 'scripts', 'install-host.ps1');
if (existsSync(installScript) && !readFileSync(installScript, 'utf8').includes(pinnedOrigin)) {
  problems.push(`scripts/install-host.ps1 does not contain the pinned origin ${pinnedOrigin}`);
}

if (problems.length > 0) {
  console.error('companion manifest check FAILED:');
  for (const problem of problems) console.error(`  - ${problem}`);
  process.exit(1);
}

const files = ['manifest.json', 'background.js', 'popup.html'];
const backgroundBytes = statSync(join(outDir, 'background.js')).size;
console.log(
  `manifest OK: v${manifest.version}, id=${PINNED_EXTENSION_ID}, permissions=${actualPermissions.join(',')}, no host_permissions/content_scripts, background.js=${backgroundBytes} B`,
);
for (const file of files) {
  if (!statSync(join(outDir, file)).isFile()) throw new Error(`missing output file ${file}`);
}
