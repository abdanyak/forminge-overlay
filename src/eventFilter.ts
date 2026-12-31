import type { Language, PipLogConfig } from './types';

export const EVENT_FILTER_KINDS = [
  { id: 'like', labelId: 'Like', labelEn: 'Like' },
  { id: 'follow', labelId: 'Follow', labelEn: 'Follow' },
  { id: 'gift', labelId: 'Gift', labelEn: 'Gift' },
  { id: 'share', labelId: 'Share', labelEn: 'Share' },
  { id: 'join', labelId: 'Join', labelEn: 'Join' },
  { id: 'chat', labelId: 'Chat', labelEn: 'Chat' },
  { id: 'music', labelId: 'Musik', labelEn: 'Music' },
] as const;

export type EventFilterMode = 'all' | 'include' | 'exclude';

const VALID_SET = new Set<string>(EVENT_FILTER_KINDS.map((k) => k.id));

export function resolvePipFilterState(pip?: Partial<PipLogConfig>): {
  mode: EventFilterMode;
  kinds: string[];
} {
  const rawKinds = Array.isArray(pip?.filter_kinds) ? pip!.filter_kinds : [];
  const kinds: string[] = [];
  for (const rk of rawKinds) {
    const norm = String(rk || '').trim().toLowerCase();
    if (VALID_SET.has(norm) && !kinds.includes(norm)) {
      kinds.push(norm);
    }
  }
  const rawMode = String(pip?.filter_mode || 'all').trim().toLowerCase();
  if (rawMode === 'include' || rawMode === 'exclude') {
    return { mode: rawMode, kinds };
  }
  const legacy = String(pip?.filter || 'all').trim().toLowerCase();
  if (VALID_SET.has(legacy)) {
    return { mode: 'include', kinds: [legacy] };
  }
  return { mode: 'all', kinds: [] };
}

export function eventMatchesPipFilter(kind: string, pip?: Partial<PipLogConfig>): boolean {
  const { mode, kinds } = resolvePipFilterState(pip);
  const k = String(kind || '').trim().toLowerCase();
  if (mode === 'include') {
    return kinds.length === 0 || kinds.includes(k);
  }
  if (mode === 'exclude') {
    return !kinds.includes(k);
  }
  return true;
}

export function buildModePatch(pip: Partial<PipLogConfig> | undefined, nextMode: EventFilterMode): Partial<PipLogConfig> {
  if (nextMode === 'all') {
    return { filter: 'all', filter_mode: 'all', filter_kinds: [] };
  }
  const cur = resolvePipFilterState(pip);
  return { filter: 'all', filter_mode: nextMode, filter_kinds: cur.kinds };
}

export function buildToggleKindPatch(pip: Partial<PipLogConfig> | undefined, kind: string): Partial<PipLogConfig> {
  const k = kind.toLowerCase();
  const cur = resolvePipFilterState(pip);
  if (cur.mode === 'all') {
    return { filter: 'all', filter_mode: 'include', filter_kinds: [k] };
  }
  const has = cur.kinds.includes(k);
  const nextKinds = has ? cur.kinds.filter((x) => x !== k) : [...cur.kinds, k];
  if (nextKinds.length === 0) {
    return { filter: 'all', filter_mode: 'all', filter_kinds: [] };
  }
  return { filter: 'all', filter_mode: cur.mode, filter_kinds: nextKinds };
}

export function formatPipFilterSummary(pip: Partial<PipLogConfig> | undefined, lang: Language): string {
  const { mode, kinds } = resolvePipFilterState(pip);
  const names = kinds.map((id) => {
    const found = EVENT_FILTER_KINDS.find((x) => x.id === id);
    return found ? (lang === 'en' ? found.labelEn : found.labelId) : id;
  });
  if (mode === 'include' && names.length > 0) {
    return lang === 'en' ? `Showing only: ${names.join(', ')}` : `Hanya tampil: ${names.join(', ')}`;
  }
  if (mode === 'include') {
    return lang === 'en' ? 'Pick categories to show (all shown for now)' : 'Pilih kategori untuk ditampilkan (sementara semua)';
  }
  if (mode === 'exclude' && names.length > 0) {
    return lang === 'en' ? `All except: ${names.join(', ')}` : `Semua kecuali: ${names.join(', ')}`;
  }
  if (mode === 'exclude') {
    return lang === 'en' ? 'Pick categories to exclude (all shown for now)' : 'Pilih kategori untuk dikecualikan (sementara semua)';
  }
  return lang === 'en' ? 'Showing all events' : 'Menampilkan semua event';
}

export function formatPipFilterBadge(pip: Partial<PipLogConfig> | undefined): string {
  const { mode, kinds } = resolvePipFilterState(pip);
  if (mode === 'include' && kinds.length > 0) {
    return kinds.map((k) => `+${k.toUpperCase()}`).join(' ');
  }
  if (mode === 'exclude' && kinds.length > 0) {
    return kinds.map((k) => `-${k.toUpperCase()}`).join(' ');
  }
  return 'ALL';
}
