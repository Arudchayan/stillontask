// Post-build guard: the companion is monitoring-only. Fails the build if the
// generated manifest gains permissions, host permissions or content scripts.
import { readFileSync, statSync } from 'node:fs';
import { join } from 'node:path';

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

if (problems.length > 0) {
  console.error('companion manifest check FAILED:');
  for (const problem of problems) console.error(`  - ${problem}`);
  process.exit(1);
}

const files = ['manifest.json', 'background.js', 'popup.html'];
const backgroundBytes = statSync(join(outDir, 'background.js')).size;
console.log(
  `manifest OK: v${manifest.version}, permissions=${actualPermissions.join(',')}, no host_permissions/content_scripts, background.js=${backgroundBytes} B`,
);
for (const file of files) {
  if (!statSync(join(outDir, file)).isFile()) throw new Error(`missing output file ${file}`);
}
