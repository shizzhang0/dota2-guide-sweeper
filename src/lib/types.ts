/** 与 src-tauri/src/guide.rs 的 Guide 对应 */
export interface Guide {
  id: number
  title: string
  /** SteamID64，字符串 */
  owner: string
  /** 作者昵称；Steam 没返回时为 null */
  ownerName: string | null
  tags: string[]
  hero: string | null
  /** Steam 语言代码，如 english / russian / schinese */
  language: string | null
  /** 版本号，如 "7.42a" */
  patch: string | null
  /** core / support / offlane / roamer / jungle，认不出的是原文 */
  role: string | null
  timeCreated: number
  timeUpdated: number
  timeSubscribed: number
  upvotes: number
  downvotes: number
}

/** 与 src-tauri/src/protocol.rs 的 Account 对应 */
export interface Account {
  /** SteamID64，字符串 */
  steamId: string
  name: string
}

/** 与 src-tauri/src/cache.rs 的 CacheFile 对应 */
export interface CacheFile {
  /** Unix 秒 */
  fetchedAt: number
  /** 列表所属账号；旧版缓存为 null */
  account: Account | null
  guides: Guide[]
}

export type Stage = 'details' | 'names' | 'unsubscribe' | 'subscribe'

export interface Progress {
  stage: Stage
  done: number
  total: number
}

/** 与 src-tauri/src/protocol.rs 的 ItemResult 对应 */
export interface ItemResult {
  id: number
  ok: boolean
  error: string | null
}

/** 与 src-tauri/src/backup.rs 的 BackupInfo 对应 */
export interface BackupInfo {
  name: string
  /** Unix 秒 */
  createdAt: number
  count: number
  account: Account | null
}

export interface BackupFile {
  version: number
  createdAt: number
  account: Account | null
  guides: Guide[]
}

/** 与 src-tauri/src/lib.rs 的 BatchOutcome 对应 */
export interface BatchOutcome {
  results: ItemResult[]
  /** 取消订阅前写的备份；重新订阅时为 null */
  backup: BackupInfo | null
  cache: CacheFile
  refreshError: string | null
  /** 中途停止的原因（Steam 断开、连续失败） */
  aborted: string | null
}
