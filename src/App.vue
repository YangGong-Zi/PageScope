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
import { computed, onMounted, ref } from 'vue'
import CompareView from '@/views/compare/index.vue'
import { MOCK_RENDER_DATA } from '@/views/compare/mock'
import { createTaskByPath, pollTask, type TaskData } from '@/api/compare'
import { imageURL } from '@/api/client'
import { pickDocument } from '@/desktop'
import { DEV_PORT, engineInfo } from '@/desktop/engine'
import { errorMessage } from '@/utils/error'
import { FEATURE_FLAGS } from '@common/feature-flags'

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

const canRun = computed(() => !!oldPath.value && !!newPath.value && !running.value)
const renderData = computed(() =>
  useMock.value ? MOCK_RENDER_DATA : (result.value?.renderData ?? null),
)
const engineStatus = computed(() => {
  if (engineError.value) return engineError.value
  if (!engine.value) return '引擎连接中…'
  const { port, pid } = engine.value
  return pid === null ? `引擎 :${port}（dev）` : `引擎 :${port} (pid ${pid})`
})

onMounted(async () => {
  try {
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
  const label = which === 'old' ? '选择旧版文档' : '选择新版文档'
  const path = await pickDocument(label)
  if (path) {
    if (which === 'old') oldPath.value = path
    else newPath.value = path
  }
}

async function run() {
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
      error.value = data.error ?? '比对失败'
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
  <div class="app">
    <header>
      <h1>PageScope</h1>
      <span class="subtitle">PDF &amp; Image Diff</span>
      <label v-if="FEATURE_FLAGS.DEVTOOLS" class="mock">
        <input type="checkbox" v-model="useMock" />
        示例数据
      </label>
      <span class="engine" :class="{ bad: engineError }">
        {{ engineStatus }}
      </span>
    </header>

    <section class="toolbar">
      <el-button @click="choose('old')">
        {{ oldPath ? `旧版：${oldPath.split('/').pop()}` : '选择旧版文档' }}
      </el-button>
      <el-button @click="choose('new')">
        {{ newPath ? `新版：${newPath.split('/').pop()}` : '选择新版文档' }}
      </el-button>
      <el-button type="primary" :disabled="!canRun" @click="run">
        {{ running ? `比对中 ${Math.round(progress * 100)}%` : '开始比对' }}
      </el-button>
    </section>

    <p v-if="error" class="error">{{ error }}</p>

    <div class="viewer">
      <CompareView :render-data="renderData" :base-url="baseURL" />
    </div>
  </div>
</template>

<style scoped>
.app {
  display: flex;
  flex-direction: column;
  height: 100%;
  font-family: system-ui, -apple-system, 'PingFang SC', sans-serif;
  color: #1f2937;
}

header {
  display: flex;
  align-items: baseline;
  gap: 10px;
  padding: 12px 20px 0;
}

h1 {
  margin: 0;
  font-size: 20px;
}

.subtitle {
  color: #6b7280;
  font-size: 13px;
}

.mock {
  display: flex;
  align-items: center;
  gap: 4px;
  font-size: 12px;
  color: #6b7280;
  cursor: pointer;
}

.engine {
  margin-left: auto;
  font-size: 12px;
  color: #10b981;
}

.engine.bad {
  color: #ef4444;
}

.toolbar {
  display: flex;
  align-items: center;
  padding: 12px 20px;
}

.error {
  margin: 0 20px 12px;
  padding: 10px 12px;
  background: #fef2f2;
  border: 1px solid #fecaca;
  border-radius: 6px;
  color: #b91c1c;
  font-size: 13px;
}

/* 差异视图要撑满剩余高度；min-height: 0 才能让内部的滚动容器正常工作 */
.viewer {
  flex: 1;
  min-height: 0;
}
</style>
