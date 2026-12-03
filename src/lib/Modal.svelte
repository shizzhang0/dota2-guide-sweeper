<script lang="ts">
  import type { Snippet } from 'svelte'
  import { trackModal } from './modals.svelte'

  let {
    title,
    onClose,
    closable = true,
    wide = false,
    children,
    actions,
  }: {
    title: string
    onClose: () => void
    /** 执行中不允许关闭（Esc 和点遮罩都无效） */
    closable?: boolean
    wide?: boolean
    children: Snippet
    actions?: Snippet
  } = $props()

  let dialog: HTMLDialogElement
  /** 同时可能叠着两个框（比如确认退出叠在进度上），标题 id 要各不相同 */
  const uid = $props.id()
  const titleId = `${uid}-title`

  // 不用 showModal()，免得标题栏也被挡住（见 modals.svelte.ts）
  let entry: ReturnType<typeof trackModal> | null = null
  $effect(() => {
    const m = trackModal()
    entry = m
    dialog.show()
    return () => {
      dialog.close()
      m.close()
      entry = null
    }
  })

  // 听整个窗口的按键：焦点不在对话框里（比如点了遮罩、标题栏）时 Esc 也能关
  function onKey(e: KeyboardEvent) {
    if (e.key !== 'Escape' || !entry?.isTop()) return
    e.preventDefault()
    if (closable) onClose()
  }
</script>

<svelte:window onkeydown={onKey} />

<!-- 遮罩从标题栏下面开始，标题栏一直能拖动、最小化、关闭 -->
<div class="backdrop" aria-hidden="true"></div>
<dialog bind:this={dialog} class:wide aria-modal="true" aria-labelledby={titleId}>
  <h2 id={titleId}>{title}</h2>
  <div class="content">{@render children()}</div>
  {#if actions}
    <div class="actions">{@render actions()}</div>
  {/if}
</dialog>

<style>
  .backdrop {
    position: fixed;
    inset: var(--titlebar-h) 0 0;
    z-index: 40;
    background: rgb(5 7 10 / 0.65);
  }
  dialog {
    position: fixed;
    inset: var(--titlebar-h) 0 0;
    z-index: 41;
    height: fit-content;
    margin: auto;
    width: min(520px, calc(100vw - 48px));
    max-height: calc(100vh - var(--titlebar-h) - 48px);
    padding: 0;
    border: 1px solid var(--line);
    border-top: 2px solid var(--gold);
    border-radius: var(--radius);
    background: var(--raised);
    color: var(--ink);
    box-shadow: 0 18px 50px rgb(0 0 0 / 0.55);
    display: flex;
    flex-direction: column;
  }
  dialog:not([open]) { display: none; }
  dialog.wide { width: min(880px, calc(100vw - 48px)); }
  h2 {
    margin: 0;
    padding: 18px 22px 12px;
    font-size: 18px;
    font-weight: 600;
  }
  .content {
    flex: 1;
    min-height: 0;
    overflow: auto;
    padding: 0 22px;
  }
  .actions {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
    margin-top: 14px;
    padding: 12px 22px;
    border-top: 1px solid var(--line);
    background: var(--surface);
  }
</style>
