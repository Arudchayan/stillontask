/**
 * Domain reduction and filtering for the companion.
 *
 * The extension is the only place a URL is ever seen. It reduces http(s) URLs
 * to their registrable (eTLD+1) domain with tldts (`allowPrivateDomains: false`)
 * and drops everything that must never be reported: IP literals, localhost,
 * single-label hosts and the fixed intranet suffix list. Only the result — a
 * base domain like `youtube.com` — can enter an observation.
 */
import { parse as parseDomainInfo } from 'tldts';

/** Fixed blocklist for private/intranet names (never reported, even if ignored is empty). */
export const INTRANET_SUFFIXES = ['.local', '.internal', '.lan', '.home', '.corp', '.home.arpa'] as const;

const IPV4 = /^(\d{1,3})\.(\d{1,3})\.(\d{1,3})\.(\d{1,3})$/;
const LABEL = /^[a-z0-9-]+$/;

/** Lowercase a hostname and drop a trailing root dot. */
export function normalizeHostname(hostname: string): string {
  return hostname.trim().toLowerCase().replace(/\.$/, '');
}

/** Parses a URL only if it is an ordinary web page (`http:` or `https:`). */
export function parseWebUrl(url: string | undefined | null): URL | null {
  if (!url) return null;
  let parsed: URL;
  try {
    parsed = new URL(url);
  } catch {
    return null;
  }
  return parsed.protocol === 'http:' || parsed.protocol === 'https:' ? parsed : null;
}

/** True for IPv4/IPv6 literals (`URL.hostname` keeps brackets around IPv6). */
export function isIpLiteral(hostname: string): boolean {
  const host = normalizeHostname(hostname).replace(/^\[|\]$/g, '');
  if (host.includes(':')) return true;
  const match = IPV4.exec(host);
  return match !== null && match.slice(1).every((octet) => Number(octet) <= 255);
}

/**
 * True when the hostname belongs to the local machine or a private network:
 * IP literals, `localhost`, single-label hosts (`intranet`, `router`) and
 * anything ending in `.local`, `.internal`, `.lan`, `.home`, `.corp` or
 * `.home.arpa`.
 */
export function isIntranetHost(hostname: string): boolean {
  const host = normalizeHostname(hostname).replace(/^\[|\]$/g, '');
  if (!host) return false;
  if (host.includes(':')) return true;
  if (IPV4.test(host)) return true;
  if (host === 'localhost' || !host.includes('.')) return true;
  return INTRANET_SUFFIXES.some((suffix) => host.endsWith(suffix));
}

/**
 * JSON/ASCII LDH shape check mirroring `sot_bridge::validate_domain`:
 * 2+ lowercase labels, each 1–63 chars of `[a-z0-9-]` without edge hyphens,
 * total <= 253, top-level label non-numeric and at least 2 chars.
 */
export function isValidDomainShape(domain: string): boolean {
  if (domain.length === 0 || domain.length > 253 || !domain.includes('.')) return false;
  const labels = domain.split('.');
  for (const label of labels) {
    if (label.length === 0 || label.length > 63) return false;
    if (label.startsWith('-') || label.endsWith('-')) return false;
    if (!LABEL.test(label)) return false;
  }
  const tld = labels[labels.length - 1] ?? '';
  if (tld.length < 2 || /^\d+$/.test(tld)) return false;
  return true;
}

/**
 * True when a registrable domain may be reported: valid LDH shape and not an
 * IP literal, localhost, single-label host or intranet suffix.
 */
export function isReportableDomain(domain: string): boolean {
  // Strict: callers normalise first (URL hostnames and tldts output are already
  // lowercase ASCII), so uppercase or trailing dots mean a bug upstream.
  if (!domain) return false;
  if (isIntranetHost(domain)) return false;
  return isValidDomainShape(domain);
}

/**
 * Reduces a hostname to its registrable domain via the Public Suffix List
 * (`allowPrivateDomains: false`, so `foo.github.io` -> `github.io`, and
 * `*.local` style hosts are handled by the intranet filter). Returns `null`
 * for public suffixes themselves, IPs, intranet names and malformed hosts.
 */
export function registrableDomainFromHostname(hostname: string): string | null {
  const host = normalizeHostname(hostname);
  if (!host || isIntranetHost(host)) return null;
  const info = parseDomainInfo(host, { allowPrivateDomains: false });
  if (info.isIp || !info.domain) return null;
  const domain = normalizeHostname(info.domain);
  return isReportableDomain(domain) ? domain : null;
}

/** Maps an http(s) URL straight to its reportable registrable domain, or `null`. */
export function extractReportableDomain(url: string | undefined | null): string | null {
  const parsed = parseWebUrl(url);
  if (!parsed) return null;
  return registrableDomainFromHostname(parsed.hostname);
}

/**
 * Normalises one entry of the user's ignored list to a reportable base domain.
 * Accepts `example.com`, `www.Example.com`, `*.example.com`, full URLs and
 * subdomains; drops empty, intranet and malformed entries.
 */
export function normalizeIgnoredEntry(entry: string): string | null {
  let value = entry.trim().toLowerCase();
  if (!value) return null;
  if (value.includes('://')) {
    return extractReportableDomain(value);
  }
  value = value
    .replace(/^\*\./, '')
    .replace(/^\./, '')
    .replace(/\/.*$/, '')
    .replace(/:\d+$/, '')
    .replace(/\.$/, '');
  if (!value) return null;
  return registrableDomainFromHostname(value);
}

/** True when `domain` (a reportable base domain) is covered by an ignored entry. */
export function isIgnoredDomain(domain: string, ignoredEntries: readonly string[]): boolean {
  const target = normalizeHostname(domain);
  for (const entry of ignoredEntries) {
    if (normalizeIgnoredEntry(entry) === target) return true;
  }
  return false;
}
