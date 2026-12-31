import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { CompanionConnection, type NativePortLike } from '../src/companion/connection';
import {
  HEARTBEAT_MS,
  MAX_FRAMES_PER_SECOND,
  makeHello,
  type Hello,
  type Observation,
  type ObservationContent,
} from '../src/companion/protocol';
import type { CompanionStatus } from '../src/companion/status';

const VERSION = '0.1.0';
const START_TIME = 1_800_000_000_000; // fixed fake wall clock (ms)

const DOMAIN: ObservationContent = { domain: 'example.com', reason: null, audible: false, focused: true };
const ACK = { v: 1, kind: 'hello_ack', protocol: 1, host_version: '0.0.1' } as const;
const APP_NOT_RUNNING = { v: 1, kind: 'status', code: 'app_not_running' } as const;
const HOST_ERROR = { v: 1, kind: 'status', code: 'host_error' } as const;

/** In-memory stand-in for a `runtime.Port` from `connectNative`. */
class FakePort implements NativePortLike {
  readonly posted: unknown[] = [];
  private readonly messageListeners: Array<(message: unknown) => void> = [];
  private readonly disconnectListeners: Array<() => void> = [];
  closed = false;
  disconnectedByExtension = false;

  onMessage = {
    addListener: (listener: (message: unknown) => void) => {
      this.messageListeners.push(listener);
    },
  };

  onDisconnect = {
    addListener: (listener: () => void) => {
      this.disconnectListeners.push(listener);
    },
  };

  postMessage(message: unknown): void {
    if (this.closed) throw new Error('port is closed');
    this.posted.push(message);
  }

  disconnect(): void {
    this.disconnectedByExtension = true;
    this.closed = true;
  }

  /** Host process exited / browser closed the port from the other side. */
  closeFromHost(): void {
    this.closed = true;
    for (const listener of [...this.disconnectListeners]) listener();
  }

  /** Deliver a message from the host to the extension. */
  emit(message: unknown): void {
    if (this.closed) throw new Error('port is closed');
    for (const listener of [...this.messageListeners]) listener(message);
  }

  get hello(): Hello | undefined {
    return this.posted[0] as Hello | undefined;
  }

  get observations(): Observation[] {
    return this.posted.filter((message): message is Observation => (message as { kind?: string }).kind === 'observation');
  }
}

interface HarnessOptions {
  /** Number of initial connectNative calls that throw (host missing). */
  throwConnects?: number;
}

function createHarness(options: HarnessOptions = {}) {
  const ports: FakePort[] = [];
  const connectTimes: number[] = [];
  const hosts: string[] = [];
  const statuses: CompanionStatus[] = [];
  let throwsLeft = options.throwConnects ?? 0;
  let content: ObservationContent = { ...DOMAIN };
  let observationCalls = 0;

  const connection = new CompanionConnection({
    connectNative: (host) => {
      connectTimes.push(Date.now());
      hosts.push(host);
      if (throwsLeft > 0) {
        throwsLeft -= 1;
        throw new Error('Specified native messaging host not found.');
      }
      const port = new FakePort();
      ports.push(port);
      return port;
    },
    getObservation: () => {
      observationCalls += 1;
      return { ...content };
    },
    onStatus: (status) => {
      statuses.push(status);
    },
    version: VERSION,
  });

  return {
    connection,
    ports,
    connectTimes,
    hosts,
    statuses,
    get observationCalls() {
      return observationCalls;
    },
    get content() {
      return content;
    },
    setContent(next: ObservationContent) {
      content = next;
    },
    port(index = ports.length - 1): FakePort {
      const port = ports[index];
      if (!port) throw new Error(`no port at index ${index}`);
      return port;
    },
    async advance(ms: number) {
      await vi.advanceTimersByTimeAsync(ms);
    },
  };
}

beforeEach(() => {
  vi.useFakeTimers();
  vi.setSystemTime(START_TIME);
});

