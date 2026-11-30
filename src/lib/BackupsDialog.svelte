<script lang="ts">
  import { onMount } from 'svelte'
  import { SvelteSet } from 'svelte/reactivity'
  import Modal from './Modal.svelte'
  import { listBackups, loadBackup } from './api'
  import { formatDateTime } from './format'
  import { heroName } from './heroes'
  import type { Account, BackupFile, BackupInfo, Guide } from './types'

  let {
    subscribedIds,
    currentAccount,
    onRestore,
    onClose,
  }: {
    /** 当前订阅列表里的 id，用来标出哪些已经订阅回来了 */
    subscribedIds: ReadonlySet<number>
    /** 当前列表所属账号，用来标出别的账号的备份 */
    currentAccount: Account | null
    /** account：备份所属账号的 SteamID64，后端会核对当前登录的是不是这个账号 */
    onRestore: (guides: Guide[], account: string | null) => void
    onClose: () => void
  } = $props()

  const otherAccount = (a: Account | null) => !!a && !!currentAccount && a.steamId !== currentAccount.steamId

  let backups = $state<BackupInfo[] | null>(null)
  let current = $state<string | null>(null)
  let file = $state<BackupFile | null>(null)
  let error = $state<string | null>(null)
  const checked = new SvelteSet<number>()

  onMount(async () => {
    try {
      backups = await listBackups()
      if (backups.length) await open(backups[0].name)
    } catch (e) {
      error = String(e)
    }
  })

  async function open(name: string) {
    current = name
    error = null
    try {
      file = await loadBackup(name)
      checked.clear()
      // 默认只勾当前不在订阅里的
      file.guides.filter((g) => !subscribedIds.has(g.id)).forEach((g) => checked.add(g.id))
    } catch (e) {
      file = null
      error = String(e)
    }
  }

  const missing = $derived(file ? file.guides.filter((g) => !subscribedIds.has(g.id)) : [])

  function toggleAll() {
    if (checked.size === missing.length) checked.clear()
    else missing.forEach((g) => checked.add(g.id))
  }

  function restore() {
    if (!file) return
    onRestore(
      file.guides.filter((g) => checked.has(g.id)),
      file.account?.steamId ?? null,
    )
  }
</script>

<Modal title="备份与恢复" wide {onClose}>
  <p class="hint">每次批量取消订阅前都会自动备份。误删了的话，在这里勾选后重新订阅。</p>
  {#if error}<div class="error-box spaced" role="alert">{error}</div>{/if}

  {#if backups && backups.length === 0}
    <div class="empty">还没有备份。执行过一次取消订阅后，这里就会出现。</div>
  {:else if backups}
    <div class="layout">
      <ul class="list">
        {#each backups as b (b.name)}
          <li>
            <button type="button" class:on={current === b.name} onclick={() => open(b.name)}>
              <span class="when">
                {formatDateTime(b.createdAt)}
                {#if otherAccount(b.account)}<span class="other">账号：{b.account?.name}</span>{/if}
              </span>
              <span class="muted">{b.count} 条</span>
            </button>
          </li>
        {/each}
      </ul>

      <div class="detail">
        {#if file}
          {#if otherAccount(file.account)}
            <div class="error-box spaced">
              这份备份属于账号「{file.account?.name}」，和当前列表的账号不一致。要恢复的话，请先在 Steam 里切换到那个账号并刷新列表。
            </div>
          {/if}
          <div class="detail-head">
            <label class="check">
              <input
                type="checkbox"
                checked={missing.length > 0 && checked.size === missing.length}
                indeterminate={checked.size > 0 && checked.size < missing.length}
                disabled={missing.length === 0}
                onchange={toggleAll}
              />
              未订阅的 {missing.length} 条
            </label>
            <span class="muted">已订阅回来的 {file.guides.length - missing.length} 条不能再选</span>
          </div>
          <div class="rows">
            {#each file.guides as g (g.id)}
              {@const back = subscribedIds.has(g.id)}
              <label class="row" class:back>
                <input
                  type="checkbox"
                  disabled={back}
                  checked={checked.has(g.id)}
                  onchange={() => (checked.has(g.id) ? checked.delete(g.id) : checked.add(g.id))}
                />
                <span class="hero" title={g.hero ?? undefined}>{g.hero ? heroName(g.hero) : '—'}</span>
                <span class="title" title={g.title}>{g.title}</span>
                <span class="status">{back ? '已订阅' : '未订阅'}</span>
              </label>
            {/each}
          </div>
        {/if}
      </div>
    </div>
  {/if}

  {#snippet actions()}
    <button type="button" onclick={onClose}>关闭</button>
    <button type="button" class="primary" disabled={checked.size === 0 || otherAccount(file?.account ?? null)} onclick={restore}>
      重新订阅{checked.size ? ` ${checked.size} 条` : ''}
    </button>
  {/snippet}
</Modal>

<style>
  .hint { margin: 0 0 14px; color: var(--muted); }
  .spaced { margin-bottom: 12px; }
  .empty { padding: 40px 0; text-align: center; color: var(--muted); }
  .layout {
    display: grid;
    grid-template-columns: 210px 1fr;
    gap: 16px;
    height: min(440px, calc(100vh - 280px));
  }
  .list {
    margin: 0;
    padding: 0 10px 0 0;
    list-style: none;
    overflow-y: auto;
    border-right: 1px solid var(--line);
  }
  .list button {
    display: flex;
    justify-content: space-between;
    align-items: center;
    width: 100%;
    margin-bottom: 4px;
    padding: 7px 10px;
    border-color: transparent;
    background: transparent;
    text-align: left;
  }
  .list button.on {
    border-color: transparent;
    background: var(--sel-bg);
    box-shadow: inset 3px 0 0 var(--gold);
  }
  .when { display: flex; flex-direction: column; min-width: 0; font-variant-numeric: tabular-nums; }
  .other { font-size: 11px; color: var(--danger-text); overflow: hidden; text-overflow: ellipsis; }
  .detail { display: flex; flex-direction: column; min-height: 0; }
  .detail-head {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 0 4px 8px;
    border-bottom: 1px solid var(--line);
  }
  .rows { flex: 1; overflow-y: auto; }
  .row, .check {
    display: flex;
    align-items: center;
    gap: 10px;
    cursor: pointer;
  }
  .row {
    padding: 7px 4px;
    border-bottom: 1px solid var(--line-soft);
  }
  .row:hover { background: var(--hover); }
  .row.back { color: var(--faint); cursor: default; }
  .row.back:hover { background: none; }
  .hero { width: 120px; flex-shrink: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; color: var(--muted); }
  .title { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .status { width: 56px; flex-shrink: 0; text-align: right; font-size: 12px; color: var(--muted); }
  .row:not(.back) .status { color: var(--gold); }
  .muted { color: var(--muted); font-size: 12px; }
</style>
