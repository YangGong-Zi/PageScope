<template>
  <el-config-provider :locale="elementLocale">
    <main class="settings-page">
      <section class="setting-row">
        <div class="setting-row__label">
          <span class="setting-row__title">{{ t('theme.label') }}</span>
          <span class="setting-row__hint">{{ t('settings.themeHint') }}</span>
        </div>
        <el-radio-group
          :model-value="themeMode"
          class="setting-row__control"
          @change="onThemeChange"
        >
          <el-radio-button
            v-for="item in THEME_OPTIONS"
            :key="item.value"
            :value="item.value"
          >
            <el-icon><component :is="item.icon" /></el-icon>
            <span>{{ t(item.labelKey) }}</span>
          </el-radio-button>
        </el-radio-group>
      </section>

      <section class="setting-row">
        <div class="setting-row__label">
          <span class="setting-row__title">{{ t('locale.label') }}</span>
          <span class="setting-row__hint">{{ t('settings.localeHint') }}</span>
        </div>
        <el-radio-group
          :model-value="locale"
          class="setting-row__control"
          @change="onLocaleChange"
        >
          <el-radio-button
            v-for="item in LOCALE_OPTIONS"
            :key="item.value"
            :value="item.value"
          >
            {{ t(item.labelKey) }}
          </el-radio-button>
        </el-radio-group>
      </section>

      <section class="setting-block">
        <div class="history-head">
          <div class="setting-row__label">
            <span class="setting-row__title">{{ t('settings.history.title') }}</span>
            <span class="setting-row__hint">{{ t('settings.history.hint') }}</span>
          </div>
          <div class="history-head__actions">
            <el-tooltip :content="t('settings.history.refresh')" placement="top">
              <el-button
                text
                circle
                size="small"
                :loading="historyLoading"
                :aria-label="t('settings.history.refresh')"
                @click="loadHistory"
              >
                <el-icon><Refresh /></el-icon>
              </el-button>
            </el-tooltip>
            <el-button
              type="danger"
              plain
              size="small"
              :loading="clearing"
              :disabled="!hasHistoryData"
              @click="onClearHistory"
            >
              {{ t('settings.history.clear') }}
            </el-button>
          </div>
        </div>

        <p v-if="historyError" class="history-error">{{ historyError }}</p>

        <div
          v-if="historyLoading && historyItems.length === 0"
          class="history-tip"
        >
          {{ t('settings.history.loading') }}
        </div>

        <div v-else-if="historyItems.length > 0" class="history-list">
          <article
            v-for="item in historyItems"
            :key="item.taskId"
            class="history-item"
          >
            <div class="history-item__head">
              <div class="history-item__files">
                <span class="history-item__name" :title="item.oldPath">
                  {{ item.oldName }}
                </span>
                <el-icon class="history-item__arrow" aria-hidden="true">
                  <Right />
                </el-icon>
                <span class="history-item__name" :title="item.newPath">
                  {{ item.newName }}
                </span>
              </div>
              <div class="history-item__actions">
                <el-tag
                  class="history-item__tag"
                  size="small"
                  effect="light"
                  :type="item.status === 'failed' ? 'danger' : 'success'"
                >
                  {{
                    item.status === 'failed'
                      ? t('settings.history.failed')
                      : t('settings.history.success')
                  }}
                </el-tag>
                <el-button
                  text
                  size="small"
                  type="primary"
                  @click="onLoadItem(item)"
                >
                  {{ t('settings.history.load') }}
                </el-button>
                <el-button
                  text
                  size="small"
                  type="danger"
                  @click="onDeleteItem(item)"
                >
                  {{ t('settings.history.delete') }}
                </el-button>
              </div>
            </div>

            <div class="history-item__meta">
              <span>{{ formatTime(item.createdAt) }}</span>
              <span class="history-item__dot">·</span>
              <span>{{ t(`settings.history.kind.${item.kind}`) }}</span>
              <span class="history-item__dot">·</span>
              <span>
                {{
                  t('settings.history.pages', {
                    old: item.pageCountOld,
                    new: item.pageCountNew,
                  })
                }}
              </span>
              <template v-if="item.status === 'success'">
                <span class="history-item__dot">·</span>
                <span>
                  {{ t('settings.history.diffs', { count: item.summary.totalDiffs }) }}
                </span>
              </template>
            </div>

            <p
              v-if="item.status === 'failed' && item.error"
              class="history-item__error"
            >
              {{ item.error }}
            </p>

            <p
              v-if="item.cachePath"
              class="history-item__cache"
              :title="item.cachePath"
            >
              {{ t('settings.history.cachePath', { path: item.cachePath }) }}
            </p>
          </article>
        </div>

        <el-empty
          v-else-if="!historyError"
          class="history-empty"
          :image-size="56"
          :description="t('settings.history.empty')"
        />

        <p
          v-if="cacheBytes > 0 || historyItems.length > 0"
          class="history-cache"
        >
          {{ t('settings.history.cache', { size: formatBytes(cacheBytes) }) }}
        </p>
      </section>
    </main>
  </el-config-provider>
