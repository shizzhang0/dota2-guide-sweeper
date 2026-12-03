/**
 * 现在打开着哪些对话框（按打开顺序）。
 * 对话框不用 showModal()：那样标题栏（拖动窗口、最小化、关闭）也会点不了。
 * 改成普通 <dialog> 加自己画的遮罩，标题栏下面的页面用 inert 挡住。
 */
import { untrack } from 'svelte'

let stack = $state<number[]>([])
let nextId = 0

export const modals = {
  get open() {
    return stack.length > 0
  },
}

/**
 * 对话框打开时调用。isTop 判断它是不是最上面那个（Esc 只关最上面的）；
 * close 在对话框关掉时调用。
 */
export function trackModal(): { isTop: () => boolean; close: () => void } {
  const id = nextId++
  // 在对话框的 $effect 里调用：不能让那个 effect 依赖 stack，否则会自己触发自己
  untrack(() => stack.push(id))
  return {
    isTop: () => stack[stack.length - 1] === id,
    close: () => untrack(() => (stack = stack.filter((x) => x !== id))),
  }
}
