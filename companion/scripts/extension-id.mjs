#!/usr/bin/env node
// Deterministic Chromium extension ID for the pinned manifest public key.
//
// Chromium derives an extension ID from the manifest `key`: first 16 bytes of
// SHA-256 over the SubjectPublicKeyInfo DER, each nibble mapped to a letter
// a-p. The same key yields the same ID in Chrome, Edge and Brave.
//
// Usage:
//   node scripts/extension-id.mjs                 print and validate the pinned ID
//   node scripts/extension-id.mjs <base64-key>    derive the ID for another key
//   node scripts/extension-id.mjs --check <id>    exit 1 unless <id> is the pinned ID
import { createHash } from 'node:crypto';
import { pathToFileURL } from 'node:url';
import { EXTENSION_PUBLIC_KEY } from './extension-key.mjs';

/** Pinned ID; must match the `allowed_origins` entry in crates/stillontask-nm/src/auth.rs. */
export const PINNED_EXTENSION_ID = 'gmhmgdaeinjaaajfejdjidgeclaemmjb';

/** Derives the Chromium extension ID from a base64 SubjectPublicKeyInfo DER key. */
export function extensionIdFromPublicKey(base64Key) {
  if (typeof base64Key !== 'string') throw new TypeError('public key must be a base64 string');
  const compact = base64Key.replace(/\s+/g, '');
  if (compact.length === 0 || compact.length % 4 !== 0 || !/^[A-Za-z0-9+/]+={0,2}$/.test(compact)) {
    throw new Error('public key is not valid base64');
  }
  const der = Buffer.from(compact, 'base64');
  const digest = createHash('sha256').update(der).digest();
  let id = '';
  for (let i = 0; i < 16; i += 1) {
    id += String.fromCharCode(97 + (digest[i] >> 4));
    id += String.fromCharCode(97 + (digest[i] & 0x0f));
  }
  return id;
}

/** ID derived from the pinned key in `scripts/extension-key.mjs`. */
export const EXTENSION_ID = extensionIdFromPublicKey(EXTENSION_PUBLIC_KEY);

function main(args) {
  if (args[0] === '--check') {
    const expected = (args[1] ?? PINNED_EXTENSION_ID).trim().toLowerCase();
    if (expected !== EXTENSION_ID) {
      console.error(`extension ID mismatch: pinned key derives ${EXTENSION_ID}, expected ${expected}`);
      process.exit(1);
    }
    console.log(`extension ID OK: ${EXTENSION_ID}`);
    return;
  }
  if (args.length > 0) {
    try {
      console.log(extensionIdFromPublicKey(args[0]));
    } catch (error) {
      console.error(error instanceof Error ? error.message : String(error));
      process.exit(1);
    }
    return;
  }
  if (EXTENSION_ID !== PINNED_EXTENSION_ID) {
    console.error(`pinned key derives ${EXTENSION_ID}, but PINNED_EXTENSION_ID is ${PINNED_EXTENSION_ID}`);
    process.exit(1);
  }
  console.log(EXTENSION_ID);
}

const invokedPath = process.argv[1];
if (invokedPath !== undefined && pathToFileURL(invokedPath).href === import.meta.url) {
  main(process.argv.slice(2));
}