</template>

<script setup lang="ts">
/**
 * 设置窗口 —— 独立 WebviewWindow（label: settings）。
 *
 * 与主窗口共享 localStorage 和主题/i18n 状态：
 * 改动会通过 Tauri 事件广播到其他窗口，立即生效。
 *
 * 比对历史与缓存都在 Python 侧，这里通过 HTTP 业务通道读写。
 */
import { computed, onMounted, ref, watch, type Component } from 'vue'
import { useI18n } from 'vue-i18n'
import { isTauri } from '@tauri-apps/api/core'
import { getCurrentWindow } from '@tauri-apps/api/window'
import { ElMessage, ElMessageBox } from 'element-plus'
import { Monitor, Moon, Refresh, Right, Sunny } from '@element-plus/icons-vue'
import { setThemeMode, themeMode, type ThemeMode } from '@/theme'
import { SUPPORTED_LOCALES, elementLocale, setLocale, type Locale } from '@/i18n'
import { clearHistory, deleteHistoryEntry, listHistory, type HistoryEntry } from '@/api/history'
import { requestLoadHistory } from '@/desktop/history'
import { errorMessage } from '@/utils/error'

const { t, locale } = useI18n()

/**
 * 原生标题栏不归 Vue 管：Rust 只在创建窗口时设置一次 title，
 * 之后在这里切语言必须主动同步，否则标题会一直停在打开时的语言。
 * 主窗口切语言时本窗口会收到 locale 事件，`locale` 变化同样触发这里。
 */
if (isTauri()) {
  watch(
    locale,
    () => {
      void getCurrentWindow()
        .setTitle(t('settings.title'))
        .catch(() => {
          // 权限缺失或平台不支持时忽略，页面本身不受影响
        })
    },
    { immediate: true },
  )
}

const THEME_OPTIONS: Array<{
  value: ThemeMode
  labelKey: string
  icon: Component
}> = [
  { value: 'system', labelKey: 'theme.system', icon: Monitor },
  { value: 'light', labelKey: 'theme.light', icon: Sunny },
  { value: 'dark', labelKey: 'theme.dark', icon: Moon },
]

const LOCALE_OPTIONS = SUPPORTED_LOCALES.map((value) => ({
  value,
  labelKey: value === 'zh-CN' ? 'locale.zhCN' : 'locale.enUS',
}))

type RadioValue = string | number | boolean | undefined

const onThemeChange = (value: RadioValue) => {
  setThemeMode(value as ThemeMode)
}

const onLocaleChange = (value: RadioValue) => {
  setLocale(value as Locale)
}

/* ------------------------------- 比对历史 ------------------------------- */

const historyItems = ref<HistoryEntry[]>([])
const cacheBytes = ref(0)
const historyLoading = ref(false)
const clearing = ref(false)
const historyError = ref('')

const hasHistoryData = computed(
  () => historyItems.value.length > 0 || cacheBytes.value > 0,
)

async function loadHistory(): Promise<void> {
  historyLoading.value = true
  historyError.value = ''
  try {
    const data = await listHistory()
    historyItems.value = data.items
    cacheBytes.value = data.cacheBytes
  } catch (e) {
    historyError.value = t('settings.history.loadFailed', {
      message: errorMessage(e),
    })
  } finally {
    historyLoading.value = false
  }
}

async function onClearHistory(): Promise<void> {
  try {
    await ElMessageBox.confirm(
      t('settings.history.clearConfirm'),
      t('settings.history.clearTitle'),
      {
        type: 'warning',
        confirmButtonText: t('settings.history.clear'),
        cancelButtonText: t('settings.history.cancel'),
      },
    )
  } catch {
    // 用户取消
    return
  }

  clearing.value = true
  historyError.value = ''
  try {
    const result = await clearHistory()
    ElMessage.success(
      t('settings.history.cleared', { count: result.removed }),
    )
    // 重新读一次：仍在运行的任务缓存会被保留，占用不会直接归零。
    await loadHistory()
  } catch (e) {
    historyError.value = t('settings.history.clearFailed', {
      message: errorMessage(e),
    })
  } finally {
    clearing.value = false
  }
}

async function onLoadItem(item: HistoryEntry): Promise<void> {
  try {
    // 设置窗口不渲染比对视图：只把任务 id 发给主窗口，由主窗口取结果。
    await requestLoadHistory({
      taskId: item.taskId,
      oldPath: item.oldPath,
      newPath: item.newPath,
    })
    ElMessage.success(t('settings.history.loaded'))
  } catch (e) {
    ElMessage.error(
      t('settings.history.openFailed', { message: errorMessage(e) }),
    )
  }
}

