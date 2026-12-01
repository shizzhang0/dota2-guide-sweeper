<script lang="ts">
  import { onMount } from 'svelte'
  import { SvelteSet } from 'svelte/reactivity'
  import GuideTable from './lib/GuideTable.svelte'
  import Modal from './lib/Modal.svelte'
  import SteamDialog from './lib/SteamDialog.svelte'
  import VersionPicker from './lib/VersionPicker.svelte'
  import {
    isDotaRunning,
    isSteamRunning,
    loadCache,
    openGuide,
    refreshList,
    resubscribe,
    unsubscribe,
  } from './lib/api'
  import { defaultCutoff, inRange, matchesKeyword, patchMajors, type Range } from './lib/filters'
  import { formatAgo, formatDuration } from './lib/format'
  import logo from '../src-tauri/icons/icon.svg'
  import type { BatchOutcome, CacheFile, Guide, Progress } from './lib/types'

  let cache = $state<CacheFile | null>(null)
  let loading = $state(true)
  /** 正在进行的 Steam 操作；null 表示空闲 */
  let busy = $state<'refresh' | 'unsubscribe' | 'subscribe' | null>(null)
  let progress = $state<Progress | null>(null)
  let error = $state<string | null>(null)
  // 让“x 分钟前”“x 个月前”定时刷新
  let now = $state(Date.now() / 1000)

  /** 用户选的清理范围；null 表示用默认的（见 defaultCutoff） */
  let chosenRange = $state<Range | null>(null)
  let keyword = $state('')
  const selected = new SvelteSet<number>()

  /** 确认框：要取消的指南 */
  let confirm = $state<{ guides: Guide[]; dotaRunning: boolean } | null>(null)
  /**
   * 结果报告。guides 是操作前的快照，用来显示已经不在列表里的标题；
   * account 是操作时列表所属账号，“撤销本次”时用来确认没换账号
   */
  let report = $state<{
    kind: 'unsubscribe' | 'subscribe'
    outcome: BatchOutcome
    guides: Map<number, Guide>
    account: string | null
  } | null>(null)
  /**
   * Steam 没就绪时弹出的对话框：只能“启动 Steam”或“退出”，就绪后 resolve、继续原来的操作。
   * label 是原来要做的操作；null 表示刚打开软件。
   */
  let steamGate = $state<{ label: string | null; resolve: () => void } | null>(null)

  const waitForSteam = (label: string | null) => new Promise<void>((resolve) => (steamGate = { label, resolve }))

  /** 要连 Steam 的操作先调这个：Steam 没在运行就弹对话框，等它就绪 */
  async function ensureSteam(label: string): Promise<void> {
    try {
      if (await isSteamRunning()) return
    } catch {
      return // 查不了进程就不拦，交给后面的操作自己报错
    }
    await waitForSteam(label)
  }

  function steamIsReady() {
    steamGate?.resolve()
    steamGate = null
  }

  /** Steam 子进程报的“Steam 还没就绪”（连不上、没登录、离线模式），见 worker.rs */
  const steamNotReady = (msg: string) => msg.includes('连接 Steam 失败') || msg.includes('没有登录')

  /**
   * 刚打开软件：Steam 没在运行就先等它；在运行就直接刷新列表（只连一次 Steam）。
   * 刷新时发现还没登录（或离线模式），就弹对话框等登录，登录好再刷新。
   */
  async function startup() {
    let running = true
    try {
      running = await isSteamRunning()
    } catch {
      // 查不了进程就不拦，刷新时自己会报错
    }
    if (!running) await waitForSteam(null)
    for (;;) {
      busy = 'refresh'
      progress = null
      error = null
      try {
        applyCache(await refreshList(onProgress))
        return
      } catch (e) {
        const msg = String(e)
        if (!steamNotReady(msg)) {
          error = msg
          return
        }
      } finally {
        busy = null
        progress = null
      }
      await waitForSteam(null)
    }
  }

  const guides = $derived(cache?.guides ?? [])
  const range = $derived<Range>(chosenRange ?? { cutoff: defaultCutoff(guides).cutoff, includeUnknown: false })
  /** 清理范围里的指南（还没按关键词过滤） */
  const candidates = $derived(guides.filter((g) => inRange(g, range)))
  const shown = $derived(candidates.filter((g) => matchesKeyword(g, keyword)))
  const shownIds = $derived(new Set(shown.map((g) => g.id)))
  const selectedHidden = $derived([...selected].filter((id) => !shownIds.has(id)).length)
  const hasVersions = $derived(patchMajors(guides).length > 0)

  const rangeText = $derived.by(() => {
    const parts: string[] = []
    if (range.cutoff) parts.push(`${range.cutoff} 及更早`)
    if (range.includeUnknown) parts.push('无版本')
    return parts.join(' + ')
  })
  const emptyText = $derived(
    keyword.trim()
      ? '没有匹配这个关键词的指南'
      : range.cutoff === null && !range.includeUnknown
        ? '点上面的柱子，选出要清理的版本'
        : '这个范围里没有指南',
  )

  /** 换清理范围：范围外的不再算选中 */
  function setRange(cutoff: string | null, includeUnknown: boolean) {
    chosenRange = { cutoff, includeUnknown }
    for (const id of [...selected]) {
      const g = guides.find((x) => x.id === id)
      if (!g || !inRange(g, chosenRange)) selected.delete(id)
    }
  }

  onMount(() => {
    loadCache()
      .then((c) => (cache = c))
      .catch((e) => (error = String(e)))
      .finally(() => {
        loading = false
        startup()
      })
    const timer = setInterval(() => (now = Date.now() / 1000), 30_000)
    return () => clearInterval(timer)
  })

  /** 换上新列表；已经不在订阅里的不再算选中 */
  function applyCache(c: CacheFile) {
    cache = c
    const present = new Set(c.guides.map((g) => g.id))
    for (const id of [...selected]) if (!present.has(id)) selected.delete(id)
  }

  /**
   * 进度弹框是否已经显示。刷新常常不到一秒，为了不让弹框一闪而过，开始半秒后还没做完才弹；
   * 从确认框接着做的取消订阅 / 撤销则立刻显示，同一个框接着切换，不会关了再开。
   */
  let progressShown = $state(false)
  $effect(() => {
    if (!busy) {
      progressShown = false
      return
    }
    if (progressShown) return
    const t = setTimeout(() => (progressShown = true), 500)
    return () => clearTimeout(t)
  })

  /**
   * 执行一个要连 Steam 的操作。task 里自己处理结果（比如设置 report），
   * 这样结果和“做完了”在同一次界面更新里出现，弹框直接切换、不闪。
   */
  async function runSteam(kind: NonNullable<typeof busy>, task: () => Promise<void>, immediate = false) {
    busy = kind
    error = null
    progress = null
    if (immediate) progressShown = true
    try {
      await task()
    } catch (e) {
      error = String(e)
    } finally {
      busy = null
      progress = null
    }
  }

  const onProgress = (p: Progress) => (progress = p)

  async function refresh() {
    await ensureSteam('刷新列表')
    await runSteam('refresh', async () => applyCache(await refreshList(onProgress)))
  }

  async function askUnsubscribe() {
    const byId = new Map(guides.map((g) => [g.id, g]))
    const targets = [...selected].map((id) => byId.get(id)).filter((g): g is Guide => !!g)
    if (!targets.length) return
    await ensureSteam(`取消订阅 ${targets.length} 条`)
    confirm = { guides: targets, dotaRunning: await isDotaRunning() }
  }

  async function doUnsubscribe() {
    if (!confirm) return
    const targets = confirm.guides
    confirm = null
    const account = cache?.account?.steamId ?? null
    await runSteam(
      'unsubscribe',
      async () => {
        const outcome = await unsubscribe(targets.map((g) => g.id), onProgress)
        applyCache(outcome.cache)
        report = { kind: 'unsubscribe', outcome, guides: new Map(targets.map((g) => [g.id, g])), account }
      },
      true,
    )
  }

  async function doResubscribe(targets: Guide[], account: string | null) {
    await ensureSteam(`重新订阅 ${targets.length} 条`)
    report = null // 和下面开始执行在同一次更新里：结果框直接变成进度
    await runSteam(
      'subscribe',
      async () => {
        const outcome = await resubscribe(targets.map((g) => g.id), account, onProgress)
        applyCache(outcome.cache)
        report = { kind: 'subscribe', outcome, guides: new Map(targets.map((g) => [g.id, g])), account }
      },
      true,
    )
  }

  /** 撤销刚才那次取消：把成功取消的重新订阅回来 */
  function undoReport() {
    if (!report) return
    const r = report
    const targets = r.outcome.results.filter((x) => x.ok).map((x) => r.guides.get(x.id)!).filter(Boolean)
    doResubscribe(targets, r.account)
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

  /**
   * 确认、进度、结果、报错共用一个弹框：取消订阅时从确认到进度到结果都在同一个框里切换。
   * “需要先打开 Steam”是另一个框（SteamDialog）。
   */
  const dialog = $derived<'confirm' | 'progress' | 'report' | 'error' | null>(
    confirm ? 'confirm' : busy && progressShown ? 'progress' : report ? 'report' : error ? 'error' : null,
  )
  const dialogTitle = $derived.by(() => {
    switch (dialog) {
      case 'confirm': return `取消订阅 ${confirm?.guides.length} 条指南？`
      case 'progress': return busy === 'refresh' ? '正在刷新列表' : busy === 'unsubscribe' ? '正在取消订阅' : '正在重新订阅'
      case 'report': return report?.kind === 'unsubscribe' ? '取消订阅完成' : '重新订阅完成'
      case 'error': return '操作失败'
      default: return ''
    }
  })
  function closeDialog() {
    if (dialog === 'confirm') confirm = null
    else if (dialog === 'report') report = null
    else if (dialog === 'error') error = null
  }

  /** 弹框一直开着、只换内容时，浏览器不会自动聚焦新出现的按钮，用这个手动聚焦 */
  function focusOnMount(node: HTMLElement) {
    node.focus()
  }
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
  </header>

  {#if cache && guides.length > 0}
    <div class="body" inert={busy !== null}>
      <VersionPicker {guides} cutoff={range.cutoff} includeUnknown={range.includeUnknown} onChange={setRange} />

      <section class="list">
        <div class="toolbar">
          {#if rangeText}
            <span class="count num">{candidates.length}</span>
            <span class="of">条 · {rangeText}</span>
          {:else}
            <span class="of">{hasVersions ? '还没选要清理的版本' : '点上面的“无版本”柱子，把标题里没有版本号的列出来'}</span>
          {/if}
          <div class="grow"></div>
          <input type="search" class="search" placeholder="在列表里搜标题、作者、英雄" aria-label="搜索" bind:value={keyword} />
          <!-- 打开时和每次操作后都会自动刷新；这里给工具开着时在别处改了订阅的情况用 -->
          <button type="button" class="refresh" onclick={refresh} disabled={busy !== null} title="重新从 Steam 读取订阅列表">
            <svg viewBox="0 0 16 16" aria-hidden="true"><path d="M13.5 8a5.5 5.5 0 1 1-1.6-3.9M13.5 2.5v3h-3" /></svg>
            {busy === 'refresh' ? '正在刷新…' : '刷新'}
          </button>
        </div>

        <GuideTable
          guides={shown}
          {now}
          {selected}
          {emptyText}
          onOpen={open}
        />

        <div class="actionbar" class:active={selected.size > 0}>
          <div class="summary">
            {#if selected.size === 0}
              <span class="muted">勾选要取消订阅的指南：表头的勾选框可以全选，按住 Shift 可以连选。</span>
            {:else}
              已选 <strong class="num">{selected.size}</strong> 条
              {#if selectedHidden > 0}<span class="muted">· 其中 {selectedHidden} 条被搜索隐藏了</span>{/if}
            {/if}
          </div>
          <div class="actions">
            {#if selected.size > 0}
              <button type="button" onclick={() => selected.clear()} disabled={busy !== null}>清空</button>
            {/if}
            <button type="button" class="danger" onclick={askUnsubscribe} disabled={busy !== null || selected.size === 0}>
              取消订阅{selected.size > 0 ? ` ${selected.size} 条` : ''}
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

{#if dialog}
  <Modal title={dialogTitle} onClose={closeDialog} closable={dialog !== 'progress'}>
    {#if dialog === 'confirm' && confirm}
      {@const c = confirm}
      <ul class="preview">
        {#each c.guides.slice(0, 8) as g (g.id)}
          <li title={g.title}>{g.title}</li>
        {/each}
        {#if c.guides.length > 8}<li class="muted">…等共 {c.guides.length} 条</li>{/if}
      </ul>
      <p>做完后，在结果里可以“撤销本次”；关掉结果就不能撤销了。</p>
      <p class="muted">
        预计需要{formatDuration(c.guides.length * 0.35 + 6)}。期间工具会连着 Steam，这时无法启动 Dota 2。
      </p>
      {#if c.dotaRunning}
        <p class="warn">Dota 2 正在运行：取消后，游戏里的指南列表可能要重启游戏才会更新。</p>
      {/if}
    {:else if dialog === 'progress'}
      <div class="progress" role="status">
        <p>{progressText}</p>
        <div class="bar" class:indeterminate={!progress}><div class="bar-fill" style:width="{percent}%"></div></div>
        <p class="muted">完成前请勿启动 Dota 2。</p>
      </div>
    {:else if dialog === 'report' && report}
      {@const r = report}
      <div class="result">
        <div><strong class="num ok">{okCount}</strong><span>{r.kind === 'unsubscribe' ? '已取消' : '已重新订阅'}</span></div>
        {#if failed.length > 0}
          <div><strong class="num fail">{failed.length}</strong><span>失败</span></div>
        {/if}
      </div>
      {#if r.outcome.aborted}
        <p class="warn">中途停止了：{r.outcome.aborted}。没做完的条目没有改动，确认 Steam 正常后可以重新选中再试。</p>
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
      {#if r.outcome.refreshError}
        <p class="warn">操作后刷新列表失败（{r.outcome.refreshError}），列表是根据结果推算的，建议稍后手动刷新。</p>
      {/if}
    {:else if dialog === 'error'}
      <p class="error-text" role="alert">{error}</p>
    {/if}

    {#snippet actions()}
      {#if dialog === 'confirm' && confirm}
        <!-- 默认焦点给“先不了”，免得回车直接取消订阅 -->
        <button type="button" onclick={() => (confirm = null)} use:focusOnMount>先不了</button>
        <button type="button" class="danger" onclick={doUnsubscribe}>取消订阅 {confirm.guides.length} 条</button>
      {:else if dialog === 'report' && report}
        {#if report.kind === 'unsubscribe' && okCount > 0}
          <button type="button" onclick={undoReport}>撤销本次（重新订阅 {okCount} 条）</button>
        {/if}
        <!-- 默认焦点给“好的”，免得回车误触撤销 -->
        <button type="button" class="primary" onclick={() => (report = null)} use:focusOnMount>好的</button>
      {:else if dialog === 'error'}
        <button type="button" class="primary" onclick={() => (error = null)} use:focusOnMount>好的</button>
      {/if}
    {/snippet}
  </Modal>
{/if}

{#if steamGate}
  <SteamDialog
    actionLabel={steamGate.label}
    onReady={steamIsReady}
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
    min-height: 52px; /* 右边没有按钮，固定高度 */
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
  button.refresh {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    flex-shrink: 0;
    align-self: center;
  }
  button.refresh svg { width: 14px; height: 14px; fill: none; stroke: currentColor; stroke-width: 1.6; }
  .grow { flex: 1; }

  /* 进度弹框里的内容 */
  .progress { min-width: 380px; padding: 4px 0 2px; }
  .progress .muted { margin: 10px 0 0; }
  .bar {
    position: relative;
    margin-top: 10px;
    height: 4px;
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

  .error-text { color: var(--danger-text); white-space: pre-wrap; word-break: break-word; }

  .body {
    flex: 1;
    min-height: 0;
    display: flex;
    flex-direction: column;
  }
  .list {
    flex: 1;
    min-height: 0;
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
  .search { width: 280px; flex-shrink: 0; align-self: center; }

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
