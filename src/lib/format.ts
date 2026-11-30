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

const LANGUAGE_NAMES: Record<string, string> = {
  english: '英语',
  russian: '俄语',
  schinese: '简体中文',
  tchinese: '繁体中文',
  ukrainian: '乌克兰语',
  brazilian: '巴西葡语',
  portuguese: '葡萄牙语',
  spanish: '西班牙语',
  latam: '拉美西语',
  german: '德语',
  french: '法语',
  polish: '波兰语',
  koreana: '韩语',
  japanese: '日语',
  turkish: '土耳其语',
  thai: '泰语',
  vietnamese: '越南语',
}

/** 语言代码 → 中文全称（筛选里用；表格里用更短的 languageLabel） */
export function languageName(code: string | null): string {
  if (!code) return '—'
  return LANGUAGE_NAMES[code] ?? code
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

/** Unix 秒 → 2026-11-28 14:05 */
export function formatDateTime(unix: number): string {
  const d = new Date(unix * 1000)
  const pad = (n: number) => String(n).padStart(2, '0')
  return `${formatDate(unix)} ${pad(d.getHours())}:${pad(d.getMinutes())}`
}

/** 预计耗时（秒）→ “约 2 分钟”。向上取整，宁可估长一点 */
export function formatDuration(sec: number): string {
  if (sec < 60) return `约 ${Math.max(5, Math.ceil(sec / 5) * 5)} 秒`
  return `约 ${Math.ceil(sec / 60)} 分钟`
}

/** Unix 秒 → “3 分钟前” */
export function formatAgo(unix: number, now = Date.now() / 1000): string {
  const s = Math.max(0, Math.floor(now - unix))
  if (s < 60) return '刚刚'
  if (s < 3600) return `${Math.floor(s / 60)} 分钟前`
  if (s < 86400) return `${Math.floor(s / 3600)} 小时前`
  return `${Math.floor(s / 86400)} 天前`
}

/** 距今多久，粗到月：“今天”“12 天前”“4 个月前”“1 年 4 个月前” */
export function formatAge(unix: number, now = Date.now() / 1000): string {
  if (!unix) return '—'
  const days = Math.max(0, Math.floor((now - unix) / 86400))
  if (days < 1) return '今天'
  if (days < 30) return `${days} 天前`
  const months = Math.floor(days / (365 / 12))
  if (months < 12) return `${months} 个月前`
  const y = Math.floor(months / 12)
  const m = months % 12
  return m ? `${y} 年 ${m} 个月前` : `${y} 年前`
}
