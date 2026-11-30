const LANGUAGE_LABELS: Record<string, string> = {
  english: 'EN',
  russian: 'RU',
  schinese: '简中',
  tchinese: '繁中',
  ukrainian: 'UA',
  brazilian: 'PT-BR',
  portuguese: 'PT',
  spanish: 'ES',
  latam: 'ES-LA',
  german: 'DE',
  french: 'FR',
  polish: 'PL',
  koreana: 'KO',
  japanese: 'JA',
  turkish: 'TR',
  thai: 'TH',
  vietnamese: 'VI',
}

export function languageLabel(code: string | null): string {
  if (!code) return '—'
  return LANGUAGE_LABELS[code] ?? code
}

const ROLE_LABELS: Record<string, string> = {
  core: '核心',
  support: '辅助',
  offlane: '劣单',
  roamer: '游走',
  jungle: '打野',
}

/** 位置代码 → 中文；认不出的原文照样显示 */
export function roleLabel(role: string | null): string {
  if (!role) return '—'
  return ROLE_LABELS[role] ?? role
}

/** 39236 → 39.2k */
export function formatCount(n: number): string {
  if (n < 1000) return String(n)
  if (n < 100_000) return `${(n / 1000).toFixed(1).replace(/\.0$/, '')}k`
  return `${Math.round(n / 1000)}k`
}

export function guideUrl(id: number): string {
  return `https://steamcommunity.com/sharedfiles/filedetails/?id=${id}`
}

/** Unix 秒 → 2026-11-28 */
export function formatDate(unix: number): string {
  if (!unix) return '—'
  const d = new Date(unix * 1000)
  const pad = (n: number) => String(n).padStart(2, '0')
  return `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}`
}

/** Unix 秒 → “3 分钟前” */
export function formatAgo(unix: number, now = Date.now() / 1000): string {
  const s = Math.max(0, Math.floor(now - unix))
  if (s < 60) return '刚刚'
  if (s < 3600) return `${Math.floor(s / 60)} 分钟前`
  if (s < 86400) return `${Math.floor(s / 3600)} 小时前`
  return `${Math.floor(s / 86400)} 天前`
}
