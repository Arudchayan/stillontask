/**
 * Native-port lifecycle for the companion.
 *
 * One long-lived `connectNative` port is maintained per service-worker
 * lifetime. Behaviour:
 * - sends `hello` first on every connection, then coalesced (75 ms) full
 *   observation snapshots; `seq` starts at 1 per connection;
 * - drops observations identical to the last sent one (canonical JSON of
 *   domain/reason/audible/focused); heartbeats (15 s) resend regardless;
 * - caps observation frames at 10 per rolling second (excess is deferred and
 *   the freshest snapshot wins);
 * - on `status: app_not_running` / `status: host_error` / disconnect: updates
 *   status and reconnects with capped backoff 1 s -> 2 s -> 5 s -> 15 s;
 * - never logs or throws: all browser APIs and timers are injected/guarded so
 *   the state machine is unit-testable with fake timers.
 */
import {
  DEBOUNCE_MS,
  HEARTBEAT_MS,
  HOST_NAME,
  MAX_FRAMES_PER_SECOND,
  MAX_FRAME_BYTES,
  RECONNECT_BACKOFF_MS,
  canonicalContent,
  frameByteLength,
  isValidObservationContent,
  makeHello,
  makeObservation,
  parseHostReply,
  type ObservationContent,
  type Reason,
} from './protocol';
import type { CompanionStatus, ConnectionState } from './status';

/** Minimal structural view of a `runtime.Port` returned by `connectNative`. */
export interface NativePortLike {
  postMessage(message: unknown): void;
  disconnect(): void;
  onMessage: { addListener(listener: (message: unknown) => void): void };
  onDisconnect: { addListener(listener: () => void): void };
}

export interface CompanionConnectionDeps {
  connectNative: (hostName: string) => NativePortLike;
  /** Current full observation snapshot (already filtered). */
  getObservation: () => Promise<ObservationContent> | ObservationContent;
  /** Called whenever the persisted-facing status changes. */
  onStatus: (status: CompanionStatus) => void | Promise<void>;
  version: string;
  hostName?: string;
  now?: () => number;
}

export class CompanionConnection {
  private port: NativePortLike | null = null;
  private running = false;
  /** hello_ack received on the current port. */
  private connected = false;
  /** Host reported app_not_running / host_error on the current port. */
  private unavailable = false;
  /** Last status frame from the host on this connection was app_not_running. */
  private sawAppNotRunning = false;
  private retryAttempt = 0;
  private seq = 0;
  private lastContentKey: string | null = null;
  private lastSent: ObservationContent | null = null;
  private hostVersion: string | null = null;
  private reconnectTimer: ReturnType<typeof setTimeout> | null = null;
  private debounceTimer: ReturnType<typeof setTimeout> | null = null;
  private heartbeatTimer: ReturnType<typeof setTimeout> | null = null;
  private rateTimer: ReturnType<typeof setTimeout> | null = null;
  private sendTimes: number[] = [];
  private pendingForce = false;
  private flushInFlight = false;
  private flushQueued = false;
  private queuedForce = false;
  private lastStatusKey = '';

  constructor(private readonly deps: CompanionConnectionDeps) {}

  /** Starts the connection loop. Idempotent while running. */
  start(): void {
    if (this.running) return;
    this.running = true;
    this.connect();
  }

  /** Stops timers and closes the native port. Does not emit a status change. */
  stop(): void {
    this.running = false;
    this.clearDebounce();
    this.clearHeartbeat();
    this.clearRateTimer();
    if (this.reconnectTimer !== null) {
      clearTimeout(this.reconnectTimer);
      this.reconnectTimer = null;
    }
    this.flushQueued = false;
    this.queuedForce = false;
    this.pendingForce = false;
    const port = this.port;
    this.port = null;
    this.connected = false;
    if (port) {
      try {
        port.disconnect();
      } catch {
        // Port already gone.
      }
    }
  }

  /** Browser state may have changed: coalesce a recompute over 75 ms. */
  notifyChange(): void {
    if (!this.running) return;
    if (this.debounceTimer !== null) clearTimeout(this.debounceTimer);
    this.debounceTimer = setTimeout(() => {
      this.debounceTimer = null;
      this.requestFlush(false);
    }, DEBOUNCE_MS);
  }

