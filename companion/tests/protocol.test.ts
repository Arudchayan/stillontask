import { describe, expect, it } from 'vitest';
import {
  DEBOUNCE_MS,
  EXTENSION_ID,
  HEARTBEAT_MS,
  HOST_NAME,
  MAX_FRAMES_PER_SECOND,
  MAX_FRAME_BYTES,
  PROTOCOL_VERSION,
  RECONNECT_BACKOFF_MS,
  canonicalContent,
  frameByteLength,
  isValidObservationContent,
  makeHello,
  makeObservation,
  parseHostReply,
  type ObservationContent,
} from '../src/companion/protocol';

const domainContent: ObservationContent = { domain: 'example.com', reason: null, audible: true, focused: true };

describe('constants', () => {
  it('matches the host/protocol contract', () => {
    expect(HOST_NAME).toBe('com.stillontask.host');
    expect(PROTOCOL_VERSION).toBe(1);
    expect(EXTENSION_ID).toBe('companion');
    expect(MAX_FRAME_BYTES).toBe(16 * 1024);
    expect(HEARTBEAT_MS).toBe(15_000);
    expect(DEBOUNCE_MS).toBe(75);
    expect(MAX_FRAMES_PER_SECOND).toBe(10);
    expect(RECONNECT_BACKOFF_MS).toEqual([1_000, 2_000, 5_000, 15_000]);
  });
});

describe('outgoing messages', () => {
  it('builds the hello frame with exactly the Rust-side fields', () => {
    const hello = makeHello('0.1.0');
    expect(hello).toEqual({ v: 1, kind: 'hello', extension: 'companion', version: '0.1.0', protocol: 1 });
    expect(Object.keys(hello)).toEqual(['v', 'kind', 'extension', 'version', 'protocol']);
  });

  it('builds observation frames with only protocol fields', () => {
    const obs = makeObservation(domainContent, 7, 1_800_000_000_000);
    expect(obs).toEqual({
      v: 1,
      kind: 'observation',
      seq: 7,
      ts_ms: 1_800_000_000_000,
      domain: 'example.com',
      reason: null,
      audible: true,
      focused: true,
    });
    expect(Object.keys(obs)).toEqual(['v', 'kind', 'seq', 'ts_ms', 'domain', 'reason', 'audible', 'focused']);
    expect(frameByteLength(obs)).toBeLessThan(MAX_FRAME_BYTES);
  });

  it('canonical content is key-order independent and excludes seq/ts_ms', () => {
    const a: ObservationContent = { domain: 'example.com', reason: null, audible: true, focused: true };
    const b: ObservationContent = { focused: true, audible: true, reason: null, domain: 'example.com' };
    expect(canonicalContent(a)).toBe(canonicalContent(b));
    expect(canonicalContent(a)).toBe('{"domain":"example.com","reason":null,"audible":true,"focused":true}');
    expect(canonicalContent({ ...a, audible: false })).not.toBe(canonicalContent(a));
    expect(canonicalContent({ domain: null, reason: 'incognito', audible: false, focused: true })).toBe(
      '{"domain":null,"reason":"incognito","audible":false,"focused":true}',
    );
  });
});

