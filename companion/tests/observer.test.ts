import { describe, expect, it } from 'vitest';
import { buildObservation, isPdfUrl, type ObserverSnapshot } from '../src/companion/observer';
import { canonicalContent, isValidObservationContent, makeObservation } from '../src/companion/protocol';

function snapshot(overrides: Partial<ObserverSnapshot> = {}): ObserverSnapshot {
  return {
    window: { focused: true, incognito: false, kind: 'normal' },
    tab: { active: true, incognito: false, url: 'https://www.youtube.com/watch?v=abc123', audible: false, discarded: false },
    ...overrides,
  };
}

const REPORTABLE = { domain: 'youtube.com', reason: null, audible: false, focused: true } as const;

describe('buildObservation: reportable pages', () => {
  it('reports the registrable domain of the active tab in the focused normal window', () => {
    const obs = buildObservation(snapshot());
    expect(obs).toEqual(REPORTABLE);
    expect(isValidObservationContent(obs)).toBe(true);
  });

  it('carries only domain, reason, audible and focused (never URL, title or tab id)', () => {
    const obs = buildObservation(snapshot());
    expect(Object.keys(obs).sort()).toEqual(['audible', 'domain', 'focused', 'reason']);
    expect(canonicalContent(obs)).not.toContain('/');
    expect(canonicalContent(obs)).not.toContain('watch');
    expect(canonicalContent(obs)).not.toContain('abc123');
    const wire = makeObservation(obs, 1, 1_800_000_000_000);
    expect(Object.keys(wire)).toEqual(['v', 'kind', 'seq', 'ts_ms', 'domain', 'reason', 'audible', 'focused']);
    expect(JSON.stringify(wire)).not.toContain('youtube.com/watch');
  });

  it('reports audible only when the tab is audible and a domain is reported', () => {
    expect(buildObservation(snapshot({ tab: { active: true, url: 'https://www.youtube.com/', audible: true } })).audible).toBe(true);
    expect(buildObservation(snapshot({ tab: { active: true, url: 'https://www.youtube.com/' } })).audible).toBe(false);
    expect(buildObservation(snapshot({ tab: { active: true, url: 'https://www.youtube.com/', audible: false } })).audible).toBe(false);
  });

  it('reduces subdomains, ports, IDNs and private-suffix hosts like tldts does', () => {
    const url = (value: string) => buildObservation(snapshot({ tab: { active: true, url: value } }));
    expect(url('https://m.bbc.co.uk/news')).toEqual({ domain: 'bbc.co.uk', reason: null, audible: false, focused: true });
    expect(url('https://sub.example.org:8443/a?b=c#d').domain).toBe('example.org');
    expect(url('https://bücher.example/').domain).toBe('xn--bcher-kva.example');
    expect(url('https://foo.github.io/project').domain).toBe('github.io');
    expect(url('http://foo.unknown/').domain).toBe('foo.unknown');
  });
});

describe('buildObservation: focus and window state', () => {
  it('reports not_focused when the browser window is blurred, whatever the tab was', () => {
    const obs = buildObservation(
      snapshot({
        window: { focused: false, incognito: false, kind: 'normal' },
        tab: { active: true, url: 'https://www.youtube.com/', audible: true },
      }),
    );
    expect(obs).toEqual({ domain: null, reason: 'not_focused', audible: false, focused: false });
    expect(isValidObservationContent(obs)).toBe(true);
  });

  it('reports not_focused when there is no window at all', () => {
    expect(buildObservation({ window: null, tab: null })).toEqual({
      domain: null,
      reason: 'not_focused',
      audible: false,
      focused: false,
    });
  });

  it('does not reveal incognito when the browser is not focused', () => {
    const obs = buildObservation({
      window: { focused: false, incognito: true, kind: 'normal' },
      tab: { active: true, incognito: true, url: 'https://example.com/' },
    });
    expect(obs.reason).toBe('not_focused');
    expect(obs.focused).toBe(false);
  });

  it('reports no_tab when the focused window has no active tab', () => {
    expect(buildObservation({ window: { focused: true, incognito: false, kind: 'normal' }, tab: null })).toEqual({
      domain: null,
      reason: 'no_tab',
      audible: false,
      focused: true,
    });
    expect(buildObservation(snapshot({ tab: { active: false, url: 'https://example.com/' } })).reason).toBe('no_tab');
  });

  it('reports no_tab for focused non-normal windows (devtools, popup windows, etc.)', () => {
    for (const kind of ['popup', 'panel', 'app', 'devtools', 'other'] as const) {
      const obs = buildObservation(snapshot({ window: { focused: true, incognito: false, kind } }));
      expect(obs, kind).toEqual({ domain: null, reason: 'no_tab', audible: false, focused: true });
    }
  });
});