  // ---------------------------------------------------------------- internals

  private now(): number {
    return this.deps.now ? this.deps.now() : Date.now();
  }

  private connect(): void {
    if (!this.running || this.port) return;
    this.reconnectTimer = null;
    this.clearDebounce();
    this.clearRateTimer();
    this.sawAppNotRunning = false;
    this.connected = false;
    this.unavailable = false;
    this.seq = 0;
    this.lastContentKey = null;
    this.lastSent = null;
    this.hostVersion = null;
    this.sendTimes = [];
    this.pendingForce = false;

    let port: NativePortLike;
    try {
      port = this.deps.connectNative(this.deps.hostName ?? HOST_NAME);
    } catch {
      // Host missing / forbidden: retry with backoff like any other disconnect.
      this.handleDisconnect(null);
      return;
    }
    this.port = port;
    port.onMessage.addListener((message: unknown) => {
      if (this.port === port) this.handleMessage(message);
    });
    port.onDisconnect.addListener(() => {
      if (this.port === port) this.handleDisconnect(port);
    });

    try {
      // Hello is always the first frame of a connection.
      port.postMessage(makeHello(this.deps.version));
    } catch {
      this.handleDisconnect(port);
      return;
    }

    this.scheduleHeartbeat();
    // First observation goes through the same coalesced pipeline.
    this.notifyChange();
  }

  private handleMessage(message: unknown): void {
    const reply = parseHostReply(message);
    if (!reply) return; // Unknown or malformed frames are ignored.

    if (reply.kind === 'status') {
      if (reply.code === 'app_not_running') {
        this.sawAppNotRunning = true;
        this.markUnavailable('app_not_running');
      } else {
        this.sawAppNotRunning = false;
        this.markUnavailable('disconnected');
      }
      return;
    }

    // hello_ack: the tray answered through the pipe.
    this.connected = true;
    this.unavailable = false;
    this.sawAppNotRunning = false;
    this.retryAttempt = 0;
    this.hostVersion = reply.host_version;
    this.emitStatus('connected', this.lastSent?.domain ?? null, this.lastSent?.reason ?? null);
  }

  /**
   * Host or pipe is unusable on this port: stop sending until it disconnects.
   * The disconnect handler performs the status update and schedules a retry.
   */
  private markUnavailable(state: ConnectionState): void {
    this.connected = false;
    this.unavailable = true;
    this.clearHeartbeat();
    this.clearRateTimer();
    this.pendingForce = false;
    this.sendTimes = [];
    this.lastContentKey = null;
    this.lastSent = null;
    this.hostVersion = null;
    this.emitStatus(state, null, null);
  }

  private handleDisconnect(port: NativePortLike | null): void {
    if (port !== null && this.port !== port) return; // Stale callback.
    this.port = null;
    this.connected = false;
    this.clearHeartbeat();
    this.clearDebounce();
    this.clearRateTimer();
    this.pendingForce = false;
    this.flushQueued = false;
    this.queuedForce = false;
    this.sendTimes = [];
    this.lastContentKey = null;
    this.lastSent = null;
    this.hostVersion = null;

    // "App not running" wins over the generic "disconnected" state when the
    // host reported it right before exiting.
    const state: ConnectionState = this.sawAppNotRunning ? 'app_not_running' : 'disconnected';
    this.emitStatus(state, null, null);
    this.scheduleReconnect();
  }

  private scheduleReconnect(): void {
    if (!this.running) return;
    const delay = RECONNECT_BACKOFF_MS[Math.min(this.retryAttempt, RECONNECT_BACKOFF_MS.length - 1)] ?? 15_000;
    this.retryAttempt += 1;
    if (this.reconnectTimer !== null) clearTimeout(this.reconnectTimer);
    this.reconnectTimer = setTimeout(() => {
      this.reconnectTimer = null;
      this.connect();
    }, delay);
  }

  private scheduleHeartbeat(): void {
    this.clearHeartbeat();
    this.heartbeatTimer = setTimeout(() => {
      this.heartbeatTimer = null;
      if (!this.running || !this.port) return;
      this.requestFlush(true);
      this.scheduleHeartbeat();
    }, HEARTBEAT_MS);
  }

