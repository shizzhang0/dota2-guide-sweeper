import { invoke, isTauri } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'
import { guideUrl } from './format'
import type { Account, BatchOutcome, CacheFile, Guide, Progress } from './types'

/**
 * 在浏览器里直接打开 Vite 开发服务器时（没有 Tauri 后端），
 * 用假数据代替，方便单独调界面。
 */
const useMock = !isTauri()
const mock = () => import('./mock')

/**
 * 后端要界面按类型处理的错误（见 protocol.rs 的 ErrorCode）：
 * steamUnavailable 连不上 Steam；steamSignedOut 连上了但没登录 / 离线模式
 */
export type ErrorCode = 'steamUnavailable' | 'steamSignedOut'

/** 后端命令的错误是 { message, code? }，少数命令是纯文字；浏览器假数据抛的是 Error */
export function errorText(e: unknown): string {
  if (typeof e === 'string') return e
  if (e && typeof e === 'object' && 'message' in e) return String(e.message)
  return String(e)
}

export function errorCode(e: unknown): ErrorCode | null {
  if (e && typeof e === 'object' && 'code' in e && typeof e.code === 'string') return e.code as ErrorCode
  return null
}

/** Steam 还没准备好（连不上、没登录）：这种错误等一等、登录好就能继续 */
export function steamNotReady(e: unknown): boolean {
  const code = errorCode(e)
  return code === 'steamUnavailable' || code === 'steamSignedOut'
}

/** 调用一个会启动 Steam 子进程的命令，期间把进度转给 onProgress */
async function withProgress<T>(onProgress: (p: Progress) => void, run: () => Promise<T>): Promise<T> {
  const unlisten = await listen<Progress>('worker-progress', (e) => onProgress(e.payload))
  try {
    return await run()
  } finally {
    unlisten()
  }
}

export async function loadCache(): Promise<CacheFile | null> {
  if (useMock) return (await mock()).mockCache()
  return invoke<CacheFile | null>('load_cache')
}

export async function refreshList(onProgress: (p: Progress) => void): Promise<CacheFile> {
  if (useMock) return (await mock()).mockRefresh(onProgress)
  return withProgress(onProgress, () => invoke<CacheFile>('refresh_list'))
}

/** 批量取消订阅：做完后后端按本地订阅列表核对每一条，再从列表里去掉取消掉的 */
export async function unsubscribe(ids: number[], onProgress: (p: Progress) => void): Promise<BatchOutcome> {
  if (useMock) return (await mock()).mockBatch(ids, false, onProgress)
  return withProgress(onProgress, () => invoke<BatchOutcome>('unsubscribe', { ids }))
}

/**
 * 重新订阅（撤销）。传整条指南数据：订阅回来后后端直接把它们加回列表，不用再向 Steam 查详情。
 * account 是这些指南原来所属账号的 SteamID64，和当前登录的不一致时后端会拒绝执行。
 */
export async function resubscribe(
  guides: Guide[],
  account: string | null,
  onProgress: (p: Progress) => void,
): Promise<BatchOutcome> {
  if (useMock) return (await mock()).mockBatch(guides.map((g) => g.id), true, onProgress)
  return withProgress(onProgress, () => invoke<BatchOutcome>('resubscribe', { guides, account }))
}

export async function isDotaRunning(): Promise<boolean> {
  if (useMock) return false
  return invoke<boolean>('is_dota_running')
}

/** Steam 客户端进程是否在运行（只看进程，不代表已登录） */
export async function isSteamRunning(): Promise<boolean> {
  if (useMock) return (await mock()).mockSteamRunning()
  return invoke<boolean>('is_steam_running')
}

/** 启动 Steam（进托盘，需要登录时 Steam 会自己弹登录窗口） */
export async function launchSteam(): Promise<void> {
  if (useMock) return (await mock()).mockLaunchSteam()
  return invoke('launch_steam')
}

/** Steam 已登录时返回账号，否则抛出原因 */
export async function steamReady(): Promise<Account> {
  if (useMock) return (await mock()).mockSteamReady()
  return invoke<Account>('steam_ready')
}

/** 退出程序 */
export async function quitApp(): Promise<void> {
  if (useMock) return (await mock()).mockQuit()
  return invoke('quit_app')
}

/** 用系统默认浏览器打开指南的创意工坊页面 */
export async function openGuide(id: number): Promise<void> {
  if (useMock) {
    window.open(guideUrl(id), '_blank')
    return
  }
  const { openUrl } = await import('@tauri-apps/plugin-opener')
  await openUrl(guideUrl(id))
}

/** 告诉后端界面用哪种语言，后端的提示文字（报错等）跟着切换 */
export async function setBackendLanguage(lang: 'zh' | 'en'): Promise<void> {
  if (useMock) return
  return invoke('set_language', { lang })
}