afterEach(() => {
  vi.useRealTimers();
});

describe('handshake and observations', () => {
  it('sends hello first, then a coalesced observation, and becomes connected on hello_ack', async () => {
    const h = createHarness();
    h.connection.start();
    expect(h.ports).toHaveLength(1);
    expect(h.hosts).toEqual(['com.stillontask.host']);

    const port = h.port();
    expect(port.posted).toHaveLength(1);
    expect(port.posted[0]).toEqual(makeHello(VERSION));

    // First snapshot is debounced 75 ms.
    await h.advance(74);
    expect(port.posted).toHaveLength(1);
    await h.advance(1);
    expect(port.posted).toHaveLength(2);
    const first = port.observations[0]!;
    expect(first).toEqual({
      v: 1,
      kind: 'observation',
      seq: 1,
      ts_ms: START_TIME + 75,
      ...DOMAIN,
    });
    expect(Object.keys(first)).toEqual(['v', 'kind', 'seq', 'ts_ms', 'domain', 'reason', 'audible', 'focused']);

    // No status writes before the tray acknowledges hello.
    expect(h.statuses).toHaveLength(0);

    port.emit(ACK);
    expect(h.statuses).toHaveLength(1);
    expect(h.statuses[0]).toMatchObject({ connection: 'connected', domain: 'example.com', reason: null, hostVersion: '0.0.1' });
  });

  it('dedupes identical snapshots, increments seq, and reports domain changes to status', async () => {
    const h = createHarness();
    h.connection.start();
    const port = h.port();
    await h.advance(75);
    port.emit(ACK);
    const statusCountAfterAck = h.statuses.length;

    // Same content: no frame, no recompute-driven send.
    h.connection.notifyChange();
    await h.advance(200);
    expect(port.observations).toHaveLength(1);

    // Audible flips: new frame, but the reported domain did not change -> no status write.
    h.setContent({ ...DOMAIN, audible: true });
    h.connection.notifyChange();
    await h.advance(75);
    expect(port.observations).toHaveLength(2);
    expect(port.observations[1]).toMatchObject({ seq: 2, domain: 'example.com', audible: true, ts_ms: START_TIME + 75 + 200 + 75 });
    expect(h.statuses).toHaveLength(statusCountAfterAck);

    // Domain change: new frame and a connected status update carrying the domain.
    h.setContent({ domain: null, reason: 'not_focused', audible: false, focused: false });
    h.connection.notifyChange();
    await h.advance(75);
    expect(port.observations).toHaveLength(3);
    expect(port.observations[2]).toMatchObject({ seq: 3, domain: null, reason: 'not_focused', focused: false });
    expect(h.statuses.at(-1)).toMatchObject({ connection: 'connected', domain: null, reason: 'not_focused' });

    // Sequentially strictly increasing, integer timestamps.
    const seqs = port.observations.map((obs) => obs.seq);
    expect(seqs).toEqual([1, 2, 3]);
    for (const obs of port.observations) {
      expect(Number.isInteger(obs.seq)).toBe(true);
      expect(Number.isInteger(obs.ts_ms)).toBe(true);
      expect(obs.ts_ms).toBeGreaterThan(0);
    }
  });

  it('coalesces a burst of events into one recompute 75 ms after the last event', async () => {
    const h = createHarness();
    h.connection.start();
    const port = h.port();
    await h.advance(75);
    const baseCalls = h.observationCalls;
    h.setContent({ domain: 'example.org', reason: null, audible: false, focused: true });

    h.connection.notifyChange();
    await h.advance(20);
    h.connection.notifyChange();
    await h.advance(20);
    h.connection.notifyChange();
    await h.advance(74);
    expect(h.observationCalls).toBe(baseCalls);
    expect(port.observations).toHaveLength(1);

    await h.advance(1);
    expect(h.observationCalls).toBe(baseCalls + 1);
    expect(port.observations).toHaveLength(2);
    expect(port.observations[1]).toMatchObject({ seq: 2, domain: 'example.org' });
  });

  it('sends a heartbeat every 15 s even when the snapshot is unchanged', async () => {
    const h = createHarness();
    h.connection.start();
    const port = h.port();
    await h.advance(75);
    port.emit(ACK);
    expect(port.observations).toHaveLength(1);

    await h.advance(HEARTBEAT_MS - 75);
    expect(port.observations).toHaveLength(2);
    const beat1 = port.observations[1]!;
    expect(beat1).toMatchObject({ ...DOMAIN, seq: 2, ts_ms: START_TIME + HEARTBEAT_MS });

    await h.advance(HEARTBEAT_MS);
    expect(port.observations).toHaveLength(3);
    expect(port.observations[2]).toMatchObject({ ...DOMAIN, seq: 3, ts_ms: START_TIME + 2 * HEARTBEAT_MS });

    // Heartbeat does not cause redundant status writes (same connected key).
    expect(h.statuses.filter((s) => s.connection === 'connected')).toHaveLength(1);
  });

  it('ignores malformed or unexpected host messages without breaking the connection', async () => {
    const h = createHarness();
    h.connection.start();
    const port = h.port();
    await h.advance(75);
    port.emit(null);
    port.emit('garbage');
    port.emit({ v: 2, kind: 'hello_ack', protocol: 1, host_version: '0.0.1' });
    port.emit({ v: 1, kind: 'hello_ack', protocol: 1, host_version: '0.0.1', unexpected: true });
    port.emit({ v: 1, kind: 'status', code: 'app_busy' });
    port.emit({ v: 1, kind: 'hello', extension: 'companion', version: VERSION, protocol: 1 });
    expect(h.statuses).toHaveLength(0);

    port.emit(ACK);
    expect(h.statuses.at(-1)).toMatchObject({ connection: 'connected' });

    // Connection still works after the noise.
    h.setContent({ domain: 'example.net', reason: null, audible: false, focused: true });
    h.connection.notifyChange();
    await h.advance(75);
    expect(port.observations.at(-1)).toMatchObject({ seq: 2, domain: 'example.net' });
  });
});