describe('buildObservation: incognito', () => {
  it('skips an incognito window even with a reportable URL and even when allowed in incognito', () => {
    const obs = buildObservation(
      snapshot({
        window: { focused: true, incognito: true, kind: 'normal' },
        tab: { active: true, incognito: true, url: 'https://www.youtube.com/', audible: true },
      }),
    );
    expect(obs).toEqual({ domain: null, reason: 'incognito', audible: false, focused: true });
  });

  it('skips an incognito tab even if the window reports normal', () => {
    const obs = buildObservation(
      snapshot({
        window: { focused: true, incognito: false, kind: 'normal' },
        tab: { active: true, incognito: true, url: 'https://example.com/', audible: true },
      }),
    );
    expect(obs).toEqual({ domain: null, reason: 'incognito', audible: false, focused: true });
  });

  it('reports incognito before looking at the tab URL (no-tab incognito window)', () => {
    const obs = buildObservation({ window: { focused: true, incognito: true, kind: 'normal' }, tab: null });
    expect(obs.reason).toBe('incognito');
    expect(obs.focused).toBe(true);
  });

  it('reports incognito rather than restricted for a non-web page in a private window', () => {
    const obs = buildObservation({
      window: { focused: true, incognito: true, kind: 'normal' },
      tab: { active: true, url: 'chrome://newtab/' },
    });
    expect(obs.reason).toBe('incognito');
  });
});

describe('buildObservation: restricted pages', () => {
  it('marks browser pages, extension pages, files and missing URLs as restricted', () => {
    for (const url of [
      'chrome://newtab/',
      'chrome://extensions/',
      'edge://settings/profiles',
      'about:blank',
      'about:preferences',
      'file:///C:/Users/me/notes.txt',
      'chrome-extension://mhjfbmdgcfjbbpaeojofohoefgiehjai/index.html?file=x.pdf',
      'view-source:https://example.com/',
      'data:text/html,hello',
      'blob:https://example.com/uuid',
      'devtools://devtools/bundled/inspector.html',
      '',
      undefined,
    ]) {
      const obs = buildObservation(snapshot({ tab: { active: true, url, audible: true } }));
      expect(obs, String(url)).toEqual({ domain: null, reason: 'restricted', audible: false, focused: true });
    }
  });

  it('marks discarded tabs as restricted before parsing the URL', () => {
    const obs = buildObservation(
      snapshot({ tab: { active: true, discarded: true, url: 'https://www.youtube.com/', audible: true } }),
    );
    expect(obs).toEqual({ domain: null, reason: 'restricted', audible: false, focused: true });
  });

  it('treats PDF documents as restricted', () => {
    expect(isPdfUrl(new URL('https://example.com/files/report.pdf'))).toBe(true);
    expect(isPdfUrl(new URL('https://example.com/files/REPORT.PDF?download=1'))).toBe(true);
    expect(isPdfUrl(new URL('https://example.com/files/report.pdf/view'))).toBe(false);
    for (const url of ['https://example.com/report.pdf', 'https://example.com/a/b.PDF?x=1', 'http://example.com/doc.pdf']) {
      const obs = buildObservation(snapshot({ tab: { active: true, url, audible: true } }));
      expect(obs, url).toEqual({ domain: null, reason: 'restricted', audible: false, focused: true });
    }
    // A page that merely mentions pdf in the query or path segment is not a PDF.
    expect(buildObservation(snapshot({ tab: { active: true, url: 'https://example.com/pdf/viewer' } })).domain).toBe('example.com');
    expect(buildObservation(snapshot({ tab: { active: true, url: 'https://example.com/files?name=a.pdf' } })).domain).toBe('example.com');
  });
});

