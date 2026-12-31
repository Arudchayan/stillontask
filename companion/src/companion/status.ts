/**
 * Connection status persisted by the background worker and rendered by the
 * popup. Pure types/parsing only, so it can be unit-tested without a browser.
 */
import type { Reason } from './protocol';

export type ConnectionState = 'connected' | 'app_not_running' | 'disconnected';

export interface CompanionStatus {
  connection: ConnectionState;
  /** Base domain last reported on the current connection, if any. */
  domain: string | null;
  /** Reason last reported when there is no domain, if any. */
  reason: Reason | null;
  updatedAt: number;
  hostVersion?: string;
}

export const DEFAULT_STATUS: CompanionStatus = {
  connection: 'disconnected',
  domain: null,
  reason: null,
  updatedAt: 0,
};

const REASON_SET: readonly string[] = ['not_focused', 'incognito', 'restricted', 'intranet', 'ignored', 'no_tab'];

/** Defensive read of an untrusted storage value; falls back to "Waiting". */
export function parseCompanionStatus(raw: unknown): CompanionStatus {
  if (typeof raw !== 'object' || raw === null) return { ...DEFAULT_STATUS };
  const value = raw as Record<string, unknown>;
  const connection = value.connection;
  if (connection !== 'connected' && connection !== 'app_not_running' && connection !== 'disconnected') {
    return { ...DEFAULT_STATUS };
  }
  const domain = typeof value.domain === 'string' ? value.domain : null;
  const reason = typeof value.reason === 'string' && REASON_SET.includes(value.reason) ? (value.reason as Reason) : null;
  const updatedAt = typeof value.updatedAt === 'number' && Number.isFinite(value.updatedAt) ? value.updatedAt : 0;
  const hostVersion = typeof value.hostVersion === 'string' ? value.hostVersion : undefined;
  return { connection, domain, reason, updatedAt, ...(hostVersion ? { hostVersion } : {}) };
}

/** Popup pill label for each connection state. */
export function statusLabel(connection: ConnectionState): string {
  switch (connection) {
    case 'connected':
      return 'Connected';
    case 'app_not_running':
      return 'App not running';
    case 'disconnected':
      return 'Waiting';
  }
}

/** One-line explanation shown under the reported site. */
export function statusDetail(status: CompanionStatus): string {
  if (status.connection === 'app_not_running') {
    return "StillOnTask isn't running. It will connect when the app starts.";
  }
  if (status.connection !== 'connected') {
    return 'Looking for the StillOnTask app…';
  }
  if (status.domain) {
    return 'Sharing the active site with StillOnTask.';
  }
  switch (status.reason) {
    case 'not_focused':
      return 'Browser is not in focus.';
    case 'incognito':
      return 'Private window — nothing is reported.';
    case 'restricted':
      return "This page can't be reported.";
    case 'intranet':
      return 'Local network pages are never reported.';
    case 'ignored':
      return 'This site is on your ignored list.';
    case 'no_tab':
      return 'No reportable tab.';
    default:
      return 'No site is being reported right now.';
  }
}
