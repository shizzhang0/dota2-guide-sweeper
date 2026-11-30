<script lang="ts">
  import { onMount } from 'svelte'
  import Modal from './Modal.svelte'
  import { isSteamRunning, launchSteam, steamReady } from './api'

  let {
    actionLabel,
    onReady,
    onCancel,
  }: {
    /** 用户刚才要做的操作，如“刷新列表”，Steam 就绪后会自动继续 */
    actionLabel: string
    onReady: () => void
    onCancel: () => void
  } = $props()

  const POLL_MS = 2000
  /** 等这么久还没就绪就提示一下（用户可能卡在登录窗口） */
  const PATIENCE_SEC = 120

  /** idle：还没点启动；starting：已启动、等进程出现；login：进程在了、等登录 */
  let phase = $state<'idle' | 'starting' | 'login'>('idle')
  let launchError = $state<string | null>(null)
  let waitedSec = $state(0)
  let launching = $state(false)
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
          } catch {
            // 还没登录好，继续等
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

<Modal title="需要先打开 Steam" onClose={onCancel}>
  {#if phase === 'idle'}
    <p>“{actionLabel}”要通过 Steam 客户端操作，但 Steam 现在没有运行。</p>
    <p class="muted">点“启动 Steam”，登录好后会自动继续。你自己打开 Steam 也可以，这里会自动发现。</p>
  {:else}
    <div class="waiting" role="status">
      <span class="spinner" aria-hidden="true"></span>
      <div>
        {#if phase === 'starting'}
          正在启动 Steam…
        {:else}
          等待 Steam 登录…
        {/if}
        <span class="muted">{waitedSec} 秒</span>
      </div>
    </div>
    <p class="muted">
      {#if phase === 'login'}
        如果弹出了 Steam 登录窗口，请在那里登录。登录好后会自动继续“{actionLabel}”。
      {:else}
        Steam 启动后会自动最小化到托盘。
      {/if}
    </p>
    {#if waitedSec >= PATIENCE_SEC}
      <p class="warn">
        已经等了 {Math.floor(waitedSec / 60)} 分钟。请看看 Steam 是否卡在登录窗口、是否处于离线模式，或者网络是否正常。
      </p>
    {/if}
  {/if}
  {#if launchError}<p class="error" role="alert">{launchError}</p>{/if}

  {#snippet actions()}
    <button type="button" onclick={onCancel}>取消</button>
    {#if phase === 'idle'}
      <!-- 这里的主要操作就是启动，回车直接启动 -->
      <!-- svelte-ignore a11y_autofocus -->
      <button type="button" class="primary" onclick={launch} disabled={launching} autofocus>
        {launching ? '正在启动…' : '启动 Steam'}
      </button>
    {/if}
  {/snippet}
</Modal>

<style>
  p { margin: 0 0 8px; }
  .muted { color: var(--text-muted); }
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
    border: 2px solid var(--border);
    border-top-color: var(--accent);
    border-radius: 50%;
    animation: spin 0.8s linear infinite;
    flex-shrink: 0;
  }
  @keyframes spin { to { transform: rotate(360deg); } }
  @media (prefers-reduced-motion: reduce) {
    .spinner { animation-duration: 2.4s; }
  }
  .warn, .error {
    padding: 8px 10px;
    border-radius: 6px;
  }
  .warn { background: var(--warn-bg); color: var(--warn-text); }
  .error { background: var(--danger-bg); color: var(--danger-text); }
</style>
