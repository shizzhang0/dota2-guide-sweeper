import { lang, t } from './i18n.svelte'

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

/** 英文界面里中文的标签写成代码 */
const LANGUAGE_LABELS_EN: Record<string, string> = { schinese: 'ZH', tchinese: 'ZH-TW' }

export function languageLabel(code: string | null): string {
  if (!code) return '—'
  return (lang() === 'en' ? LANGUAGE_LABELS_EN[code] : undefined) ?? LANGUAGE_LABELS[code] ?? code
}

const ROLES = ['core', 'support', 'offlane', 'roamer', 'jungle'] as const

/** 位置代码 → 当前语言；认不出的原文照样显示 */
export function roleLabel(role: string | null): string {
  if (!role) return '—'
  return (ROLES as readonly string[]).includes(role) ? t(`role.${role as (typeof ROLES)[number]}`) : role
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

/** 英文的单复数：plural(1, 'day') → "1 day"，plural(3, 'day') → "3 days" */
const plural = (n: number, unit: string) => `${n} ${unit}${n === 1 ? '' : 's'}`

/** 预计耗时（秒）→ “约 2 分钟”。向上取整，宁可估长一点 */
export function formatDuration(sec: number): string {
  const en = lang() === 'en'
  if (sec < 60) {
    const s = Math.max(5, Math.ceil(sec / 5) * 5)
    return en ? `about ${s} seconds` : `约 ${s} 秒`
  }
  const m = Math.ceil(sec / 60)
  return en ? `about ${plural(m, 'minute')}` : `约 ${m} 分钟`
}

/** Unix 秒 → “3 分钟前” */
export function formatAgo(unix: number, now = Date.now() / 1000): string {
  const en = lang() === 'en'
  const s = Math.max(0, Math.floor(now - unix))
  if (s < 60) return en ? 'just now' : '刚刚'
  if (s < 3600) return en ? `${Math.floor(s / 60)} min ago` : `${Math.floor(s / 60)} 分钟前`
  if (s < 86400) return en ? `${plural(Math.floor(s / 3600), 'hour')} ago` : `${Math.floor(s / 3600)} 小时前`
  return en ? `${plural(Math.floor(s / 86400), 'day')} ago` : `${Math.floor(s / 86400)} 天前`
}

/** 距今多久，粗到月：“今天”“12 天前”“4 个月前”“1 年 4 个月前” */
export function formatAge(unix: number, now = Date.now() / 1000): string {
  if (!unix) return '—'
  const en = lang() === 'en'
  const days = Math.max(0, Math.floor((now - unix) / 86400))
  if (days < 1) return en ? 'today' : '今天'
  if (days < 30) return en ? `${plural(days, 'day')} ago` : `${days} 天前`
  const months = Math.floor(days / (365 / 12))
  if (months < 12) return en ? `${plural(months, 'month')} ago` : `${months} 个月前`
  const y = Math.floor(months / 12)
  const m = months % 12
  if (en) return m ? `${y} yr ${m} mo ago` : `${plural(y, 'year')} ago`
  return m ? `${y} 年 ${m} 个月前` : `${y} 年前`
}

/** 指南标题；Steam 查不到详情的（已删除、被封）标题为空，显示成“无法获取详情” */
export function guideTitle(g: { id: number; title: string }): string {
  return g.title || t('table.unavailable', { id: g.id })
}