  /** Serializes flushes; at most one recompute/send runs at a time. */
  private requestFlush(force: boolean): void {
    if (!this.running || !this.port || this.unavailable) return;
    if (this.flushInFlight) {
      this.flushQueued = true;
      this.queuedForce = this.queuedForce || force;
      return;
    }
    this.flushInFlight = true;
    void this.runFlush(force);
  }

  private async runFlush(force: boolean): Promise<void> {
    try {
      await this.flushOnce(force);
    } catch {
      // Defensive: flushOnce already guards every browser call.
    } finally {
      this.flushInFlight = false;
      if (this.flushQueued) {
        const queuedForce = this.queuedForce;
        this.flushQueued = false;
        this.queuedForce = false;
        this.requestFlush(queuedForce);
      }
    }
  }

  private async flushOnce(force: boolean): Promise<void> {
    if (!this.running || !this.port || this.unavailable) return;
    const startedAt = this.now();
    this.pruneSendTimes(startedAt);
    if (this.sendTimes.length >= MAX_FRAMES_PER_SECOND) {
      this.deferForRateLimit(force, startedAt);
      return;
    }

    let content: ObservationContent;
    try {
      content = await this.deps.getObservation();
    } catch {
      return; // Transient browser API failure; the next event/heartbeat retries.
    }
    // Re-check after the await: the port may have dropped or been replaced.
    if (!this.running || !this.port || this.unavailable) return;

    const ts = this.now();
    this.pruneSendTimes(ts);
    if (this.sendTimes.length >= MAX_FRAMES_PER_SECOND) {
      this.deferForRateLimit(force, ts);
      return;
    }
    if (!isValidObservationContent(content)) return;

    const key = canonicalContent(content);
    if (!force && key === this.lastContentKey) return;

    const nextSeq = this.seq + 1;
    const observation = makeObservation(content, nextSeq, ts);
    if (frameByteLength(observation) > MAX_FRAME_BYTES) return;

    const port = this.port;
    try {
      port.postMessage(observation);
    } catch {
      return; // The disconnect handler will retry.
    }
    this.seq = nextSeq;
    this.lastContentKey = key;
    this.lastSent = content;
    this.sendTimes.push(ts);
    if (this.connected) {
      this.emitStatus('connected', content.domain, content.reason);
    }
  }

  private pruneSendTimes(now: number): void {
    const cutoff = now - 1000;
    while (this.sendTimes.length > 0 && (this.sendTimes[0] ?? Infinity) <= cutoff) {
      this.sendTimes.shift();
    }
  }

  private deferForRateLimit(force: boolean, now: number): void {
    this.pendingForce = this.pendingForce || force;
    if (this.rateTimer !== null) return;
    const oldest = this.sendTimes[0] ?? now;
    const wait = Math.max(oldest + 1000 - now + 1, 1);
    this.rateTimer = setTimeout(() => {
      this.rateTimer = null;
      const pending = this.pendingForce;
      this.pendingForce = false;
      this.requestFlush(pending);
    }, wait);
  }

  /** Emits only when the status actually changed (no storage write spam). */
  private emitStatus(connection: ConnectionState, domain: string | null, reason: Reason | null): void {
    const key = `${connection}|${domain ?? ''}|${reason ?? ''}|${this.hostVersion ?? ''}`;
    if (key === this.lastStatusKey) return;
    this.lastStatusKey = key;
    const status: CompanionStatus = {
      connection,
      domain,
      reason,
      updatedAt: this.now(),
      ...(this.hostVersion ? { hostVersion: this.hostVersion } : {}),
    };
    try {
      void Promise.resolve(this.deps.onStatus(status)).catch(() => undefined);
    } catch {
      // Status reporting is advisory; never break the connection over it.
    }
  }

  private clearDebounce(): void {
    if (this.debounceTimer !== null) {
      clearTimeout(this.debounceTimer);
      this.debounceTimer = null;
    }
  }

  private clearHeartbeat(): void {
    if (this.heartbeatTimer !== null) {
      clearTimeout(this.heartbeatTimer);
      this.heartbeatTimer = null;
    }
  }

  private clearRateTimer(): void {
    if (this.rateTimer !== null) {
      clearTimeout(this.rateTimer);
      this.rateTimer = null;
    }
  }
}
