/**
 * 桌面通道 —— 文件对话框。
 *
 * ⚠️ 边界铁律：这里**只返回路径**，不读文件内容。
 *    读文件、解析 PDF 一律由 Python 做。
 *    Rust 一旦开始碰业务数据，服务器部署版就会缺功能，两份代码开始分叉。
 */
import { open } from '@tauri-apps/plugin-dialog'

const DOC_FILTERS = [
  { name: '文档', extensions: ['pdf', 'png', 'jpg', 'jpeg', 'tif', 'tiff'] },
  { name: 'PDF', extensions: ['pdf'] },
  { name: '图片', extensions: ['png', 'jpg', 'jpeg', 'tif', 'tiff'] },
]

/** 选一个文档，返回绝对路径；用户取消返回 null。 */
export async function pickDocument(title: string): Promise<string | null> {
  const selected = await open({
    title,
    multiple: false,
    directory: false,
    filters: DOC_FILTERS,
  })
  return typeof selected === 'string' ? selected : null
}
