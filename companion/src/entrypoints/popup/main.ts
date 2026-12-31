import { browser } from 'wxt/browser';
import { STORAGE_KEYS } from '../../companion/browser';
import { parseCompanionStatus, statusDetail, statusLabel, type CompanionStatus } from '../../companion/status';
import './style.css';

function byId<T extends HTMLElement>(id: string): T {
  const element = document.getElementById(id);
  if (!element) throw new Error(`missing popup element #${id}`);
  return element as T;
}

const pill = byId<HTMLSpanElement>('pill');
const pillLabel = byId<HTMLSpanElement>('pill-label');
const domainEl = byId<HTMLSpanElement>('domain');
const detailEl = byId<HTMLParagraphElement>('detail');

function pillClass(connection: CompanionStatus['connection']): string {
  switch (connection) {
    case 'connected':
      return 'pill pill--connected';
    case 'app_not_running':
      return 'pill pill--offline';
    case 'disconnected':
      return 'pill pill--waiting';
  }
}

function render(raw: unknown): void {
  const status = parseCompanionStatus(raw);
  pill.className = pillClass(status.connection);
  pillLabel.textContent = statusLabel(status.connection);
  domainEl.textContent = status.connection === 'connected' && status.domain ? status.domain : '—';
  domainEl.title = domainEl.textContent;
  detailEl.textContent = statusDetail(status);
}

async function init(): Promise<void> {
  try {
    const stored = await browser.storage.local.get(STORAGE_KEYS.status);
    render(stored[STORAGE_KEYS.status]);
  } catch {
    render(undefined);
  }

  // Live updates while the popup is open; the background worker owns the state.
  browser.storage.onChanged.addListener((changes, areaName) => {
    if (areaName === 'local' && STORAGE_KEYS.status in changes) {
      render(changes[STORAGE_KEYS.status]?.newValue);
    }
  });
}

void init();