async function onDeleteItem(item: HistoryEntry): Promise<void> {
  try {
    await ElMessageBox.confirm(
      t('settings.history.deleteConfirm', {
        old: item.oldName,
        new: item.newName,
      }),
      t('settings.history.deleteTitle'),
      {
        type: 'warning',
        confirmButtonText: t('settings.history.delete'),
        cancelButtonText: t('settings.history.cancel'),
      },
    )
  } catch {
    // 用户取消
    return
  }

  try {
    await deleteHistoryEntry(item.taskId)
    ElMessage.success(t('settings.history.deleted'))
    await loadHistory()
  } catch (e) {
    historyError.value = t('settings.history.deleteFailed', {
      message: errorMessage(e),
    })
  }
}

const timeFormatter = computed(
  () =>
    new Intl.DateTimeFormat(locale.value, {
      year: 'numeric',
      month: '2-digit',
      day: '2-digit',
      hour: '2-digit',
      minute: '2-digit',
    }),
)

function formatTime(value: string): string {
  const date = new Date(value)
  return Number.isNaN(date.getTime()) ? value : timeFormatter.value.format(date)
}

function formatBytes(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`
  if (bytes < 1024 ** 2) return `${(bytes / 1024).toFixed(1)} KB`
  if (bytes < 1024 ** 3) return `${(bytes / 1024 ** 2).toFixed(1)} MB`
  return `${(bytes / 1024 ** 3).toFixed(2)} GB`
}

onMounted(() => {
  void loadHistory()
})
</script>

<style scoped>
.settings-page {
  display: flex;
  flex-direction: column;
  gap: 24px;
  height: 100%;
  padding: 28px;
  box-sizing: border-box;
  overflow-y: auto;
  color: var(--app-text);
  font-family: system-ui, -apple-system, 'PingFang SC', sans-serif;
}

.setting-row {
  display: flex;
  align-items: flex-start;
  gap: 16px;
  flex-wrap: wrap;
  padding-bottom: 22px;
  border-bottom: 1px solid var(--app-border);
}

.setting-row__label {
  display: flex;
  flex-direction: column;
  gap: 3px;
  min-width: 0;
}

.setting-row__title {
  font-size: 14px;
}

.setting-row__hint {
  color: var(--app-text-muted);
  font-size: 12px;
  line-height: 1.4;
}

.setting-row__control {
  flex-shrink: 0;
  margin-left: auto;
}

.setting-row__control :deep(.el-radio-button__inner) {
  display: inline-flex;
  align-items: center;
  gap: 6px;
}

/* ------------------------------- 历史记录 ------------------------------- */

.setting-block {
  display: flex;
  flex-direction: column;
  gap: 12px;
  min-height: 0;
}

.history-head {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 16px;
}

.history-head__actions {
  display: flex;
  align-items: center;
  gap: 6px;
  flex-shrink: 0;
}

.history-error {
  margin: 0;
  padding: 9px 11px;
  background: var(--app-error-bg);
  border: 1px solid var(--app-error-border);
  border-radius: 6px;
  color: var(--app-error-text);
  font-size: 12px;
  line-height: 1.45;
  word-break: break-word;
}

.history-tip,
.history-cache {
  margin: 0;
  color: var(--app-text-muted);
  font-size: 12px;
}

.history-list {
  display: flex;
  flex-direction: column;
  gap: 8px;
  max-height: 300px;
  overflow-y: auto;
  padding-right: 4px;
}

.history-item {
  padding: 10px 12px;
  background: var(--app-surface-subtle);
  border: 1px solid var(--app-border);
  border-radius: 8px;
}

.history-item__head {
  display: flex;
  align-items: center;
  gap: 10px;
}

.history-item__files {
  display: flex;
  align-items: center;
  gap: 6px;
  min-width: 0;
  flex: 1;
}

.history-item__name {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  font-size: 13px;
}

.history-item__arrow {
  flex-shrink: 0;
  color: var(--app-text-faint);
  font-size: 12px;
}

.history-item__tag {
  flex-shrink: 0;
}

.history-item__actions {
  display: flex;
  align-items: center;
  gap: 2px;
  flex-shrink: 0;
}

.history-item__actions :deep(.el-button) {
  margin-left: 0;
}

.history-item__meta {
  margin-top: 5px;
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 4px;
  color: var(--app-text-muted);
  font-size: 12px;
}

.history-item__dot {
  color: var(--app-text-faint);
}

.history-item__error {
  margin: 6px 0 0;
  color: var(--app-error-text);
  font-size: 12px;
  line-height: 1.45;
  word-break: break-word;
}

.history-item__cache {
  margin: 5px 0 0;
  overflow: hidden;
  color: var(--app-text-faint);
  font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
  font-size: 11px;
  line-height: 1.5;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.history-empty {
  padding: 8px 0;
}

.history-empty :deep(.el-empty__description p) {
  font-size: 12px;
}
</style>