describe('app_not_running and reconnect backoff', () => {
  it('reports app_not_running and retries at 1 s, 2 s, 5 s, 15 s, 15 s', async () => {
    const h = createHarness();
    h.connection.start();
    const delays: number[] = [1_000, 2_000, 5_000, 15_000, 15_000];

    for (const [index, delay] of delays.entries()) {
      const port = h.port();
      expect(port.posted[0]).toEqual(makeHello(VERSION));
      port.emit(APP_NOT_RUNNING);
      expect(h.statuses.at(-1)).toMatchObject({ connection: 'app_not_running', domain: null, reason: null });
      port.closeFromHost();
      // The status right before disconnect is not overwritten or duplicated.
      expect(h.statuses.at(-1)).toMatchObject({ connection: 'app_not_running' });

      const before = h.ports.length;
      await h.advance(delay - 1);
      expect(h.ports, `attempt ${index + 1} fired early`).toHaveLength(before);
      await h.advance(1);
      expect(h.ports, `attempt ${index + 1} did not fire on time`).toHaveLength(before + 1);
    }

    const deltas = h.connectTimes.slice(1).map((time, index) => time - (h.connectTimes[index] ?? 0));
    expect(deltas).toEqual(delays);
    // Status stayed app_not_running across all retries; no flicker to Waiting.
    expect(new Set(h.statuses.map((s) => s.connection))).toEqual(new Set(['app_not_running']));
    // Every retry still sends hello first.
    for (const port of h.ports) expect(port.hello).toEqual(makeHello(VERSION));
  });

  it('resets the backoff after a successful hello_ack', async () => {
    const h = createHarness();
    h.connection.start();
    const p0 = h.port();
    await h.advance(75);
    p0.emit(ACK);

    p0.closeFromHost();
    expect(h.statuses.at(-1)).toMatchObject({ connection: 'disconnected', domain: null, reason: null });
    await h.advance(999);
    expect(h.ports).toHaveLength(1);
    await h.advance(1);
    expect(h.ports).toHaveLength(2);

    const p1 = h.port();
    p1.emit(ACK);
    p1.closeFromHost();
    await h.advance(999);
    expect(h.ports).toHaveLength(2);
    await h.advance(1);
    expect(h.ports).toHaveLength(3);
  });

  it('handles a silent disconnect (no status frame) as disconnected and keeps retrying', async () => {
    const h = createHarness();
    h.connection.start();
    const p0 = h.port();
    await h.advance(75);
    p0.emit(ACK);
    p0.closeFromHost();
    expect(h.statuses.at(-1)).toMatchObject({ connection: 'disconnected', domain: null, reason: null });

    await h.advance(1_000);
    expect(h.ports).toHaveLength(2);
    const p1 = h.port();
    expect(p1.hello).toEqual(makeHello(VERSION));

    // The new connection restarts seq at 1 and resends the same snapshot.
    await h.advance(75);
    expect(p1.observations).toHaveLength(1);
    expect(p1.observations[0]).toMatchObject({ seq: 1, ...DOMAIN });
    p1.emit(ACK);
    expect(h.statuses.at(-1)).toMatchObject({ connection: 'connected', domain: 'example.com' });

    // No heartbeat leaks onto the dead first port.
    expect(p0.observations).toHaveLength(1);
  });

  it('treats a synchronous connectNative failure as disconnected and backs off 1 s, 2 s, 5 s', async () => {
    const h = createHarness({ throwConnects: 3 });
    h.connection.start();
    expect(h.ports).toHaveLength(0);
    expect(h.statuses).toEqual([expect.objectContaining({ connection: 'disconnected' })]);
    expect(h.connectTimes).toEqual([START_TIME]);

    await h.advance(1_000);
    expect(h.connectTimes).toEqual([START_TIME, START_TIME + 1_000]);
    await h.advance(2_000);
    expect(h.connectTimes).toEqual([START_TIME, START_TIME + 1_000, START_TIME + 3_000]);
    await h.advance(5_000);
    expect(h.connectTimes).toEqual([START_TIME, START_TIME + 1_000, START_TIME + 3_000, START_TIME + 8_000]);
    expect(h.ports).toHaveLength(1);
    expect(h.port().hello).toEqual(makeHello(VERSION));
    // Disconnected status was only written once.
    expect(h.statuses).toHaveLength(1);
  });

  it('treats status host_error as disconnected (not app_not_running) and retries after disconnect', async () => {
    const h = createHarness();
    h.connection.start();
    const p0 = h.port();
    await h.advance(75);
    p0.emit(HOST_ERROR);
    expect(h.statuses.at(-1)).toMatchObject({ connection: 'disconnected', domain: null, reason: null });
    p0.closeFromHost();
    expect(h.statuses.at(-1)).toMatchObject({ connection: 'disconnected' });
    expect(h.statuses.filter((s) => s.connection === 'app_not_running')).toHaveLength(0);

    await h.advance(1_000);
    expect(h.ports).toHaveLength(2);
    expect(h.port().hello).toEqual(makeHello(VERSION));
  });

  it('stops sending after app_not_running, even if a debounce was already pending', async () => {
    const h = createHarness();
    h.connection.start();
    const p0 = h.port();
    p0.emit(APP_NOT_RUNNING);
    await h.advance(500);
    expect(p0.observations).toHaveLength(0);
    // No heartbeat on the dead port either.
    await h.advance(20_000);
    expect(p0.observations).toHaveLength(0);
  });
});

