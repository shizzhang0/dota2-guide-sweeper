/**
 * 现在打开着几个对话框。
 * 对话框不用 showModal()：那样标题栏（拖动窗口、最小化、关闭）也会点不了。
 * 改成普通 <dialog> 加自己画的遮罩，标题栏下面的页面用 inert 挡住。
 */
import { untrack } from 'svelte'

let count = $state(0)

export const modals = {
  get open() {
    return count > 0
  },
}

/** 对话框打开时调用，返回关闭时要调的函数 */
export function trackModal(): () => void {
  // 在对话框的 $effect 里调用：不能让那个 effect 依赖 count，否则会自己触发自己
  untrack(() => count++)
  return () => {
    untrack(() => count--)
  }
}
