<script lang="ts">
  import { onMount } from 'svelte'
  import { isTauri } from '@tauri-apps/api/core'
  import { getCurrentWindow } from '@tauri-apps/api/window'
  import { SvelteSet } from 'svelte/reactivity'
  import GuideTable from './lib/GuideTable.svelte'
  import Modal from './lib/Modal.svelte'
  import SteamDialog from './lib/SteamDialog.svelte'
  import WindowControls from './lib/WindowControls.svelte'
  import { modals } from './lib/modals.svelte'
  import ColumnFilter from './lib/ColumnFilter.svelte'
  import VersionFilter from './lib/VersionFilter.svelte'
  import {
    isDotaRunning,
    isSteamRunning,
    loadCache,
    quitApp,
    openGuide,
    refreshList,
    resubscribe,
    setBackendLanguage,
    unsubscribe,
  } from './lib/api'
  import {
    defaultVersions,
    FACET_KEYS,
    facetOptions,
    inVersions,
    matchesKeyword,
    passesFacets,
    type FacetKey,
    type HiddenFacets,
  } from './lib/filters'
  import { formatAgo, formatDuration, languageLabel, roleLabel } from './lib/format'
  import { heroLabel } from './lib/heroes'
  import { lang, setLang, t, tAround, type Lang } from './lib/i18n.svelte'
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

  /** 用户选的要清理的版本；null 表示用默认的（见 defaultVersions） */
  let chosenVersions = $state<string[] | null>(null)
  let keyword = $state('')
  /** 英雄、位置、语言表头里取消勾选的值；和搜索一样只影响显示，已经勾选的指南不会因此取消 */
  let hiddenFacets = $state<Record<FacetKey, string[]>>({ hero: [], role: [], language: [] })
  const selected = new SvelteSet<number>()

  /** 确认框：要取消的指南 */
  let confirm = $state<{ guides: Guide[]; dotaRunning: boolean } | null>(null)
  /**
   * 结果报告。guides 是操作前的快照，用来显示已经不在列表里的标题；
   * account 是操作时列表所属账号，“撤销”时用来确认没换账号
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
  const steamNotReady = (msg: string) =>
    ['连接 Steam 失败', '没有登录', 'Couldn’t connect to Steam', 'isn’t signed in'].some((s) => msg.includes(s))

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
  const versions = $derived(new Set(chosenVersions ?? defaultVersions(guides).versions))
  /** 清理范围里的指南（还没按关键词过滤） */
  const candidates = $derived(guides.filter((g) => inVersions(g, versions)))
  const hidden = $derived<HiddenFacets>({
    hero: new Set(hiddenFacets.hero),
    role: new Set(hiddenFacets.role),
    language: new Set(hiddenFacets.language),
  })
  const shown = $derived(candidates.filter((g) => matchesKeyword(g, keyword) && passesFacets(g, hidden)))
  /** 已选但被搜索或表头筛选藏起来的条数：取消订阅时它们也会一起取消，底部要说清楚 */
  const hiddenSelected = $derived.by(() => {
    const visible = new Set(shown.map((g) => g.id))
    let n = 0
    for (const id of selected) if (!visible.has(id)) n++
    return n
  })
  const facetLabel: Record<FacetKey, (v: string) => string> = { hero: heroLabel, role: roleLabel, language: languageLabel }
  /** 表头筛选的选项：只列清理范围里出现过的值 */
  const facetMenus = $derived(
    Object.fromEntries(
      FACET_KEYS.map((k) => [k, facetOptions(candidates, k).map((o) => ({ ...o, label: o.value ? facetLabel[k](o.value) : '' }))]),
    ) as Record<FacetKey, { value: string; label: string; count: number }[]>,
  )
  const facetFiltered = $derived(FACET_KEYS.some((k) => facetMenus[k].some((o) => hidden[k].has(o.value))))
  const emptyText = $derived(
    keyword.trim()
      ? t('empty.noMatch')
      : facetFiltered && candidates.length > 0
        ? t('empty.noFilterMatch')
        : versions.size === 0
        ? t('empty.noVersion')
        : t('empty.noneInRange'),
  )

  /** 换清理范围（null 表示恢复默认）：范围外的不再算选中 */
  function setVersions(next: string[] | null) {
    chosenVersions = next
    for (const id of [...selected]) {
      const g = guides.find((x) => x.id === id)
      if (!g || !inVersions(g, versions)) selected.delete(id)
    }
  }

  /** 切换界面语言；后端的提示文字也跟着换 */
  function switchLang(l: Lang) {
    setLang(l)
    setBackendLanguage(l).catch(() => {})
  }

  onMount(() => {
    // 先告诉后端用哪种语言，再开始连 Steam
    setBackendLanguage(lang())
      .catch(() => {})
      .then(loadCache)
      .then((c) => (cache = c))
      .catch((e) => (error = String(e)))
      .finally(() => {
        loading = false
        startup()
      })
    const timer = setInterval(() => (now = Date.now() / 1000), 30_000)
    // 取消订阅 / 撤销做到一半时关窗口（关闭按钮、Alt+F4、任务栏）先问一下；刷新时直接关
    const offClose = isTauri()
      ? getCurrentWindow().onCloseRequested((e) => {
          if (busy === 'unsubscribe' || busy === 'subscribe') {
            e.preventDefault()
            askQuit = true
          }
        })
      : null
    return () => {
      clearInterval(timer)
      offClose?.then((f) => f())
    }
  })

  /** 操作进行中点了关闭：问要不要退出 */
  let askQuit = $state(false)
  $effect(() => {
    if (!busy) askQuit = false // 等着问的时候操作做完了，就不用问了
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
    await ensureSteam(t('action.refresh'))
    await runSteam('refresh', async () => applyCache(await refreshList(onProgress)))
  }

  async function askUnsubscribe() {
    const byId = new Map(guides.map((g) => [g.id, g]))
    const targets = [...selected].map((id) => byId.get(id)).filter((g): g is Guide => !!g)
    if (!targets.length) return
    await ensureSteam(t('action.unsubscribe', { n: targets.length }))
    // 查不了 Dota 2 是否在运行就当没在运行，只是少一句提示
    const dotaRunning = await isDotaRunning().catch(() => false)
    confirm = { guides: targets, dotaRunning }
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
    await ensureSteam(t('action.resubscribe', { n: targets.length }))
    report = null // 和下面开始执行在同一次更新里：结果框直接变成进度
    await runSteam(
      'subscribe',
      async () => {
        const outcome = await resubscribe(targets.map((g) => g.id), account, onProgress)
        if (outcome.refreshError) {
          // 刷新失败时后端返回的是旧列表，里面没有刚订阅回来的；先按结果补上，下次刷新会纠正
          const back = new Set(outcome.results.filter((r) => r.ok).map((r) => r.id))
          const have = new Set(outcome.cache.guides.map((g) => g.id))
          const restored = targets.filter((g) => back.has(g.id) && !have.has(g.id))
          outcome.cache = { ...outcome.cache, guides: [...outcome.cache.guides, ...restored] }
        }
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
      error = t('open.failed', { e: String(e) })
    }
  }

  const percent = $derived(progress && progress.total > 0 ? (progress.done / progress.total) * 100 : 0)
  const progressText = $derived.by(() => {
    if (!progress) return t('progress.connecting')
    const n = { done: progress.done, total: progress.total }
    // 批量操作做完后会重新拉一次列表来核对
    const verify = (text: string) => (busy !== 'refresh' ? t('progress.verify', { text }) : text)
    switch (progress.stage) {
      case 'unsubscribe': return t('progress.unsubscribe', n)
      case 'subscribe': return t('progress.subscribe', n)
      case 'details': return verify(t('progress.details', n))
      case 'names': return verify(t('progress.names', n))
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
      case 'confirm': return t('dialog.confirm', { n: confirm?.guides.length ?? 0 })
      case 'progress':
        return t(busy === 'refresh' ? 'dialog.refreshing' : busy === 'unsubscribe' ? 'dialog.unsubscribing' : 'dialog.resubscribing')
      case 'report': {
        // 标题直接说结果：全部成功写条数，有失败的写成功几条、失败几条
        const unsub = report?.kind === 'unsubscribe'
        if (failed.length === 0) return t(unsub ? 'dialog.unsubscribed' : 'dialog.resubscribed', { n: okCount })
        return t(unsub ? 'dialog.unsubscribedPartial' : 'dialog.resubscribedPartial', { ok: okCount, fail: failed.length })
      }
      case 'error': return t('dialog.error')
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
  <!-- 窗口没有系统标题栏（tauri.conf.json 里 decorations: false），这一条就是标题栏：
       空白处和文字都能拖动窗口、双击最大化，按钮除外 -->
  <header data-tauri-drag-region="deep">
    <div class="brand">
      <img src={logo} alt="" width="26" height="26" />
      <span>{t('app.brand')}</span>
    </div>
    {#if cache}
      <div class="acct">
        {#if cache.account}
          <span class="dot" aria-hidden="true"></span>
          <strong title="SteamID {cache.account.steamId}">{cache.account.name}</strong>
          <span class="sep-dot">·</span>
        {/if}
        <span>{t('app.refreshedAgo', { ago: formatAgo(cache.fetchedAt, now) })}</span>
      </div>
    {/if}
    <div class="grow"></div>
    <div class="lang" role="group" aria-label={t('app.langLabel')} inert={modals.open}>
      <button type="button" aria-pressed={lang() === 'zh'} onclick={() => switchLang('zh')}>中文</button>
      <button type="button" aria-pressed={lang() === 'en'} onclick={() => switchLang('en')}>EN</button>
    </div>
    <WindowControls />
  </header>

  <!-- 有对话框时挡住下面的页面（对话框不是 showModal 打开的，见 lib/modals.svelte.ts） -->
  <div class="page" inert={modals.open}>

  {#if cache && guides.length > 0}
    <div class="body" inert={busy !== null}>
      <section class="list">
        <div class="toolbar">
          <input type="search" class="search" placeholder={t('toolbar.search')} aria-label={t('toolbar.search')} bind:value={keyword} />
          <div class="grow"></div>
          <!-- 打开时和每次操作后都会自动刷新；这里给工具开着时在别处改了订阅的情况用 -->
          <button type="button" class="refresh" onclick={refresh} disabled={busy !== null} title={t('toolbar.refreshTitle')}>
            <svg viewBox="0 0 16 16" aria-hidden="true"><path d="M13.5 8a5.5 5.5 0 1 1-1.6-3.9M13.5 2.5v3h-3" /></svg>
            {busy === 'refresh' ? t('toolbar.refreshing') : t('toolbar.refresh')}
          </button>
        </div>

        <GuideTable
          guides={shown}
          {now}
          {selected}
          {emptyText}
          onOpen={open}
        >
          {#snippet headerFilter(key: string)}
            {#if key === 'patch'}
              <VersionFilter
                {guides}
                {versions}
                isDefault={chosenVersions === null}
                onChange={setVersions}
              />
            {:else}
              {@const k = key as FacetKey}
              <ColumnFilter
                options={facetMenus[k]}
                hidden={hidden[k]}
                label={t(`facet.${k}`)}
                searchable={k === 'hero'}
                onChange={(next) => (hiddenFacets = { ...hiddenFacets, [k]: next })}
              />
            {/if}
          {/snippet}
        </GuideTable>

        <div class="actionbar" class:active={selected.size > 0}>
          <div class="summary">
            {#if selected.size === 0}
              {@const [pre, post] = tAround('bar.total', { n: shown.length })}
              {pre}<strong class="num">{shown.length}</strong>{post}
            {:else}
              {@const [pre, post] = tAround('bar.selected', { n: selected.size })}
              {pre}<strong class="num">{selected.size}</strong>{post}{#if hiddenSelected > 0}<span class="hidden-sel">{t('bar.hiddenSelected', { h: hiddenSelected })}</span>{/if}
            {/if}
          </div>
          <div class="actions">
            {#if selected.size > 0}
              <button type="button" onclick={() => selected.clear()} disabled={busy !== null}>{t('bar.deselect')}</button>
            {/if}
            <button type="button" class="danger" onclick={askUnsubscribe} disabled={busy !== null || selected.size === 0}>
              {selected.size > 0 ? t('bar.unsubscribeN', { n: selected.size }) : t('bar.unsubscribe')}
            </button>
          </div>
        </div>
      </section>
    </div>
  {:else}
    <div class="empty">
      {#if loading}
        <p class="muted">{t('empty.loading')}</p>
      {:else if cache}
        <img src={logo} alt="" width="56" height="56" />
        <h2>{t('empty.none.title')}</h2>
        <p class="muted">{t('empty.none.body')}</p>
        <button type="button" onclick={refresh} disabled={busy !== null}>{t('empty.none.button')}</button>
      {:else}
        <img src={logo} alt="" width="56" height="56" />
        <h2>{t('empty.first.title')}</h2>
        <p class="muted">{t('empty.first.body')}</p>
        <button type="button" class="primary big" onclick={refresh} disabled={busy !== null}>{t('empty.first.button')}</button>
      {/if}
    </div>
  {/if}
  </div>
</main>

{#if dialog}
  <Modal title={dialogTitle} onClose={closeDialog} closable={dialog !== 'progress'}>
    {#if dialog === 'confirm' && confirm}
      {@const c = confirm}
      <p>{t('confirm.undoNote')}</p>
      <p class="muted">{t('confirm.duration', { d: formatDuration(c.guides.length * 0.35 + 6) })}</p>
      {#if c.dotaRunning}
        <p class="warn">{t('confirm.dota')}</p>
      {/if}
    {:else if dialog === 'progress'}
      <div class="progress" role="status">
        <p>{progressText}</p>
        <div class="bar" class:indeterminate={!progress}><div class="bar-fill" style:width="{percent}%"></div></div>
        <p class="muted">{t('progress.noDota')}</p>
      </div>
    {:else if dialog === 'report' && report}
      {@const r = report}
      {#if r.outcome.aborted}
        <p class="warn">{t('report.aborted', { r: r.outcome.aborted })}</p>
      {/if}
      {#if failed.length > 0}
        <!-- 正文不列指南，只说怎么处理没成功的 -->
        <p class="muted">{t(r.kind === 'unsubscribe' ? 'report.failedNote' : 'report.failedNoteResub')}</p>
      {/if}
      {#if r.outcome.refreshError}
        <p class="warn">{t('report.refreshError', { e: r.outcome.refreshError })}</p>
      {/if}
      {#if r.kind === 'unsubscribe' && okCount > 0}
        <p class="muted">{t('report.undoHint')}</p>
      {:else if r.kind === 'subscribe' && okCount > 0 && failed.length === 0}
        <p class="muted">{t('report.backInList')}</p>
      {/if}
    {:else if dialog === 'error'}
      <p class="error-text" role="alert">{error}</p>
    {/if}

    {#snippet actions()}
      {#if dialog === 'confirm' && confirm}
        <!-- 默认焦点给“返回”，免得回车直接取消订阅 -->
        <button type="button" onclick={() => (confirm = null)} use:focusOnMount>{t('confirm.cancel')}</button>
        <button type="button" class="danger" onclick={doUnsubscribe}>{t('action.unsubscribe', { n: confirm.guides.length })}</button>
      {:else if dialog === 'report' && report}
        {#if report.kind === 'unsubscribe' && okCount > 0}
          <button type="button" onclick={undoReport}>{t('report.undo')}</button>
        {/if}
        <!-- 默认焦点给“确定”，免得回车误触撤销 -->
        <button type="button" class="primary" onclick={() => (report = null)} use:focusOnMount>{t('common.ok')}</button>
      {:else if dialog === 'error'}
        <button type="button" class="primary" onclick={() => (error = null)} use:focusOnMount>{t('common.ok')}</button>
      {/if}
    {/snippet}
  </Modal>
{/if}

{#if askQuit}
  <Modal title={t('quit.title')} onClose={() => (askQuit = false)}>
    <p>{t('quit.body')}</p>
    {#snippet actions()}
      <button type="button" onclick={() => (askQuit = false)} use:focusOnMount>{t('quit.wait')}</button>
      <button type="button" class="danger" onclick={() => quitApp()}>{t('quit.confirm')}</button>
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
    height: var(--titlebar-h);
    flex-shrink: 0;
    padding: 0 0 0 20px;
    user-select: none;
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
  .page {
    flex: 1;
    min-height: 0;
    display: flex;
    flex-direction: column;
  }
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
  /* 右上角切换语言 */
  .lang { display: flex; margin-right: 12px; }
  .lang button {
    padding: 3px 10px;
    font-size: 12.5px;
    color: var(--muted);
    background: transparent;
  }
  .lang button:first-child { border-radius: var(--radius) 0 0 var(--radius); }
  .lang button:last-child { margin-left: -1px; border-radius: 0 var(--radius) var(--radius) 0; }
  .lang button[aria-pressed='true'] {
    position: relative;
    border-color: var(--gold);
    color: var(--gold);
    font-weight: 600;
  }
  button.refresh {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    flex-shrink: 0;
    align-self: center;
  }
  button.refresh svg { width: 14px; height: 14px; fill: none; stroke: currentColor; stroke-width: 1.6; }
  .grow { flex: 1; }
  .hidden-sel { color: var(--warn-text); }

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
    align-items: center;
    gap: 10px;
    min-height: 54px;
    padding: 14px 0 10px;
  }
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
</style>
