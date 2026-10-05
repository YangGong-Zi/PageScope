/**
 * 把任意 catch 到的值压成一行可展示的文案。
 *
 * 不能只判断 `e instanceof Error`：
 *   - Tauri 的 invoke 失败时，Rust 侧的错误被 serde 序列化成 **字符串** 丢给前端
 *     （见 tauri/src/ipc/mod.rs 的 InvokeError::from_error → Value::String），
 *     这种值不是 Error 实例，走 String(e) 会得到 "[object Object]" 之类的东西；
 * 所以按「Error → 字符串 → 带 message 的对象 → JSON」逐级降级。
 */
export function errorMessage(e: unknown): string {
  if (e instanceof Error) return e.message
  if (typeof e === 'string') return e
  if (e && typeof e === 'object') {
    const msg = (e as { message?: unknown }).message
    if (typeof msg === 'string' && msg) return msg
    try {
      return JSON.stringify(e)
    } catch {
      return String(e)
    }
  }
  return String(e)
}
