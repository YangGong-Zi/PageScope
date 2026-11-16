/** 同时兼容 POSIX 的 `/` 和 Windows 的 `\`。 */
export const basename = (path: string): string => path.split(/[\\/]/).pop() || path