describe('rate limiting', () => {
  it('caps observation frames at 10 in any rolling second and delivers the freshest snapshot afterwards', async () => {
    const h = createHarness();
    h.connection.start();
    const port = h.port();
    port.emit(ACK);
    const base = h.observationCalls;

    // Drive a new snapshot every 75 ms: the first 10 fit, the 11th is deferred.
    for (let i = 0; i < 10; i += 1) {
      h.setContent({ domain: `s${i}.com`, reason: null, audible: false, focused: true });
      h.connection.notifyChange();
      await h.advance(75);
    }
    expect(port.observations).toHaveLength(10);
    expect(h.observationCalls).toBe(base + 10);

    // 11th change at t = 825 ms is rate-capped (window still holds 10 sends).
    h.setContent({ domain: 's10.com', reason: null, audible: false, focused: true });
    h.connection.notifyChange();
    await h.advance(75);
    expect(port.observations).toHaveLength(10);

    // A newer change while capped only schedules the pending recompute; no extra frame.
    h.setContent({ domain: 's11.com', reason: null, audible: false, focused: true });
    h.connection.notifyChange();
    await h.advance(75);
    expect(port.observations).toHaveLength(10);

    // The oldest send (t = 75) leaves the window at t = 1076; the deferred flush
    // recomputes and sends the *latest* snapshot.
    await h.advance(175); // t = 1075: still capped
    expect(port.observations).toHaveLength(10);
    await h.advance(1); // t = 1076: slot free
    expect(port.observations).toHaveLength(11);
    const last = port.observations[10]!;
    expect(last).toMatchObject({ seq: 11, domain: 's11.com', ts_ms: START_TIME + 1_076 });

    // Contract check: no 1-second window contains more than 10 frames.
    const times = port.observations.map((obs) => obs.ts_ms);
    for (const start of times) {
      const inWindow = times.filter((time) => time >= start && time < start + 1_000).length;
      expect(inWindow).toBeLessThanOrEqual(MAX_FRAMES_PER_SECOND);
    }
  });
});

