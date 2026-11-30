<script lang="ts">
  import { onMount } from 'svelte'
  import { SvelteSet } from 'svelte/reactivity'
  import BackupsDialog from './lib/BackupsDialog.svelte'
  import FilterPanel from './lib/FilterPanel.svelte'
  import GuideTable from './lib/GuideTable.svelte'
  import Modal from './lib/Modal.svelte'
  import SteamDialog from './lib/SteamDialog.svelte'
  import {
    isDotaRunning,
    isSteamRunning,
    loadCache,
    loadWhitelist,
    openGuide,
    refreshList,
    resubscribe,
    saveWhitelist,
    unsubscribe,
  } from './lib/api'
  import { activeFilters, applyFilters, clearFilter, emptyFilters, patchMajors, ROLE_NONE } from './lib/filters'
  import { formatAgo, formatDateTime, formatDuration, languageName, roleLabel } from './lib/format'
  import logo from '../src-tauri/icons/icon.svg'
  import type { BatchOutcome, CacheFile, Guide, Progress } from './lib/types'

  let cache = $state<CacheFile | null>(null)
  let loading = $state(true)
  /** 正在进行的 Steam 操作；null 表示空闲 */
  let busy = $state<'refresh' | 'unsubscribe' | 'subscribe' | null>(null)
  let progress = $state<Progress | null>(null)
  let error = $state<string | null>(null)
  // 让“x 分钟前”和“超过 N 天没更新”定时刷新
  let now = $state(Date.now() / 1000)

  let filters = $state(emptyFilters())
  const whitelist = new SvelteSet<number>()
  const selected = new SvelteSet<number>()

  /** 确认框：要取消的指南 */
  let confirm = $state<{ guides: Guide[]; skipped: number; dotaRunning: boolean } | null>(null)
  /** 结果报告。guides 是操作前的快照，用来显示已经不在列表里的标题 */
  let report = $state<{ kind: 'unsubscribe' | 'subscribe'; outcome: BatchOutcome; guides: Map<number, Guide> } | null>(null)
  let showBackups = $state(false)
  /** Steam 没开时弹出的“启动 Steam”对话框；resolve(true) 表示已就绪、继续原来的操作 */
  let steamGate = $state<{ label: string; resolve: (ok: boolean) => void } | null>(null)

  /** 要连 Steam 的操作先调这个：Steam 没运行就弹对话框，等它就绪或用户取消 */
  async function ensureSteam(label: string): Promise<boolean> {
    try {
      if (await isSteamRunning()) return true
    } catch {
      return true // 查不了进程就不拦，交给后面的操作自己报错
    }
    return new Promise((resolve) => (steamGate = { label, resolve }))
  }

  function closeSteamGate(ok: boolean) {
    steamGate?.resolve(ok)
    steamGate = null
  }

  const guides = $derived(cache?.guides ?? [])
  const subscribedIds = $derived(new Set(guides.map((g) => g.id)))
  const filtered = $derived(applyFilters(guides, filters, whitelist, now))
  const filteredIds = $derived(new Set(filtered.map((g) => g.id)))
  const newestMajor = $derived(patchMajors(guides)[0]?.value ?? null)
  const tags = $derived(
    activeFilters(filters, {
      language: languageName,
      role: (r) => (r === ROLE_NONE ? '未标注' : roleLabel(r)),
    }),
  )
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

  /** 换上新列表；已经不在订阅里的不再算选中 */
  function applyCache(c: CacheFile) {
    cache = c
    const present = new Set(c.guides.map((g) => g.id))
    for (const id of [...selected]) if (!present.has(id)) selected.delete(id)
  }

  async function runSteam<T>(kind: NonNullable<typeof busy>, task: () => Promise<T>): Promise<T | undefined> {
    busy = kind
    error = null
    progress = null
    try {
      return await task()
    } catch (e) {
      error = String(e)
    } finally {
      busy = null
      progress = null
    }
  }

  const onProgress = (p: Progress) => (progress = p)

  async function refresh() {
    if (!(await ensureSteam('刷新列表'))) return
    const c = await runSteam('refresh', () => refreshList(onProgress))
    if (c) applyCache(c)
  }

  async function askUnsubscribe() {
    const ids = [...selected].filter((id) => !whitelist.has(id))
    const byId = new Map(guides.map((g) => [g.id, g]))
    const targets = ids.map((id) => byId.get(id)).filter((g): g is Guide => !!g)
    if (!targets.length) return
    if (!(await ensureSteam(`取消订阅 ${targets.length} 条`))) return
    confirm = { guides: targets, skipped: selectedListed, dotaRunning: await isDotaRunning() }
  }

  async function doUnsubscribe() {
    if (!confirm) return
    const targets = confirm.guides
    confirm = null
    const outcome = await runSteam('unsubscribe', () => unsubscribe(targets.map((g) => g.id), onProgress))
    if (!outcome) return
    applyCache(outcome.cache)
    report = { kind: 'unsubscribe', outcome, guides: new Map(targets.map((g) => [g.id, g])) }
  }

  async function doResubscribe(targets: Guide[], account: string | null) {
    report = null
    showBackups = false
    if (!(await ensureSteam(`重新订阅 ${targets.length} 条`))) return
    const outcome = await runSteam('subscribe', () => resubscribe(targets.map((g) => g.id), account, onProgress))
    if (!outcome) return
    applyCache(outcome.cache)
    report = { kind: 'subscribe', outcome, guides: new Map(targets.map((g) => [g.id, g])) }
  }

  /** 撤销刚才那次取消：把成功取消的重新订阅回来 */
  function undoReport() {
    if (!report) return
    const r = report
    const targets = r.outcome.results.filter((x) => x.ok).map((x) => r.guides.get(x.id)!).filter(Boolean)
    doResubscribe(targets, r.outcome.backup?.account?.steamId ?? null)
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
  const progressText = $derived.by(() => {
    if (!progress) return '正在连接 Steam…'
    const n = `（${progress.done} / ${progress.total}）`
    // 批量操作做完后会重新拉一次列表来核对
    const verifying = busy !== 'refresh' ? '核对结果：' : ''
    switch (progress.stage) {
      case 'unsubscribe': return `正在取消订阅${n}`
      case 'subscribe': return `正在重新订阅${n}`
      case 'details': return `${verifying}正在获取订阅${n}`
      case 'names': return `${verifying}正在获取作者名${n}`
    }
  })

  const okCount = $derived(report ? report.outcome.results.filter((r) => r.ok).length : 0)
  const failed = $derived(report ? report.outcome.results.filter((r) => !r.ok) : [])
</script>

<main>
  <header>
    <div class="brand">
      <img src={logo} alt="" width="26" height="26" />
      <span>指南订阅清理</span>
    </div>
    {#if cache}
      <div class="acct">
        {#if cache.account}
          <span class="dot" aria-hidden="true"></span>
          <strong title="SteamID {cache.account.steamId}">{cache.account.name}</strong>
          <span class="sep-dot">·</span>
        {/if}
        <span>{formatAgo(cache.fetchedAt, now)}刷新</span>
      </div>
    {/if}
    <div class="grow"></div>
    <button type="button" onclick={() => (showBackups = true)} disabled={busy !== null}>备份与恢复</button>
    <button class="primary" type="button" onclick={refresh} disabled={busy !== null}>
      {busy === 'refresh' ? '正在刷新…' : '刷新列表'}
    </button>
  </header>

  {#if busy}
    <div class="progress" role="status">
      <div class="progress-text">
        <span>{progressText}</span>
        <span class="muted">完成前请勿启动 Dota 2</span>
      </div>
      <div class="bar" class:indeterminate={!progress}><div class="bar-fill" style:width="{percent}%"></div></div>
    </div>
  {/if}

  {#if error}
    <div class="error-band" role="alert">
      <span>{error}</span>
      <button type="button" class="link" onclick={() => (error = null)}>关闭</button>
    </div>
  {/if}

  {#if cache && guides.length > 0}
    <div class="body" inert={busy !== null}>
      <FilterPanel {guides} bind:filters whitelistCount={whitelist.size} />
      <section class="list">
        <div class="toolbar">
          {#if tags.length}
            <span class="count num">{filtered.length}</span><span class="of">/ {guides.length} 条符合</span>
          {:else}
            <span class="count num">{guides.length}</span><span class="of">条订阅</span>
          {/if}
          <div class="tags">
            {#each tags as t (t.key)}
              <span class="tag">
                {t.label} <strong>{t.value}</strong>
                <button type="button" class="x" aria-label="去掉条件：{t.label}" onclick={() => (filters = clearFilter(filters, t.key))}>
                  <svg viewBox="0 0 10 10" aria-hidden="true"><path d="M2.5 2.5l5 5M7.5 2.5l-5 5" /></svg>
                </button>
              </span>
            {/each}
            {#if tags.length > 1}
              <button type="button" class="link" onclick={() => (filters = emptyFilters())}>全部清除</button>
            {/if}
          </div>
        </div>

        <GuideTable
          guides={filtered}
          {newestMajor}
          {now}
          {selected}
          {whitelist}
          onToggleWhitelist={toggleWhitelist}
          onOpen={open}
        />

        <div class="actionbar" class:active={selected.size > 0}>
          <div class="summary">
            {#if selected.size === 0}
              <span class="muted">点击行选择，按住 Shift 连选</span>
            {:else}
              已选 <strong class="num">{selected.size}</strong> 条
              {#if selectedOutside > 0}<span class="muted">· 其中 {selectedOutside} 条不在当前筛选结果里</span>{/if}
              {#if selectedListed > 0}<span class="muted">· {selectedListed} 条在白名单里，会跳过</span>{/if}
            {/if}
          </div>
          <div class="actions">
            <button type="button" onclick={selectAllFiltered} disabled={busy !== null || filtered.length === 0}>
              全选 {filtered.length} 条
            </button>
            {#if selected.size > 0}
              <button type="button" onclick={() => selected.clear()} disabled={busy !== null}>清空</button>
              <button type="button" onclick={addSelectedToWhitelist} disabled={busy !== null}>加入白名单</button>
              {#if selectedListed > 0}
                <button type="button" onclick={removeSelectedFromWhitelist} disabled={busy !== null}>移出白名单</button>
              {/if}
            {/if}
            <button type="button" class="danger" onclick={askUnsubscribe} disabled={busy !== null || toUnsubscribe === 0}>
              取消订阅{toUnsubscribe > 0 ? ` ${toUnsubscribe} 条` : ''}
            </button>
          </div>
        </div>
      </section>
    </div>
  {:else}
    <div class="empty">
      {#if loading}
        <p class="muted">正在读取上次的列表…</p>
      {:else if cache}
        <img src={logo} alt="" width="56" height="56" />
        <h2>没有订阅任何指南</h2>
        <p class="muted">已经清理干净了。在游戏里订阅了新指南后，可以再刷新看看。</p>
        <button type="button" onclick={refresh} disabled={busy !== null}>重新刷新</button>
      {:else}
        <img src={logo} alt="" width="56" height="56" />
        <h2>先从 Steam 读取订阅</h2>
        <p class="muted">
          工具只在刷新和取消订阅时短暂连接 Steam，其余时间不影响启动 Dota 2。
        </p>
        <button type="button" class="primary big" onclick={refresh} disabled={busy !== null}>刷新列表</button>
      {/if}
    </div>
  {/if}
</main>

{#if confirm}
  {@const c = confirm}
  <Modal title="取消订阅 {c.guides.length} 条指南？" onClose={() => (confirm = null)}>
    <ul class="preview">
      {#each c.guides.slice(0, 8) as g (g.id)}
        <li title={g.title}>{g.title}</li>
      {/each}
      {#if c.guides.length > 8}<li class="muted">…等共 {c.guides.length} 条</li>{/if}
    </ul>
    {#if c.skipped > 0}<p class="muted">另有 {c.skipped} 条在白名单里，会跳过。</p>{/if}
    <p>取消前会自动备份，可以在“备份与恢复”里随时撤销。</p>
    <p class="muted">
      预计需要{formatDuration(c.guides.length * 0.35 + 6)}。期间工具会连着 Steam，这时无法启动 Dota 2。
    </p>
    {#if c.dotaRunning}
      <p class="warn">Dota 2 正在运行：取消后，游戏里的指南列表可能要重启游戏才会更新。</p>
    {/if}
    {#snippet actions()}
      <button type="button" onclick={() => (confirm = null)}>先不了</button>
      <button type="button" class="danger" onclick={doUnsubscribe}>取消订阅 {c.guides.length} 条</button>
    {/snippet}
  </Modal>
{/if}

{#if report}
  {@const r = report}
  <Modal
    title={r.kind === 'unsubscribe' ? '取消订阅完成' : '重新订阅完成'}
    onClose={() => (report = null)}
  >
    <div class="result">
      <div><strong class="num ok">{okCount}</strong><span>{r.kind === 'unsubscribe' ? '已取消' : '已重新订阅'}</span></div>
      {#if failed.length > 0}
        <div><strong class="num fail">{failed.length}</strong><span>失败</span></div>
      {/if}
    </div>
    {#if r.outcome.aborted}
      <p class="warn">中途停止了：{r.outcome.aborted}。没做完的条目没有改动，确认 Steam 正常后可以重新选中再试。</p>
    {/if}
    {#if r.outcome.skippedWhitelisted > 0}
      <p class="muted">{r.outcome.skippedWhitelisted} 条在白名单里，已跳过。</p>
    {/if}
    {#if failed.length > 0}
      <ul class="failures">
        {#each failed as f (f.id)}
          <li>
            <span class="title" title={r.guides.get(f.id)?.title}>{r.guides.get(f.id)?.title ?? f.id}</span>
            <span class="reason">{f.error ?? '未知错误'}</span>
          </li>
        {/each}
      </ul>
      <p class="muted">失败的仍在订阅里，可以稍后重新选中再试。</p>
    {/if}
    {#if r.outcome.backup}
      <p class="muted">备份已保存：{formatDateTime(r.outcome.backup.createdAt)}（{r.outcome.backup.count} 条）</p>
    {/if}
    {#if r.outcome.refreshError}
      <p class="warn">操作后刷新列表失败（{r.outcome.refreshError}），列表是根据结果推算的，建议稍后手动刷新。</p>
    {/if}
    {#snippet actions()}
      {#if r.kind === 'unsubscribe' && okCount > 0}
        <button type="button" onclick={undoReport}>撤销本次（重新订阅 {okCount} 条）</button>
      {/if}
      <!-- 默认焦点给“好的”，免得回车误触撤销 -->
      <!-- svelte-ignore a11y_autofocus -->
      <button type="button" class="primary" onclick={() => (report = null)} autofocus>好的</button>
    {/snippet}
  </Modal>
{/if}

{#if steamGate}
  <SteamDialog
    actionLabel={steamGate.label}
    onReady={() => closeSteamGate(true)}
    onCancel={() => closeSteamGate(false)}
  />
{/if}

{#if showBackups}
  <BackupsDialog
    {subscribedIds}
    currentAccount={cache?.account ?? null}
    onRestore={doResubscribe}
    onClose={() => (showBackups = false)}
  />
{/if}

<style>
  main {
    display: flex;
    flex-direction: column;
    height: 100vh;
  }
  header {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 11px 20px;
    border-bottom: 1px solid var(--line);
    background: var(--surface);
  }
  .brand {
    display: flex;
    align-items: center;
    gap: 10px;
    font-size: 16px;
    font-weight: 700;
  }
  .brand img { display: block; }
  .acct {
    display: flex;
    align-items: center;
    gap: 7px;
    margin-left: 22px;
    color: var(--muted);
  }
  .acct strong { color: var(--ink); font-weight: 600; }
  .dot { width: 7px; height: 7px; border-radius: 50%; background: var(--fresh); }
  .sep-dot { color: var(--faint); }
  .grow { flex: 1; }

  .progress {
    padding: 10px 20px 12px;
    border-bottom: 1px solid var(--line);
    background: var(--raised);
  }
  .progress-text { display: flex; justify-content: space-between; gap: 16px; }
  .bar {
    position: relative;
    margin-top: 8px;
    height: 3px;
    background: var(--line);
    overflow: hidden;
  }
  .bar-fill { height: 100%; background: var(--gold); transition: width 0.2s; }
  /* 还没收到进度时，来回扫的一小段 */
  .bar.indeterminate .bar-fill {
    position: absolute;
    width: 30% !important;
    animation: sweep 1.2s ease-in-out infinite alternate;
  }
  @keyframes sweep { from { left: 0; } to { left: 70%; } }
  @media (prefers-reduced-motion: reduce) {
    .bar.indeterminate .bar-fill { animation: none; left: 35%; }
  }

  .error-band {
    display: flex;
    justify-content: space-between;
    gap: 12px;
    padding: 9px 20px;
    background: var(--danger-bg);
    color: var(--danger-text);
  }
  .error-band :global(button.link) { color: inherit; }

  .body {
    flex: 1;
    min-height: 0;
    display: flex;
  }
  .body[inert] { opacity: 0.55; }
  .list {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    padding: 0 20px;
  }

  .toolbar {
    display: flex;
    align-items: baseline;
    gap: 8px;
    min-height: 54px;
    padding: 14px 0 10px;
  }
  .count { font-size: 24px; font-weight: 600; line-height: 1; }
  .of { color: var(--muted); white-space: nowrap; }
  .tags {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px;
    margin-left: 10px;
    min-width: 0;
  }
  .tag {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    max-width: 320px;
    padding: 1px 2px 1px 8px;
    border-radius: 2px;
    background: var(--raised);
    color: var(--muted);
    font-size: 12.5px;
    white-space: nowrap;
  }
  .tag strong {
    overflow: hidden;
    text-overflow: ellipsis;
    color: var(--ink);
    font-weight: 600;
  }
  .tag .x {
    display: inline-flex;
    padding: 3px;
    border: none;
    background: none;
    color: var(--faint);
  }
  .tag .x:hover { background: var(--line); color: var(--ink); }
  .tag .x svg { width: 10px; height: 10px; stroke: currentColor; stroke-width: 1.5; }
  .tags :global(button.link) { font-size: 12.5px; margin-left: 4px; }

  .actionbar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
    margin: 12px 0 16px;
    padding: 9px 10px 9px 16px;
    border: 1px solid var(--line);
    border-radius: var(--radius);
    background: var(--surface);
    transition: background 0.15s, border-color 0.15s;
  }
  .actionbar.active {
    border-color: color-mix(in srgb, var(--gold) 45%, var(--line));
    background: var(--raised);
  }
  .summary {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .summary strong { font-size: 16px; color: var(--gold); }
  .actions {
    display: flex;
    align-items: center;
    gap: 8px;
    flex-shrink: 0;
  }
  .actions .danger { margin-left: 6px; padding: 6px 18px; }
  .muted { color: var(--muted); }

  .empty {
    flex: 1;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 10px;
    padding: 24px;
    text-align: center;
  }
  .empty h2 { margin: 6px 0 0; font-size: 20px; font-weight: 600; }
  .empty p { margin: 0 0 8px; max-width: 420px; }
  button.big { padding: 9px 28px; font-size: 15px; }

  /* 对话框里的内容 */
  :global(dialog) p { margin: 0 0 10px; }
  .preview, .failures {
    margin: 0 0 14px;
    padding: 8px 12px;
    list-style: none;
    border: 1px solid var(--line-soft);
    border-radius: var(--radius);
    background: var(--sunken);
  }
  .preview li {
    padding: 2px 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .failures { max-height: 200px; overflow-y: auto; }
  .failures li {
    display: flex;
    gap: 12px;
    padding: 3px 0;
  }
  .failures .title { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .failures .reason { flex-shrink: 0; color: var(--danger-text); font-size: 12px; }
  .result {
    display: flex;
    gap: 32px;
    margin: 2px 0 16px;
  }
  .result div { display: flex; flex-direction: column; }
  .result strong { font-size: 34px; font-weight: 600; line-height: 1.1; }
  .result span { color: var(--muted); }
  .ok { color: var(--ink); }
  .fail { color: var(--stale); }
</style>
