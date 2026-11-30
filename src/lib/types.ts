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

/** 与 src-tauri/src/cache.rs 的 CacheFile 对应 */
export interface CacheFile {
  /** Unix 秒 */
  fetchedAt: number
  guides: Guide[]
}

export type Stage = 'details' | 'names'

export interface Progress {
  stage: Stage
  done: number
  total: number
}
