<script setup lang="ts">
/**
 * PageScope —— 应用外壳。
 *
 * 只负责「选文件 → 发起比对 → 拿结果」这条业务流程和顶栏状态；
 * 真正的差异检视界面在 src/views/compare/（结构照搬 fe-gewu-contract）。
 *
 * ⚠️ 边界铁律：这里走的是 HTTP 业务通道（src/api/）+ 桌面能力通道（src/desktop/）。
 *    Rust 只负责弹对话框返回路径，读文件、算差异一律在 Python 侧。
 */
import { computed, nextTick, onMounted, onUnmounted, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import axios from 'axios'
import CompareView from '@/views/compare/index.vue'
import { MOCK_RENDER_DATA } from '@/views/compare/mock'
import { createTaskByPath, getTask, pollTask, type TaskData } from '@/api/compare'
import { imageURL } from '@/api/client'
import { openSettingsWindow, pickDocument } from '@/desktop'
import { onLoadHistory, type LoadHistoryRequest } from '@/desktop/history'
import { DEV_PORT, engineInfo, watchEngine } from '@/desktop/engine'
import { errorMessage } from '@/utils/error'
import { elementLocale } from '@/i18n'
import AppTopBar from '@/components/AppTopBar.vue'

/** pid 只有 prod（Rust 拉起 sidecar）才有，dev 下拿不到。 */
const engine = ref<{ port: number; pid: number | null } | null>(null)
const engineError = ref('')

const oldPath = ref('')
const newPath = ref('')
const running = ref(false)
const progress = ref(0)
const result = ref<TaskData | null>(null)
const error = ref('')
const baseURL = ref('')

/** 开发模式下的示例数据开关：diff 引擎还没接，用它验证视图层 */
const useMock = ref(false)

/** 设置窗口由顶栏齿轮按钮和 Cmd/Ctrl + , 共同触发。 */
async function openSettings() {
  try {
    await openSettingsWindow(t('settings.title'))
  } catch (e) {
    error.value = errorMessage(e)
  }
}

function onGlobalKeydown(event: KeyboardEvent) {
  if (!(event.metaKey || event.ctrlKey)) return
  if (event.altKey || event.shiftKey || event.key !== ',') return

  event.preventDefault()
  void openSettings()
}

/**
 * 设置窗口点「加载」后，主窗口在这里接住任务 id 并取回结果。
 *
 * 结果可能是本次进程内存里的，也可能是重启前落盘的 task.json。
 */
async function loadHistoryRecord(request: LoadHistoryRequest) {
  error.value = ''
  result.value = null
  oldPath.value = request.oldPath
  newPath.value = request.newPath

  // 等路径 watcher 先跑完，否则它会把接下来加载出的 result 清掉。
  await nextTick()

  try {
    const { data } = await getTask(request.taskId)
    if (data.status === 'failed') {
      error.value = data.error ?? t('app.error.compareFailed')
    } else {
      result.value = data
    }
  } catch (e) {
    error.value =
      axios.isAxiosError(e) && e.response?.status === 404
        ? t('app.error.historyCacheMissing')
        : t('app.error.loadHistoryFailed', { message: errorMessage(e) })
  }
}

let stopLoadHistory: (() => void) | null = null
let stopEngineWatch: (() => void) | null = null

onMounted(() => {
  window.addEventListener('keydown', onGlobalKeydown)
  stopLoadHistory = onLoadHistory((request) => {
    void loadHistoryRecord(request)
  })
})

onUnmounted(() => {
  window.removeEventListener('keydown', onGlobalKeydown)
  stopLoadHistory?.()
  stopEngineWatch?.()
})

const { t } = useI18n()

const renderData = computed(() =>
  useMock.value ? MOCK_RENDER_DATA : (result.value?.renderData ?? null),
)
const engineStatus = computed(() => {
  if (engineError.value) return engineError.value
  if (!engine.value) return t('app.engine.connecting')
  const { port, pid } = engine.value
  return pid === null
    ? t('app.engine.dev', { port })
    : t('app.engine.prod', { port, pid })
})
const engineState = computed(() => {
  if (engineError.value) return 'bad'
  return engine.value ? 'ok' : 'pending'
})

// 输入变了，旧结果就过期了——不清掉会让用户误以为新文件已经比对过。
watch([oldPath, newPath], () => {
  result.value = null
  error.value = ''
})

onMounted(async () => {
  // sidecar 是异步启动的，靠事件把「就绪 / 失败 / 退出」实时反映到顶栏。
  stopEngineWatch = watchEngine({
    ready: (info) => {
      engine.value = info
      engineError.value = ''
    },
    failed: (message) => {
      engine.value = null
      engineError.value = message || t('error.engineNotReady')
    },
    exited: () => {
      engine.value = null
      engineError.value = t('app.engine.exited')
    },
  })

  try {
    // imageURL → getApiPort 会等到引擎真正就绪，不会再因为启动竞态而失败。
    baseURL.value = await imageURL('')
    // ⚠️ dev 下 Rust 根本不 spawn sidecar（见 src-tauri/src/lib.rs 的 setup），
    //    engine_info 恒返回 null；但引擎确实在跑，不兜底的话顶栏会永远卡在「引擎连接中…」。
    const info = await engineInfo()
    engine.value = info ?? (import.meta.env.DEV ? { port: DEV_PORT, pid: null } : null)
  } catch (e) {
    engineError.value = errorMessage(e)
  }
})

async function choose(which: 'old' | 'new') {
  const label = which === 'old' ? t('app.file.pickOld') : t('app.file.pickNew')
  const path = await pickDocument(label)
  if (path) {
    if (which === 'old') oldPath.value = path
    else newPath.value = path
  }
}

const swap = () => {
  if (!oldPath.value || !newPath.value) return
  const previousOld = oldPath.value
  oldPath.value = newPath.value
  newPath.value = previousOld
}

const clearSide = (side: 'old' | 'new') => {
  if (side === 'old') oldPath.value = ''
  else newPath.value = ''
}

const dropDocument = (side: 'old' | 'new', path: string) => {
  if (running.value) return
  if (side === 'old') oldPath.value = path
  else newPath.value = path
}

const clearSelection = () => {
  oldPath.value = ''
  newPath.value = ''
}

const toggleMock = () => {
  useMock.value = !useMock.value
}

/** 图片和 PDF 走两条不同的 diff 链路，混合选择时直接拦下，避免任务跑一半才失败。 */
const isImagePath = (path: string) => /\.(png|jpe?g|tiff?)$/i.test(path)

async function run() {
  if (isImagePath(oldPath.value) !== isImagePath(newPath.value)) {
    error.value = t('app.error.mixedTypes')
    return
  }

  running.value = true
  error.value = ''
  result.value = null
  progress.value = 0

  try {
    const { taskId } = await createTaskByPath(oldPath.value, newPath.value)
    const data = await pollTask(taskId, (d) => {
      progress.value = d.progress
    })

    if (data.status === 'failed') {
      error.value = data.error ?? t('app.error.compareFailed')
    } else {
      result.value = data
    }
  } catch (e) {
    error.value = errorMessage(e)
  } finally {
    running.value = false
  }
}
</script>

<template>
  <el-config-provider :locale="elementLocale">
    <div class="app">
      <AppTopBar
        :old-path="oldPath"
        :new-path="newPath"
        :running="running"
        :progress="progress"
        :use-mock="useMock"
        :engine-status="engineStatus"
        :engine-state="engineState"
        @pick="choose"
        @clear="clearSide"
        @drop="dropDocument"
        @swap="swap"
        @clear-all="clearSelection"
        @toggle-mock="toggleMock"
        @open-settings="openSettings"
        @run="run"
      />

      <p v-if="error" class="error">{{ error }}</p>

      <div class="viewer">
        <CompareView :render-data="renderData" :base-url="baseURL" />
      </div>
    </div>
  </el-config-provider>
</template>

<style scoped>
.app {
  display: flex;
  flex-direction: column;
  height: 100%;
  font-family: var(--app-font-family);
  color: var(--app-text);
}

.error {
  margin: 0 20px 12px;
  padding: 10px 12px;
  background: var(--app-error-bg);
  border: 1px solid var(--app-error-border);
  border-radius: 6px;
  color: var(--app-error-text);
  font-size: 13px;
}

/* 差异视图要撑满剩余高度；min-height: 0 才能让内部的滚动容器正常工作 */
.viewer {
  flex: 1;
  min-height: 0;
}
</style>
