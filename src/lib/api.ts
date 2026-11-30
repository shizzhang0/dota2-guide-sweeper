import { invoke, isTauri } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'
import { guideUrl } from './format'
import type { Account, BackupFile, BackupInfo, BatchOutcome, CacheFile, Progress } from './types'

/**
 * 在浏览器里直接打开 Vite 开发服务器时（没有 Tauri 后端），
 * 用假数据代替，方便单独调界面。
 */
const useMock = !isTauri()
const mock = () => import('./mock')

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

/** 批量取消订阅：后端会先排除白名单、写备份，做完后重新拉列表核对 */
export async function unsubscribe(ids: number[], onProgress: (p: Progress) => void): Promise<BatchOutcome> {
  if (useMock) return (await mock()).mockBatch(ids, false, onProgress)
  return withProgress(onProgress, () => invoke<BatchOutcome>('unsubscribe', { ids }))
}

/**
 * 重新订阅（撤销）。account 是这些指南原来所属账号的 SteamID64，
 * 和当前登录的不一致时后端会拒绝执行。
 */
export async function resubscribe(
  ids: number[],
  account: string | null,
  onProgress: (p: Progress) => void,
): Promise<BatchOutcome> {
  if (useMock) return (await mock()).mockBatch(ids, true, onProgress)
  return withProgress(onProgress, () => invoke<BatchOutcome>('resubscribe', { ids, account }))
}

export async function listBackups(): Promise<BackupInfo[]> {
  if (useMock) return (await mock()).mockListBackups()
  return invoke<BackupInfo[]>('list_backups')
}

export async function loadBackup(name: string): Promise<BackupFile> {
  if (useMock) return (await mock()).mockLoadBackup(name)
  return invoke<BackupFile>('load_backup', { name })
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

export async function loadWhitelist(): Promise<number[]> {
  if (useMock) return (await mock()).mockLoadWhitelist()
  return invoke<number[]>('load_whitelist')
}

export async function saveWhitelist(ids: number[]): Promise<void> {
  if (useMock) return (await mock()).mockSaveWhitelist(ids)
  return invoke('save_whitelist', { ids })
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
