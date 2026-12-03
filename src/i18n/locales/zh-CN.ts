/**
 * 简体中文文案 —— 所有语言的源文件。
 *
 * 新增 key 时先加在这里；en-US.ts 用 MessageSchema 做类型约束，
 * 漏翻或拼错 key 会在 `vue-tsc` 阶段直接报错。
 */
const messages = {
  app: {
    subtitle: 'PDF 与图片差异比对',
    engine: {
      connecting: '引擎连接中…',
      dev: '引擎 :{port}（开发）',
      prod: '引擎 :{port}（pid {pid}）',
    },
    file: {
      pickOld: '选择旧版文档',
      pickNew: '选择新版文档',
      oldLabel: '旧版',
      newLabel: '新版',
      pickShort: '选择文档',
      clear: '清除',
    },
    action: {
      start: '开始比对',
      running: '比对中 {percent}%',
      swap: '交换文档',
    },
    menu: {
      label: '更多操作',
      clear: '清空选择',
      sampleData: '示例数据',
    },
    error: {
      compareFailed: '比对失败',
      mixedTypes: '暂不支持 PDF 与图片混合比对，请选择同类型的两个文件',
    },
  },
  diff: {
    empty: '还没有比对结果——选择两份文档后点「开始比对」',
    imageRegion: '图像差异区域',
    oldFallback: '原文档',
    newFallback: '对比文档',
    type: {
      added: '新增',
      removed: '删除',
      modified: '修改',
      reference: '参考',
    },
    overview: {
      title: '对比结果',
      total: '共 {count} 个差异',
      added: '新增：{count}',
      modified: '修改：{count}',
      deleted: '删除：{count}',
      original: '原文档',
      revised: '新版',
      noContent: '（无对应内容）',
    },
    pagePlaceholder: '页码',
  },
  dialog: {
    filters: {
      documents: '文档',
      pdf: 'PDF',
      images: '图片',
    },
  },
  error: {
    engineNotReady: '引擎尚未就绪，请稍候重试',
  },
  settings: {
    title: '设置',
    open: '设置',
    themeHint: '跟随系统或手动选择',
    localeHint: '界面显示语言',
    shortcutHint: '快捷键 {keys}',
    done: '完成',
  },
  locale: {
    label: '语言',
    zhCN: '简体中文',
    enUS: 'English',
  },
  theme: {
    label: '主题',
    system: '跟随系统',
    light: '浅色',
    dark: '深色',
  },
}

export default messages
export type MessageSchema = typeof messages
