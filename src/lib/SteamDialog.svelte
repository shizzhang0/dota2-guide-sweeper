<script lang="ts">
  import { onMount } from 'svelte'
  import Modal from './Modal.svelte'
  import { errorCode, errorText, isSteamRunning, launchSteam, quitApp, steamNotReady, steamReady } from './api'
  import { t } from './i18n.svelte'

  let {
    actionLabel,
    onReady,
  }: {
    /** 用户刚才要做的操作，如“刷新列表”，Steam 就绪后会自动继续；null 表示刚打开软件 */
    actionLabel: string | null
    onReady: () => void
  } = $props()

  // 工具离了 Steam 什么也做不了，所以这里只有“启动 Steam”和“退出”，Esc 也关不掉
  let quitting = $state(false)
  async function quit() {
    quitting = true
    await quitApp()
  }

  const continueText = $derived(actionLabel ? t('steam.continueAction', { a: actionLabel }) : t('steam.continueRefresh'))

  const POLL_MS = 2000
  /** 等这么久还没就绪就提示一下（用户可能卡在登录窗口） */
  const PATIENCE_SEC = 120

  /** idle：还没点启动；starting：已启动、等进程出现；login：进程在了、等登录 */
  let phase = $state<'idle' | 'starting' | 'login'>('idle')
  let launchError = $state<string | null>(null)
  let waitedSec = $state(0)
  let launching = $state(false)
  /** 进程在运行时最近一次连 Steam 的错误；登录好之前一直在变 */
  let lastError = $state<unknown>(null)
  /** 开始等待的时刻（点了启动，或发现用户自己打开了 Steam） */
  let since = Date.now()

  onMount(() => {
    // 一打开就开始轮询：用户自己手动打开 Steam 也能自动继续
    let stopped = false
    ;(async () => {
      while (!stopped) {
        if (phase !== 'idle') waitedSec = Math.floor((Date.now() - since) / 1000)
        if (await isSteamRunning()) {
          if (phase !== 'login') {
            if (phase === 'idle') since = Date.now()
            phase = 'login'
          }
          try {
            await steamReady()
            if (!stopped) onReady()
            return
          } catch (e) {
            // 还没登录好，继续等；记下原因，等太久时说明一下
            lastError = e
          }
        }
        await new Promise((r) => setTimeout(r, POLL_MS))
      }
    })()
    return () => (stopped = true)
  })

  async function launch() {
    launching = true
    launchError = null
    try {
      await launchSteam()
      since = Date.now()
      phase = 'starting'
      waitedSec = 0
    } catch (e) {
      launchError = String(e)
    } finally {
      launching = false
    }
  }
</script>

<Modal title={t('steam.title')} onClose={() => {}} closable={false}>
  {#if phase === 'idle'}
    {#if actionLabel}
      <p>{t('steam.notRunningAction', { a: actionLabel })}</p>
    {:else}
      <p>{t('steam.notRunning')}</p>
    {/if}
    <p class="muted">{t('steam.hint', { c: continueText })}</p>
  {:else}
    <div class="waiting" role="status">
      <span class="spinner" aria-hidden="true"></span>
      <div>
        {#if phase === 'starting'}
          {t('steam.starting')}
        {:else}
          {t('steam.waitingLogin')}
        {/if}
        <span class="muted">{t('steam.seconds', { n: waitedSec })}</span>
      </div>
    </div>
    <p class="muted">
      {#if phase === 'login'}
        {t('steam.loginHint', { c: continueText })}
      {:else}
        {t('steam.trayHint')}
      {/if}
    </p>
    {#if waitedSec >= PATIENCE_SEC}
      <p class="warn">
        {#if phase === 'login' && errorCode(lastError) === 'steamUnavailable'}
          <!-- 进程在、却一直连不上：多半不是没登录，而是权限不一致或 Steam 在更新 -->
          {t('steam.cannotConnect', { m: Math.floor(waitedSec / 60) })}
        {:else}
          {t('steam.slow', { m: Math.floor(waitedSec / 60) })}
        {/if}
      </p>
      {#if phase === 'login' && lastError}
        <p class="muted detail">{t('steam.lastError', { e: errorText(lastError) })}</p>
      {/if}
    {/if}
    {#if lastError && !steamNotReady(lastError)}
      <!-- 不是“还没就绪”的错误（比如 Steam 组件加载失败），等下去也不会好，直接显示 -->
      <p class="error-box" role="alert">{errorText(lastError)}</p>
    {/if}
  {/if}
  {#if launchError}<p class="error-box" role="alert">{launchError}</p>{/if}

  {#snippet actions()}
    <button type="button" onclick={quit} disabled={quitting}>{t('steam.quit')}</button>
    {#if phase === 'idle'}
      <!-- 这里的主要操作就是启动，回车直接启动 -->
      <!-- svelte-ignore a11y_autofocus -->
      <button type="button" class="primary" onclick={launch} disabled={launching} autofocus>
        {launching ? t('steam.launching') : t('steam.launch')}
      </button>
    {/if}
  {/snippet}
</Modal>

<style>
  p { margin: 0 0 10px; }
  .muted { color: var(--muted); }
  .detail { font-size: 12px; overflow-wrap: anywhere; }
  .waiting {
    display: flex;
    align-items: center;
    gap: 10px;
    margin-bottom: 10px;
    font-size: 15px;
  }
  .waiting .muted { margin-left: 6px; font-size: 13px; font-variant-numeric: tabular-nums; }
  .spinner {
    width: 18px;
    height: 18px;
    border: 2px solid var(--line);
    border-top-color: var(--gold);
    border-radius: 50%;
    animation: spin 0.8s linear infinite;
    flex-shrink: 0;
  }
  @keyframes spin { to { transform: rotate(360deg); } }
  @media (prefers-reduced-motion: reduce) {
    .spinner { animation-duration: 2.4s; }
  }
</style>
