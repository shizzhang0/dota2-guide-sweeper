<script lang="ts">
  import { isTauri } from '@tauri-apps/api/core'
  import { getCurrentWindow } from '@tauri-apps/api/window'
  import { t } from './i18n.svelte'

  // 在浏览器里调界面时没有窗口，不显示这几个按钮
  const win = isTauri() ? getCurrentWindow() : null
  let maximized = $state(false)

  $effect(() => {
    if (!win) return
    const sync = () => win.isMaximized().then((m) => (maximized = m))
    sync()
    const off = win.onResized(sync)
    return () => {
      off.then((f) => f())
    }
  })
</script>

{#if win}
  <div class="controls">
    <button type="button" aria-label={t('window.minimize')} title={t('window.minimize')} onclick={() => win.minimize()}>
      <svg viewBox="0 0 10 10" aria-hidden="true"><path d="M0 5.5h10" /></svg>
    </button>
    <button
      type="button"
      aria-label={maximized ? t('window.restore') : t('window.maximize')}
      title={maximized ? t('window.restore') : t('window.maximize')}
      onclick={() => win.toggleMaximize()}
    >
      {#if maximized}
        <svg viewBox="0 0 10 10" aria-hidden="true"><path d="M2.5 2.5V.5h7v7h-2M.5 2.5h7v7h-7z" /></svg>
      {:else}
        <svg viewBox="0 0 10 10" aria-hidden="true"><path d="M.5.5h9v9h-9z" /></svg>
      {/if}
    </button>
    <button type="button" class="close" aria-label={t('window.close')} title={t('window.close')} onclick={() => win.close()}>
      <svg viewBox="0 0 10 10" aria-hidden="true"><path d="M.5.5l9 9M9.5.5l-9 9" /></svg>
    </button>
  </div>
{/if}

<style>
  .controls { display: flex; align-self: stretch; }
  button {
    display: grid;
    place-items: center;
    width: 46px;
    height: 100%;
    padding: 0;
    border: 0;
    border-radius: 0;
    background: transparent;
    color: var(--muted);
  }
  button:hover { background: var(--hover); color: var(--ink); }
  button.close:hover { background: #c42b1c; color: #fff; }
  svg { width: 10px; height: 10px; fill: none; stroke: currentColor; stroke-width: 1; shape-rendering: crispEdges; }
</style>
