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
      exited: 'Engine exited. Please restart the app.',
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
      loadHistoryFailed: 'Failed to load history record: {message}',
      historyCacheMissing:
        'The cached result for this history record no longer exists (it may have been cleared). You can run the comparison again.',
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
    history: {
      title: 'Comparison history',
      hint: 'Recent comparisons are stored only on this device',
      refresh: 'Refresh',
      loading: 'Loading history…',
      loadFailed: 'Failed to load history: {message}',
      empty: 'No comparisons yet',
      clear: 'Clear history & cache',
      clearTitle: 'Clear comparison history',
      clearConfirm:
        'This will delete all comparison history and cached page images. It cannot be undone. Continue?',
      cancel: 'Cancel',
      cleared: 'Cleared {count} history record(s)',
      clearFailed: 'Failed to clear history: {message}',
      load: 'Open',
      loaded: 'Loaded in the main window',
      openFailed: 'Failed to load: {message}',
      delete: 'Delete',
      deleteTitle: 'Delete history record',
      deleteConfirm:
        'This will delete “{old} → {new}” and its cached page images. Continue?',
      deleted: 'History record deleted',
      deleteFailed: 'Failed to delete: {message}',
      success: 'Done',
      failed: 'Failed',
      pages: 'Pages {old} → {new}',
      diffs: '{count} difference(s)',
      cache: 'Page cache: {size}',
      cachePath: 'Cache folder: {path}',
      kind: {
        pdf: 'PDF',
        image: 'Image',
      },
    },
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