describe('parseHostReply', () => {
  it('accepts hello_ack and both status codes', () => {
    expect(parseHostReply({ v: 1, kind: 'hello_ack', protocol: 1, host_version: '0.0.1' })).toEqual({
      v: 1,
      kind: 'hello_ack',
      protocol: 1,
      host_version: '0.0.1',
    });
    expect(parseHostReply({ v: 1, kind: 'status', code: 'app_not_running' })).toEqual({
      v: 1,
      kind: 'status',
      code: 'app_not_running',
    });
    expect(parseHostReply({ v: 1, kind: 'status', code: 'host_error' })).toEqual({
      v: 1,
      kind: 'status',
      code: 'host_error',
    });
  });

  it('rejects unknown fields, wrong versions, bad codes and client messages', () => {
    const bad: unknown[] = [
      null,
      undefined,
      'status',
      42,
      [],
      {},
      { v: 2, kind: 'hello_ack', protocol: 1, host_version: '0.0.1' },
      { v: 1, kind: 'hello_ack', protocol: 2, host_version: '0.0.1' },
      { v: 1, kind: 'hello_ack', protocol: 1, host_version: '' },
      { v: 1, kind: 'hello_ack', protocol: 1, host_version: 'has space' },
      { v: 1, kind: 'hello_ack', protocol: 1, host_version: 'x'.repeat(65) },
      { v: 1, kind: 'hello_ack', protocol: 1, host_version: '0.0.1', extra: true },
      { v: 1, kind: 'status', code: 'app_busy' },
      { v: 1, kind: 'status', code: 'app_not_running', extra: 1 },
      { v: 1, kind: 'status' },
      { v: 1, kind: 'hello', extension: 'companion', version: '0.1.0', protocol: 1 },
      { v: 1, kind: 'observation', seq: 1, ts_ms: 0, domain: null, reason: 'incognito', audible: false, focused: true },
      { v: 2, kind: 'status', code: 'app_not_running' },
    ];
    for (const raw of bad) {
      expect(parseHostReply(raw), JSON.stringify(raw)).toBeNull();
    }
  });
});

describe('isValidObservationContent', () => {
  it('accepts every valid domain and reason shape', () => {
    expect(isValidObservationContent(domainContent)).toBe(true);
    expect(isValidObservationContent({ domain: 'bbc.co.uk', reason: null, audible: false, focused: true })).toBe(true);
    expect(isValidObservationContent({ domain: 'xn--bcher-kva.example', reason: null, audible: false, focused: true })).toBe(true);
    const focusedReasons = ['incognito', 'restricted', 'intranet', 'ignored', 'no_tab'] as const;
    for (const reason of focusedReasons) {
      expect(isValidObservationContent({ domain: null, reason, audible: false, focused: true }), reason).toBe(true);
    }
    expect(isValidObservationContent({ domain: null, reason: 'not_focused', audible: false, focused: false })).toBe(true);
  });

  it('rejects mismatched domain/reason pairs and focus/reason contradictions', () => {
    const invalid: ObservationContent[] = [
      { domain: 'example.com', reason: 'ignored', audible: false, focused: true },
      { domain: null, reason: null, audible: false, focused: true },
      // Unfocused browsers must report not_focused.
      { domain: 'example.com', reason: null, audible: false, focused: false },
      { domain: null, reason: 'incognito', audible: false, focused: false },
      { domain: null, reason: 'restricted', audible: false, focused: false },
      // not_focused is only valid when unfocused.
      { domain: null, reason: 'not_focused', audible: false, focused: true },
      // Unknown reason via cast.
      { domain: null, reason: 'idle' as never, audible: false, focused: true },
      // Bad types.
      { domain: 'example.com', reason: null, audible: 'yes' as never, focused: true },
      { domain: 'example.com', reason: null, audible: false, focused: 1 as never },
    ];
    for (const content of invalid) {
      expect(isValidObservationContent(content), JSON.stringify(content)).toBe(false);
    }
  });

  it('rejects domains the Rust bridge would reject (URLs, uppercase, IPs, localhost, bad labels)', () => {
    for (const domain of [
      '',
      'https://example.com',
      'example.com/path',
      'example.com?q=1',
      'exa mple.com',
      'EXAMPLE.com',
      'localhost',
      'intranet',
      '192.168.1.1',
      '::1',
      'printer.local',
      'example..com',
      '-example.com',
      'example-.com',
      'a.b',
      'example.c',
      'a'.repeat(64) + '.com',
      'a'.repeat(63) + '.' + 'b'.repeat(63) + '.' + 'c'.repeat(63) + '.' + 'd'.repeat(60) + '.co', // > 253
    ]) {
      expect(isValidObservationContent({ domain, reason: null, audible: false, focused: true }), domain).toBe(false);
    }
  });
});
