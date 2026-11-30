<script lang="ts">
  import type { Snippet } from 'svelte'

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

  $effect(() => {
    dialog.showModal()
    return () => dialog.close()
  })

  function onCancel(e: Event) {
    e.preventDefault()
    if (closable) onClose()
  }
</script>

<dialog bind:this={dialog} class:wide oncancel={onCancel} aria-labelledby="modal-title">
  <h2 id="modal-title">{title}</h2>
  <div class="content">{@render children()}</div>
  {#if actions}
    <div class="actions">{@render actions()}</div>
  {/if}
</dialog>

<style>
  dialog {
    width: min(520px, calc(100vw - 48px));
    max-height: calc(100vh - 64px);
    padding: 20px 22px 16px;
    border: 1px solid var(--border);
    border-radius: 10px;
    background: var(--surface);
    color: var(--text);
    box-shadow: 0 12px 40px rgb(0 0 0 / 0.25);
    display: flex;
    flex-direction: column;
  }
  dialog:not([open]) { display: none; }
  dialog.wide { width: min(880px, calc(100vw - 48px)); }
  dialog::backdrop { background: rgb(0 0 0 / 0.4); }
  h2 {
    margin: 0 0 12px;
    font-size: 16px;
  }
  .content {
    flex: 1;
    min-height: 0;
    overflow: auto;
  }
  .actions {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
    margin-top: 16px;
  }
</style>
