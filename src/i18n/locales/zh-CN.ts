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
      exited: '引擎已退出，请重启应用',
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
      loadHistoryFailed: '加载历史记录失败：{message}',
      historyCacheMissing:
        '这条历史记录的结果缓存已不存在（可能已被清理），可直接重新比对',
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
    history: {
      title: '比对历史',
      hint: '最近的比对记录只保存在本机',
      refresh: '刷新',
      loading: '正在读取历史记录…',
      loadFailed: '读取历史记录失败：{message}',
      empty: '还没有比对记录',
      clear: '清除历史与缓存',
      clearTitle: '清除比对历史',
      clearConfirm:
        '将删除全部比对历史记录和页面图片缓存，此操作不可撤销。确定继续吗？',
      cancel: '取消',
      cleared: '已清除 {count} 条历史记录',
      clearFailed: '清除失败：{message}',
      load: '加载',
      loaded: '已加载到主窗口',
      openFailed: '加载失败：{message}',
      delete: '删除',
      deleteTitle: '删除历史记录',
      deleteConfirm:
        '将删除「{old} → {new}」这条记录及其页面缓存，确定吗？',
      deleted: '已删除该条历史记录',
      deleteFailed: '删除失败：{message}',
      success: '完成',
      failed: '失败',
      pages: '页数 {old} → {new}',
      diffs: '{count} 处差异',
      cache: '页面缓存占用 {size}',
      cachePath: '缓存目录：{path}',
      kind: {
        pdf: 'PDF',
        image: '图片',
      },
    },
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
