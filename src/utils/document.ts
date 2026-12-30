/** 受支持的文档扩展名（小写、不带点），与文件对话框的过滤规则保持一致。 */
const DOCUMENT_EXTENSIONS = ['pdf', 'png', 'jpg', 'jpeg', 'tif', 'tiff']

/** 判断路径是否是应用支持的 PDF / 图片文档，用于拖拽选文件时的过滤。 */
export function isDocumentPath(path: string): boolean {
  const dot = path.lastIndexOf('.')
  if (dot < 0) return false
  return DOCUMENT_EXTENSIONS.includes(path.slice(dot + 1).toLowerCase())
}