describe('lifecycle', () => {
  it('stop() disconnects the port, clears timers and prevents further reconnects', async () => {
    const h = createHarness();
    h.connection.start();
    const port = h.port();
    await h.advance(75);
    port.emit(ACK);

    h.setContent({ domain: 'example.org', reason: null, audible: false, focused: true });
    h.connection.notifyChange(); // pending debounce
    h.connection.stop();
    expect(port.disconnectedByExtension).toBe(true);
    const postedAtStop = port.posted.length;

    await h.advance(60_000);
    expect(h.ports).toHaveLength(1);
    expect(port.posted).toHaveLength(postedAtStop);
    expect(h.statuses.at(-1)).toMatchObject({ connection: 'connected', domain: 'example.com' });
  });

  it('a late disconnect callback from a replaced port is ignored', async () => {
    const h = createHarness();
    h.connection.start();
    const p0 = h.port();
    p0.closeFromHost();
    // First failure (never acked): retry after 1 s opens p1.
    await h.advance(1_000);
    expect(h.ports).toHaveLength(2);
    const p1 = h.port();

    // A stale callback from p0 must not be treated as p1 failing: p1 stays the
    // current port and no extra reconnect timer is armed.
    p0.closeFromHost();
    await h.advance(1_000);
    expect(h.ports).toHaveLength(2);
    expect(h.statuses.at(-1)).toMatchObject({ connection: 'disconnected' });

    // p1 itself failing (still never acked) advances the backoff to 2 s.
    p1.closeFromHost();
    await h.advance(1_999);
    expect(h.ports).toHaveLength(2);
    await h.advance(1);
    expect(h.ports).toHaveLength(3);
  });

  it('start() is idempotent while running', () => {
    const h = createHarness();
    h.connection.start();
    h.connection.start();
    expect(h.ports).toHaveLength(1);
    expect(h.hosts).toEqual(['com.stillontask.host']);
  });
});
