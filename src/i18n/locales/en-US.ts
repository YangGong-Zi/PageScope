import type { MessageSchema } from './zh-CN'

/**
 * English messages.
 *
 * `satisfies` 保证 key 集合与 zh-CN 完全一致：漏翻、多余的 key 都会编译失败。
 * `total` 使用 vue-i18n 的复数语法（单数 | 复数）。
 */
export default {
  app: {
    subtitle: 'PDF & Image Diff',
    engine: {
      connecting: 'Connecting to engine…',
      dev: 'Engine :{port} (dev)',
      prod: 'Engine :{port} (pid {pid})',
    },
    file: {
      pickOld: 'Choose the old document',
      pickNew: 'Choose the new document',
      oldLabel: 'Old',
      newLabel: 'New',
      pickShort: 'Choose document',
      clear: 'Clear',
    },
    action: {
      start: 'Start comparison',
      running: 'Comparing {percent}%',
      swap: 'Swap documents',
    },
    menu: {
      label: 'More actions',
      clear: 'Clear selection',
      sampleData: 'Sample data',
    },
    error: {
      compareFailed: 'Comparison failed',
      mixedTypes: 'Mixing PDF and image files is not supported yet. Please choose two files of the same type.',
    },
  },
  diff: {
    empty: 'No comparison yet — choose two documents and click “Start comparison”.',
    imageRegion: 'Image difference region',
    oldFallback: 'Original document',
    newFallback: 'Compared document',
    type: {
      added: 'Added',
      removed: 'Removed',
      modified: 'Modified',
      reference: 'Reference',
    },
    overview: {
      title: 'Comparison result',
      total: '{count} difference | {count} differences',
      added: 'Added: {count}',
      modified: 'Modified: {count}',
      deleted: 'Deleted: {count}',
      original: 'Original',
      revised: 'Revised',
      noContent: '(No matching content)',
    },
    pagePlaceholder: 'Page',
  },
  dialog: {
    filters: {
      documents: 'Documents',
      pdf: 'PDF',
      images: 'Images',
    },
  },
  error: {
    engineNotReady: 'The engine is not ready yet. Please try again shortly.',
  },
  settings: {
    title: 'Settings',
    open: 'Settings',
    themeHint: 'Follow system, light, or dark',
    localeHint: 'Interface display language',
    shortcutHint: 'Shortcut {keys}',
    done: 'Done',
  },
  locale: {
    label: 'Language',
    zhCN: '简体中文',
    enUS: 'English',
  },
  theme: {
    label: 'Theme',
    system: 'Follow system',
    light: 'Light',
    dark: 'Dark',
  },
} satisfies MessageSchema
