/**
 * Protocol v1 for the StillOnTask companion (mirrors `sot_bridge::protocol`).
 *
 * Extension -> host (first frame, then observations):
 *   { v: 1, kind: "hello", extension: "companion", version, protocol: 1 }
 *   { v: 1, kind: "observation", seq, ts_ms, domain, reason, audible, focused }
 * Host -> extension:
 *   { v: 1, kind: "hello_ack", protocol: 1, host_version }
 *   { v: 1, kind: "status", code: "app_not_running" | "host_error" }
 *
 * Observations never carry a URL, path, query, title or tab identifier. All
 * validators here are strict (unknown keys rejected) and mirror the Rust side.
 */
import { isReportableDomain } from './domain';

export const HOST_NAME = 'com.stillontask.host';
export const PROTOCOL_VERSION = 1;
export const EXTENSION_ID = 'companion';
/** Frame cap shared with the native host; a serialized message must fit. */
export const MAX_FRAME_BYTES = 16 * 1024;
/** Heartbeat interval: resends the current snapshot even when unchanged. */
export const HEARTBEAT_MS = 15_000;
/** Event coalescing window. */
export const DEBOUNCE_MS = 75;
/** Rolling-window cap on observation frames. */
export const MAX_FRAMES_PER_SECOND = 10;
/** Reconnect backoff: 1 s -> 2 s -> 5 s -> 15 s (cap). */
export const RECONNECT_BACKOFF_MS = [1_000, 2_000, 5_000, 15_000] as const;

export type Reason = 'not_focused' | 'incognito' | 'restricted' | 'intranet' | 'ignored' | 'no_tab';

export const REASONS: readonly Reason[] = ['not_focused', 'incognito', 'restricted', 'intranet', 'ignored', 'no_tab'];

/** The reportable part of an observation; what dedupe compares. */
export interface ObservationContent {
  domain: string | null;
  reason: Reason | null;
  audible: boolean;
  focused: boolean;
}

export interface Hello {
  v: 1;
  kind: 'hello';
  extension: 'companion';
  version: string;
  protocol: 1;
}

export interface Observation extends ObservationContent {
  v: 1;
  kind: 'observation';
  seq: number;
  ts_ms: number;
  domain: string | null;
  reason: Reason | null;
  audible: boolean;
  focused: boolean;
}

export interface HelloAck {
  v: 1;
  kind: 'hello_ack';
  protocol: 1;
  host_version: string;
}

export type StatusCode = 'app_not_running' | 'host_error';

export interface Status {
  v: 1;
  kind: 'status';
  code: StatusCode;
}

export type HostReply = HelloAck | Status;

const MAX_VERSION_LEN = 64;

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value);
}

function hasOnlyKeys(record: Record<string, unknown>, allowed: readonly string[]): boolean {
  return Object.keys(record).every((key) => allowed.includes(key));
}

function isVersionString(value: unknown): value is string {
  // Printable ASCII, 1–64 chars (same rule as the Rust bridge).
  return typeof value === 'string' && /^[\x21-\x7e]{1,64}$/.test(value) && value.length <= MAX_VERSION_LEN;
}

/** First frame on every native port connection. */
export function makeHello(version: string): Hello {
  return { v: 1, kind: 'hello', extension: 'companion', version, protocol: 1 };
}

/** Full observation snapshot. `seq` starts at 1 on every connection. */
export function makeObservation(content: ObservationContent, seq: number, tsMs: number): Observation {
  return {
    v: 1,
    kind: 'observation',
    seq,
    ts_ms: tsMs,
    domain: content.domain,
    reason: content.reason,
    audible: content.audible,
    focused: content.focused,
  };
}

/**
 * Canonical JSON of the deduped fields, in a fixed key order. Two observations
 * with the same domain/reason/audible/focused produce the same string,
 * regardless of how the content object was built.
 */
export function canonicalContent(content: ObservationContent): string {
  return JSON.stringify({
    domain: content.domain,
    reason: content.reason,
    audible: content.audible,
    focused: content.focused,
  });
}

/** Serialized byte length of a message (UTF-8), checked against the frame cap. */
export function frameByteLength(message: unknown): number {
  return new TextEncoder().encode(JSON.stringify(message)).length;
}

/** Parses a message received from the native port; returns `null` for anything unexpected. */
export function parseHostReply(raw: unknown): HostReply | null {
  if (!isRecord(raw) || raw.v !== PROTOCOL_VERSION) return null;
  if (raw.kind === 'hello_ack') {
    if (!hasOnlyKeys(raw, ['v', 'kind', 'protocol', 'host_version'])) return null;
    if (raw.protocol !== PROTOCOL_VERSION || !isVersionString(raw.host_version)) return null;
    return { v: 1, kind: 'hello_ack', protocol: 1, host_version: raw.host_version };
  }
  if (raw.kind === 'status') {
    if (!hasOnlyKeys(raw, ['v', 'kind', 'code'])) return null;
    if (raw.code !== 'app_not_running' && raw.code !== 'host_error') return null;
    return { v: 1, kind: 'status', code: raw.code };
  }
  return null;
}

/**
 * Validates observation content before it goes on the wire. Mirrors
 * `Observation::validate` on the Rust side:
 * - domain and reason are mutually exclusive and one is present;
 * - a domain has valid LDH shape (and is never a URL);
 * - unfocused means `reason: "not_focused"`, and `"not_focused"` means unfocused.
 */
export function isValidObservationContent(content: ObservationContent): boolean {
  const { domain, reason, focused } = content;
  if (typeof content.audible !== 'boolean' || typeof focused !== 'boolean') return false;
  if (domain !== null && reason !== null) return false;
  if (domain === null && reason === null) return false;
  if (domain !== null) {
    if (typeof domain !== 'string' || !focused) return false;
    // Defence in depth: even a buggy observer cannot put an intranet host,
    // IP literal or URL on the wire.
    return isReportableDomain(domain);
  }
  if (reason === null || !REASONS.includes(reason)) return false;
  return focused ? reason !== 'not_focused' : reason === 'not_focused';
}
