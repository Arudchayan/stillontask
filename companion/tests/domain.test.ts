import { describe, expect, it } from 'vitest';
import {
  extractReportableDomain,
  isIgnoredDomain,
  isIntranetHost,
  isIpLiteral,
  isReportableDomain,
  isValidDomainShape,
  normalizeIgnoredEntry,
  parseWebUrl,
  registrableDomainFromHostname,
} from '../src/companion/domain';

describe('parseWebUrl', () => {
  it('accepts only http and https', () => {
    expect(parseWebUrl('https://example.com/a')?.hostname).toBe('example.com');
    expect(parseWebUrl('http://example.com')?.hostname).toBe('example.com');
    for (const url of [
      'chrome://extensions/',
      'edge://settings',
      'about:blank',
      'file:///C:/Users/me/secret.pdf',
      'chrome-extension://mhjfbmdgcfjbbpaeojofohoefgiehjai/index.html',
      'view-source:https://example.com/',
      'data:text/html,<h1>hi</h1>',
      'ftp://example.com/file',
      'javascript:alert(1)',
      'not a url',
      '',
      null,
      undefined,
    ]) {
      expect(parseWebUrl(url), `should reject ${String(url)}`).toBeNull();
    }
  });
});

describe('extractReportableDomain', () => {
  it('reduces URLs to their registrable domain (PSL, allowPrivateDomains: false)', () => {
    expect(extractReportableDomain('https://www.youtube.com/watch?v=abc&t=10#comments')).toBe('youtube.com');
    expect(extractReportableDomain('https://m.bbc.co.uk/news')).toBe('bbc.co.uk');
    expect(extractReportableDomain('https://sub.domain.example.org:8443/path?q=1#frag')).toBe('example.org');
    expect(extractReportableDomain('https://user:pass@example.com/')).toBe('example.com');
    expect(extractReportableDomain('https://www.example.com./')).toBe('example.com');
    expect(extractReportableDomain('http://EXAMPLE.COM/A')).toBe('example.com');
    // Private suffixes are not collapsed (allowPrivateDomains: false).
    expect(extractReportableDomain('https://foo.github.io/project')).toBe('github.io');
    // IDN hosts arrive punycoded from the URL parser and pass LDH validation.
    expect(extractReportableDomain('https://bücher.example/')).toBe('xn--bcher-kva.example');
    // Unknown TLDs still have a registrable shape and are treated as dotted hosts.
    expect(extractReportableDomain('http://foo.unknown/')).toBe('foo.unknown');
  });

  it('never reports non-web schemes, public suffixes or malformed URLs', () => {
    expect(extractReportableDomain('https://co.uk/')).toBeNull();
    expect(extractReportableDomain('https://com/')).toBeNull();
    expect(extractReportableDomain('chrome://settings')).toBeNull();
    expect(extractReportableDomain('chrome-extension://abc/page.html')).toBeNull();
    expect(extractReportableDomain('file:///C:/report.pdf')).toBeNull();
    expect(extractReportableDomain('about:blank')).toBeNull();
    expect(extractReportableDomain('view-source:https://example.com/')).toBeNull();
    expect(extractReportableDomain('not a url')).toBeNull();
    expect(extractReportableDomain('')).toBeNull();
    expect(extractReportableDomain(null)).toBeNull();
    expect(extractReportableDomain(undefined)).toBeNull();
  });

  it('never reports IP literals, localhost, single-label hosts or intranet names', () => {
    for (const url of [
      'http://192.168.1.1/admin',
      'http://127.0.0.1:8080/',
      'http://10.0.0.5/',
      'http://[::1]:3000/',
      'http://[fe80::1]/',
      'http://localhost:3000/',
      'http://localhost/',
      'http://intranet/',
      'http://router/',
      'http://printer.local/',
      'http://foo.local:631/',
      'http://jira.internal/',
      'http://nas.lan/',
      'http://box.home/',
      'http://wiki.corp/',
      'http://router.home.arpa/',
    ]) {
      expect(extractReportableDomain(url), `should drop ${url}`).toBeNull();
    }
  });
});

describe('isIntranetHost', () => {
  it('flags IPs, localhost, single-label hosts and blocked suffixes', () => {
    for (const host of [
      'localhost',
      'LOCALHOST',
      'localhost.',
      'intranet',
      'router',
      'printer.local',
      'foo.local',
      'x.internal',
      'nas.lan',
      'box.home',
      'jira.corp',
      'router.home.arpa',
      '192.168.1.1',
      '10.0.0.1',
      '127.0.0.1',
      '[::1]',
      '::1',
      'fe80::1',
      'foo.LOCAL',
      'printer.local.',
    ]) {
      expect(isIntranetHost(host), `should flag ${host}`).toBe(true);
    }
  });

  it('does not flag ordinary public hostnames that merely contain a blocked word', () => {
    for (const host of [
      'example.com',
      'bbc.co.uk',
      'my-local.com',
      'home.example.com',
      'local.example.com',
      'corp.example.com',
      'internal.example.com',
      'notlocalhost.com',
      '192.168.1.1.example.com',
      'localhost.example.com',
    ]) {
      expect(isIntranetHost(host), `should allow ${host}`).toBe(false);
    }
  });
});

