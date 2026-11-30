<script lang="ts">
  import { onMount } from 'svelte'
  import { SvelteSet } from 'svelte/reactivity'
  import FilterPanel from './lib/FilterPanel.svelte'
  import GuideTable from './lib/GuideTable.svelte'
  import { loadCache, loadWhitelist, openGuide, refreshList, saveWhitelist } from './lib/api'
  import { applyFilters, emptyFilters } from './lib/filters'
  import { formatAgo } from './lib/format'
  import type { CacheFile, Progress } from './lib/types'

  let cache = $state<CacheFile | null>(null)
  let loading = $state(true)
  let refreshing = $state(false)
  let progress = $state<Progress | null>(null)
  let error = $state<string | null>(null)
  // 让“x 分钟前”和“超过 N 天没更新”定时刷新
  let now = $state(Date.now() / 1000)

  let filters = $state(emptyFilters())
  const whitelist = new SvelteSet<number>()
  const selected = new SvelteSet<number>()

  const guides = $derived(cache?.guides ?? [])
  const filtered = $derived(applyFilters(guides, filters, whitelist, now))
  const filteredIds = $derived(new Set(filtered.map((g) => g.id)))
  const selectedOutside = $derived([...selected].filter((id) => !filteredIds.has(id)).length)
  const selectedListed = $derived([...selected].filter((id) => whitelist.has(id)).length)
  /** 真正会被取消订阅的数量（白名单会跳过） */
  const toUnsubscribe = $derived(selected.size - selectedListed)

  onMount(() => {
    Promise.all([loadCache(), loadWhitelist()])
      .then(([c, wl]) => {
        cache = c
        wl.forEach((id) => whitelist.add(id))
      })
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
      // 已经不在订阅里的不再算选中
      const present = new Set(cache.guides.map((g) => g.id))
      for (const id of [...selected]) if (!present.has(id)) selected.delete(id)
    } catch (e) {
      error = String(e)
    } finally {
      refreshing = false
      progress = null
    }
  }

  /** 修改白名单并立即保存；保存失败时恢复原状 */
  async function updateWhitelist(change: () => void) {
    const before = [...whitelist]
    change()
    try {
      await saveWhitelist([...whitelist])
    } catch (e) {
      whitelist.clear()
      before.forEach((id) => whitelist.add(id))
      error = `保存白名单失败：${e}`
    }
  }

  const toggleWhitelist = (id: number) =>
    updateWhitelist(() => (whitelist.has(id) ? whitelist.delete(id) : whitelist.add(id)))
  const addSelectedToWhitelist = () => updateWhitelist(() => selected.forEach((id) => whitelist.add(id)))
  const removeSelectedFromWhitelist = () => updateWhitelist(() => selected.forEach((id) => whitelist.delete(id)))

  function selectAllFiltered() {
    filtered.forEach((g) => selected.add(g.id))
  }

  async function open(id: number) {
    try {
      await openGuide(id)
    } catch (e) {
      error = `打开网页失败：${e}`
    }
  }

  const percent = $derived(progress && progress.total > 0 ? (progress.done / progress.total) * 100 : 0)
  const progressText = $derived(
    !progress
      ? '正在连接 Steam…'
      : progress.stage === 'details'
        ? `正在获取订阅（${progress.done} / ${progress.total}）`
        : `正在获取作者名（${progress.done} / ${progress.total}）`,
  )
</script>

<main>
  <header>
    <button class="primary" type="button" onclick={refresh} disabled={refreshing}>
      {refreshing ? '正在刷新…' : '刷新列表'}
    </button>
    <div class="status">
      {#if cache}
        上次刷新：{formatAgo(cache.fetchedAt, now)} · 共 <strong>{guides.length}</strong> 条
        {#if filtered.length !== guides.length}· 筛选后 <strong>{filtered.length}</strong> 条{/if}
      {:else if !loading}
        还没有数据，点“刷新列表”从 Steam 拉取订阅
      {/if}
    </div>
  </header>

  {#if refreshing}
    <div class="notice" role="status">
      <div>{progressText}，完成前请勿启动 Dota 2</div>
      <div class="bar"><div class="bar-fill" style:width="{percent}%"></div></div>
    </div>
  {/if}

  {#if error}
    <div class="error" role="alert">
      <span>{error}</span>
      <button type="button" class="link" onclick={() => (error = null)}>关闭</button>
    </div>
  {/if}

  {#if cache && guides.length > 0}
    <div class="body">
      <FilterPanel {guides} bind:filters whitelistCount={whitelist.size} />
      <GuideTable
        guides={filtered}
        {selected}
        {whitelist}
        onToggleWhitelist={toggleWhitelist}
        onOpen={open}
      />
    </div>

    <footer>
      <div class="summary">
        {#if selected.size === 0}
          <span class="muted">点击行选择，按住 Shift 连选</span>
        {:else}
          已选 <strong>{selected.size}</strong> 条
          {#if selectedOutside > 0}<span class="muted">（其中 {selectedOutside} 条不在当前筛选结果里）</span>{/if}
          {#if selectedListed > 0}<span class="muted">· {selectedListed} 条在白名单里，会跳过</span>{/if}
        {/if}
      </div>
      <div class="actions">
        <button type="button" onclick={selectAllFiltered} disabled={filtered.length === 0}>
          全选筛选结果（{filtered.length}）
        </button>
        <button type="button" onclick={() => selected.clear()} disabled={selected.size === 0}>清空选择</button>
        <span class="sep"></span>
        <button type="button" onclick={addSelectedToWhitelist} disabled={selected.size === 0}>加入白名单</button>
        <button type="button" onclick={removeSelectedFromWhitelist} disabled={selectedListed === 0}>移出白名单</button>
        <span class="sep"></span>
        <button type="button" class="primary" disabled title="下一阶段（M3）实现">
          取消订阅{toUnsubscribe > 0 ? ` ${toUnsubscribe} 条` : ''}
        </button>
      </div>
    </footer>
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
    padding: 10px 16px;
    border-bottom: 1px solid var(--border);
    background: var(--surface);
  }
  .status { color: var(--text-muted); }
  .status strong { color: var(--text); }
  .notice, .error {
    margin: 10px 16px;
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
  .body {
    flex: 1;
    min-height: 0;
    display: flex;
  }
  footer {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
    padding: 8px 16px;
    border-top: 1px solid var(--border);
    background: var(--surface);
  }
  .summary {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .muted { color: var(--text-muted); }
  .actions {
    display: flex;
    align-items: center;
    gap: 8px;
    flex-shrink: 0;
  }
  .sep {
    width: 1px;
    height: 20px;
    background: var(--border);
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
