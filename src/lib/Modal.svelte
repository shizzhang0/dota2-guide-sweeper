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
  dialog::backdrop { background: rgb(5 7 10 / 0.65); }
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
