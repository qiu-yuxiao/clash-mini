export type AsyncTask<T> = () => Promise<T>

/**
 * 模块级异步串行队列：同一资源的所有变更按 FIFO 顺序依次执行，
 * 避免多个 hook 实例或连续操作并发读写产生竞态与旧值覆盖。
 */
export const createSerialQueue = () => {
  let tail: Promise<void> = Promise.resolve()

  return <T>(task: AsyncTask<T>): Promise<T> => {
    const run = tail.then(task, task)
    tail = run.then(
      () => undefined,
      () => undefined,
    )
    return run
  }
}
