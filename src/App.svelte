<script lang="ts">
  import { onMount } from 'svelte'
  import GuideTable from './lib/GuideTable.svelte'
  import { loadCache, refreshList } from './lib/api'
  import { formatAgo } from './lib/format'
  import type { CacheFile, Progress } from './lib/types'

  let cache = $state<CacheFile | null>(null)
  let loading = $state(true)
  let refreshing = $state(false)
  let progress = $state<Progress | null>(null)
  let error = $state<string | null>(null)
  // 让“x 分钟前”定时刷新
  let now = $state(Date.now() / 1000)

  onMount(() => {
    loadCache()
      .then((c) => (cache = c))
      .catch((e) => (error = String(e)))
      .finally(() => (loading = false))
    const timer = setInterval(() => (now = Date.now() / 1000), 30_000)
    return () => clearInterval(timer)
  })

  async function refresh() {
    refreshing = true
    error = null
    progress = null
    try {
      cache = await refreshList((p) => (progress = p))
    } catch (e) {
      error = String(e)
    } finally {
      refreshing = false
      progress = null
    }
  }

  const percent = $derived(progress && progress.total > 0 ? (progress.done / progress.total) * 100 : 0)
</script>

<main>
  <header>
    <button class="primary" type="button" onclick={refresh} disabled={refreshing}>
      {refreshing ? '正在刷新…' : '刷新列表'}
    </button>
    <div class="status">
      {#if cache}
        上次刷新：{formatAgo(cache.fetchedAt, now)} · 共 <strong>{cache.guides.length}</strong> 条
      {:else if !loading}
        还没有数据，点“刷新列表”从 Steam 拉取订阅
      {/if}
    </div>
  </header>

  {#if refreshing}
    <div class="notice" role="status">
      <div>正在通过 Steam 获取订阅{progress ? `（${progress.done} / ${progress.total}）` : '…'}，完成前请勿启动 Dota 2</div>
      <div class="bar"><div class="bar-fill" style:width="{percent}%"></div></div>
    </div>
  {/if}

  {#if error}
    <div class="error" role="alert">
      <span>{error}</span>
      <button type="button" class="link" onclick={() => (error = null)}>关闭</button>
    </div>
  {/if}

  {#if cache && cache.guides.length > 0}
    <GuideTable guides={cache.guides} />
  {:else if cache}
    <div class="empty">没有订阅任何指南</div>
  {:else if loading}
    <div class="empty">正在读取缓存…</div>
  {:else}
    <div class="empty">
      <p>工具只在刷新和执行操作时短暂连接 Steam，其余时间不影响启动 Dota 2。</p>
      <p>请先确认 Steam 客户端已登录。</p>
    </div>
  {/if}
</main>

<style>
  main {
    display: flex;
    flex-direction: column;
    height: 100vh;
  }
  header {
    display: flex;
    align-items: center;
    gap: 16px;
    padding: 12px 16px;
    border-bottom: 1px solid var(--border);
    background: var(--surface);
  }
  .status { color: var(--text-muted); }
  .status strong { color: var(--text); }
  .notice, .error {
    margin: 12px 16px 0;
    padding: 10px 12px;
    border-radius: 6px;
  }
  .notice {
    background: var(--info-bg);
    color: var(--info-text);
  }
  .bar {
    margin-top: 8px;
    height: 4px;
    border-radius: 2px;
    background: var(--border);
    overflow: hidden;
  }
  .bar-fill {
    height: 100%;
    background: var(--accent);
    transition: width 0.2s;
  }
  .error {
    display: flex;
    justify-content: space-between;
    gap: 12px;
    background: var(--danger-bg);
    color: var(--danger-text);
  }
  .empty {
    flex: 1;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 4px;
    color: var(--text-muted);
  }
  .empty p { margin: 0; }
</style>