describe('buildObservation: intranet and ignored', () => {
  it('marks IPs, localhost, single-label hosts and blocked suffixes as intranet', () => {
    for (const url of [
      'http://intranet/',
      'http://router/',
      'http://localhost:3000/',
      'http://192.168.1.10/admin',
      'http://10.1.2.3/',
      'http://127.0.0.1:8080/',
      'http://[::1]:3000/',
      'http://printer.local/',
      'http://jira.internal/',
      'http://nas.lan/',
      'http://box.home/',
      'http://wiki.corp/',
      'http://router.home.arpa/',
    ]) {
      const obs = buildObservation(snapshot({ tab: { active: true, url, audible: true } }));
      expect(obs, url).toEqual({ domain: null, reason: 'intranet', audible: false, focused: true });
    }
  });

  it('marks ignored base domains, accepting URLs, subdomains and case variants in the list', () => {
    for (const entry of ['youtube.com', 'https://www.YouTube.com/feed', 'm.youtube.com', 'YOUTUBE.COM', '*.youtube.com']) {
      const obs = buildObservation(snapshot(), [entry]);
      expect(obs, entry).toEqual({ domain: null, reason: 'ignored', audible: false, focused: true });
    }
    // Unrelated entries do not suppress the observation.
    expect(buildObservation(snapshot(), ['reddit.com', 'twitter.com'])).toEqual(REPORTABLE);
    expect(buildObservation(snapshot(), [])).toEqual(REPORTABLE);
  });

  it('keeps precedence: restricted beats intranet, intranet beats ignored, incognito beats everything but blur', () => {
    const ignored = ['youtube.com', 'intranet'];
    // A PDF hosted on an ignored/intranet-ish host is still restricted.
    expect(buildObservation(snapshot({ tab: { active: true, url: 'https://www.youtube.com/file.pdf' } }), ignored).reason).toBe(
      'restricted',
    );
    // Intranet wins over ignored.
    expect(buildObservation(snapshot({ tab: { active: true, url: 'http://intranet/' } }), ignored).reason).toBe('intranet');
    // Ignored applies after intranet/restricted.
    expect(buildObservation(snapshot(), ignored).reason).toBe('ignored');
    // Incognito wins over ignored.
    expect(
      buildObservation(
        snapshot({ window: { focused: true, incognito: true, kind: 'normal' }, tab: { active: true, incognito: true, url: 'https://www.youtube.com/' } }),
        ignored,
      ).reason,
    ).toBe('incognito');
  });

  it('every emitted observation passes wire validation', () => {
    const cases: ObserverSnapshot[] = [
      snapshot(),
      snapshot({ window: { focused: false, incognito: false, kind: 'normal' } }),
      snapshot({ window: { focused: true, incognito: true, kind: 'normal' } }),
      snapshot({ tab: { active: true, url: 'chrome://newtab/' } }),
      snapshot({ tab: { active: true, url: 'http://192.168.1.1/' } }),
      { window: { focused: true, incognito: false, kind: 'normal' }, tab: null },
      { window: null, tab: null },
    ];
    for (const snap of cases) {
      expect(isValidObservationContent(buildObservation(snap))).toBe(true);
    }
  });
});