describe('isIpLiteral', () => {
  it('detects IPv4 and IPv6', () => {
    expect(isIpLiteral('192.168.0.1')).toBe(true);
    expect(isIpLiteral('255.255.255.255')).toBe(true);
    expect(isIpLiteral('999.1.1.1')).toBe(false);
    expect(isIpLiteral('1.2.3')).toBe(false);
    expect(isIpLiteral('[::1]')).toBe(true);
    expect(isIpLiteral('2001:db8::1')).toBe(true);
    expect(isIpLiteral('example.com')).toBe(false);
  });
});

describe('domain shape and reportability', () => {
  it('accepts valid LDH registrable shapes', () => {
    for (const domain of ['example.com', 'bbc.co.uk', 'xn--bcher-kva.example', '123.example', 'my-site.io', 'sub.example.org']) {
      expect(isValidDomainShape(domain), domain).toBe(true);
      expect(isReportableDomain(domain), domain).toBe(true);
    }
  });

  it('rejects malformed or non-reportable domains', () => {
    for (const domain of [
      '',
      'localhost',
      'intranet',
      'printer.local',
      'foo.home.arpa',
      '192.168.1.1',
      'EXAMPLE.com',
      'https://example.com',
      'example.com/path',
      'exa mple.com',
      'example..com',
      '.example.com',
      'example.com.',
      '-example.com',
      'example-.com',
      'a.b',
      'example.c',
      'under_score.com',
      'ünicode.example',
      'a'.repeat(64) + '.com',
    ]) {
      expect(isReportableDomain(domain), `should reject ${JSON.stringify(domain)}`).toBe(false);
    }
  });

  it('registrableDomainFromHostname returns null rather than guessing for bad hosts', () => {
    expect(registrableDomainFromHostname('www.bbc.co.uk')).toBe('bbc.co.uk');
    expect(registrableDomainFromHostname('co.uk')).toBeNull();
    expect(registrableDomainFromHostname('localhost')).toBeNull();
    expect(registrableDomainFromHostname('printer.local')).toBeNull();
    expect(registrableDomainFromHostname('a.b')).toBeNull();
  });
});

describe('ignored list', () => {
  it('normalises user entries to registrable base domains', () => {
    expect(normalizeIgnoredEntry('https://www.YouTube.com/shorts')).toBe('youtube.com');
    expect(normalizeIgnoredEntry('www.bbc.co.uk')).toBe('bbc.co.uk');
    expect(normalizeIgnoredEntry('YOUTUBE.COM')).toBe('youtube.com');
    expect(normalizeIgnoredEntry('*.reddit.com')).toBe('reddit.com');
    expect(normalizeIgnoredEntry('.reddit.com')).toBe('reddit.com');
    expect(normalizeIgnoredEntry('mail.google.com')).toBe('google.com');
    expect(normalizeIgnoredEntry('example.com:443')).toBe('example.com');
    expect(normalizeIgnoredEntry('  news.ycombinator.com  ')).toBe('ycombinator.com');
    for (const bad of ['', '   ', 'localhost', 'http://192.168.1.1/', 'not a domain', 'foo.local', 'https://co.uk/', 'com']) {
      expect(normalizeIgnoredEntry(bad), `should drop ${JSON.stringify(bad)}`).toBeNull();
    }
  });

  it('matches a reportable domain against any form of its entry', () => {
    expect(isIgnoredDomain('youtube.com', ['https://www.youtube.com/feed/subscriptions'])).toBe(true);
    expect(isIgnoredDomain('youtube.com', ['m.youtube.com'])).toBe(true);
    expect(isIgnoredDomain('youtube.com', ['youtube.com '])).toBe(true);
    expect(isIgnoredDomain('reddit.com', ['youtube.com', 'twitter.com'])).toBe(false);
    expect(isIgnoredDomain('example.com', [])).toBe(false);
    // Entries never match by suffix.
    expect(isIgnoredDomain('notyoutube.com', ['youtube.com'])).toBe(false);
    expect(isIgnoredDomain('example.com', ['sub.example.com'])).toBe(true); // sub reduces to the base domain
  });
});
