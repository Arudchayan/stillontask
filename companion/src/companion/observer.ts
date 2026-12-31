/**
 * Pure observation building: browser state in, one observation snapshot out.
 *
 * No browser APIs are touched here so every rule (focus, incognito, restricted
 * pages, intranet filter, ignored list, audible) is unit-testable. The glue
 * that reads `windows`/`tabs` lives in `browser.ts`.
 *
 * Privacy rules baked in:
 * - the URL is parsed here and discarded; only the registrable domain can leave;
 * - incognito wins over everything except "not focused" (a blurred private
 *   window reports only `not_focused`);
 * - every observation without a domain has `audible: false`, so no audio state
 *   leaks for pages that are not reported.
 */
import {
  isIgnoredDomain,
  isIntranetHost,
  normalizeHostname,
  parseWebUrl,
  registrableDomainFromHostname,
} from './domain';
import type { ObservationContent, Reason } from './protocol';

export type WindowKind = 'normal' | 'popup' | 'panel' | 'app' | 'devtools' | 'other';

export interface WindowSnapshot {
  focused: boolean;
  incognito: boolean;
  kind: WindowKind;
}

export interface TabSnapshot {
  active: boolean;
  incognito?: boolean;
  url?: string;
  audible?: boolean;
  discarded?: boolean;
}

export interface ObserverSnapshot {
  /** Last focused browser window, or `null` when no window exists. */
  window: WindowSnapshot | null;
  /** Active tab of that window, or `null` when unavailable. */
  tab: TabSnapshot | null;
}

function noDomain(reason: Reason, focused: boolean): ObservationContent {
  return { domain: null, reason, audible: false, focused };
}

/** `.pdf` paths are treated as restricted (browser PDF viewers are not tracked). */
export function isPdfUrl(url: URL): boolean {
  return url.pathname.toLowerCase().endsWith('.pdf');
}

/**
 * Snapshot -> observation content.
 *
 * Precedence:
 * 1. no window / window not focused          -> not_focused (focused: false)
 * 2. window or tab incognito                 -> incognito
 * 3. focused window is not a normal window   -> no_tab
 * 4. no active tab                           -> no_tab
 * 5. discarded tab                           -> restricted
 * 6. non-http(s) URL or PDF                  -> restricted
 * 7. intranet / IP / localhost / suffix host -> intranet
 * 8. not registrable / invalid domain shape -> restricted
 * 9. domain on the ignored list              -> ignored
 * 10. otherwise                              -> domain + audible
 */
export function buildObservation(snapshot: ObserverSnapshot, ignoredDomains: readonly string[] = []): ObservationContent {
  const { window, tab } = snapshot;

  if (!window || !window.focused) {
    return noDomain('not_focused', false);
  }
  if (window.incognito || tab?.incognito === true) {
    return noDomain('incognito', true);
  }
  if (window.kind !== 'normal') {
    return noDomain('no_tab', true);
  }
  if (!tab || !tab.active) {
    return noDomain('no_tab', true);
  }
  if (tab.discarded === true) {
    return noDomain('restricted', true);
  }

  const url = parseWebUrl(tab.url);
  if (!url) {
    return noDomain('restricted', true);
  }
  if (isPdfUrl(url)) {
    return noDomain('restricted', true);
  }

  const hostname = normalizeHostname(url.hostname);
  if (isIntranetHost(hostname)) {
    return noDomain('intranet', true);
  }
  const domain = registrableDomainFromHostname(hostname);
  if (!domain) {
    return noDomain('restricted', true);
  }
  if (isIgnoredDomain(domain, ignoredDomains)) {
    return noDomain('ignored', true);
  }

  return { domain, reason: null, audible: tab.audible === true, focused: true };
}
