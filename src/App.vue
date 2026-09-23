<script setup lang="ts">
/**
 * 垂直切片：证明「Tauri 起 → 拿端口 → 选文件 → 上传 → 轮询 → 渲染」跑得通。
 *
 * 这不是最终 UI。真正的差异检视界面请从 fe-gewu-contract 搬
 * CanvasForDoc / TargetCanvas 过来，替换掉这里的简化版。
 */
import { computed, onMounted, ref } from 'vue'
import PageCanvas from '@/components/PageCanvas.vue'
import { imageURL } from '@/api/client'
import { createTaskByPath, pollTask, type TaskData } from '@/api/compare'
import { pickDocument } from '@/desktop'
import { engineInfo } from '@/desktop/engine'
import { DiffTypeLabel } from '@common/constants'

const engine = ref<{ port: number; pid: number } | null>(null)
const engineError = ref('')

const oldPath = ref('')
const newPath = ref('')
const running = ref(false)
const progress = ref(0)
const result = ref<TaskData | null>(null)
const error = ref('')
const baseURL = ref('')
const activeIds = ref<Set<string>>(new Set())

const canRun = computed(() => !!oldPath.value && !!newPath.value && !running.value)

const pageWidth = 460

onMounted(async () => {
  try {
    baseURL.value = await imageURL('')
    engine.value = await engineInfo()
  } catch (e) {
    engineError.value = e instanceof Error ? e.message : String(e)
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
    error.value = e instanceof Error ? e.message : String(e)
  } finally {
    running.value = false
  }
}

function toggle(pairId: string) {
  const next = new Set(activeIds.value)
  if (next.has(pairId)) next.delete(pairId)
  else next.add(pairId)
  activeIds.value = next
}

const allDiffs = computed(() => {
  const r = result.value?.renderData
  if (!r) return []
  return [
    ...r.old.pages.flatMap((p) => p.diffs.map((d) => ({ ...d, side: 'old' as const }))),
    ...r.new.pages.flatMap((p) => p.diffs.map((d) => ({ ...d, side: 'new' as const }))),
  ]
})
</script>

<template>
  <div class="app">
    <header>
      <h1>PageScope</h1>
      <span class="subtitle">PDF &amp; Image Diff</span>
      <span class="engine" :class="{ bad: engineError }">
        {{ engineError || (engine ? `引擎 :${engine.port} (pid ${engine.pid})` : '引擎连接中…') }}
      </span>
    </header>

    <section class="toolbar">
      <button @click="choose('old')">
        {{ oldPath ? `旧版：${oldPath.split('/').pop()}` : '选择旧版文档' }}
      </button>
      <button @click="choose('new')">
        {{ newPath ? `新版：${newPath.split('/').pop()}` : '选择新版文档' }}
      </button>
      <button class="primary" :disabled="!canRun" @click="run">
        {{ running ? `比对中 ${Math.round(progress * 100)}%` : '开始比对' }}
      </button>
    </section>

    <p v-if="error" class="error">{{ error }}</p>

    <section v-if="result?.renderData" class="summary">
      <span>共 <b>{{ result.renderData.summary.totalDiffs }}</b> 处差异</span>
      <span class="added">新增 {{ result.renderData.summary.additions }}</span>
      <span class="removed">删除 {{ result.renderData.summary.deletions }}</span>
      <span class="modified">修改 {{ result.renderData.summary.replacements }}</span>
    </section>

    <section v-if="result?.renderData" class="panes">
      <div class="pane">
        <h2>{{ result.renderData.old.name }}</h2>
        <PageCanvas
          v-for="p in result.renderData.old.pages"
          :key="p.uuid || p.page"
          :page="p"
          :baseURL="baseURL"
          :active-ids="activeIds"
          :display-width="pageWidth"
        />
      </div>
      <div class="pane">
        <h2>{{ result.renderData.new.name }}</h2>
        <PageCanvas
          v-for="p in result.renderData.new.pages"
          :key="p.uuid || p.page"
          :page="p"
          :baseURL="baseURL"
          :active-ids="activeIds"
          :display-width="pageWidth"
        />
      </div>
    </section>

    <section v-if="allDiffs.length" class="overview">
      <h2>差异概览</h2>
      <ul>
        <li
          v-for="(d, i) in allDiffs"
          :key="i"
          :class="{ active: activeIds.has(d.pairId) }"
          @click="toggle(d.pairId)"
        >
          <span class="tag" :class="d.diffType">{{ DiffTypeLabel[d.diffType] }}</span>
          <span class="side">{{ d.side === 'old' ? '旧' : '新' }} P{{ d.page }}</span>
          <span class="text">{{ d.text }}</span>
        </li>
      </ul>
    </section>
  </div>
</template>

<style scoped>
.app {
  padding: 16px 20px;
  font-family: system-ui, -apple-system, 'PingFang SC', sans-serif;
  color: #1f2937;
}

header {
  display: flex;
  align-items: baseline;
  gap: 10px;
  margin-bottom: 16px;
}

h1 {
  margin: 0;
  font-size: 20px;
}

.subtitle {
  color: #6b7280;
  font-size: 13px;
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
  gap: 8px;
  margin-bottom: 12px;
}

button {
  padding: 7px 14px;
  border: 1px solid #d1d5db;
  border-radius: 6px;
  background: #fff;
  cursor: pointer;
  font-size: 13px;
}

button:hover:not(:disabled) {
  border-color: #9ca3af;
}

button:disabled {
  opacity: 0.5;
  cursor: not-allowed;
}

button.primary {
  background: #2563eb;
  border-color: #2563eb;
  color: #fff;
}

.error {
  padding: 10px 12px;
  background: #fef2f2;
  border: 1px solid #fecaca;
  border-radius: 6px;
  color: #b91c1c;
  font-size: 13px;
}

.summary {
  display: flex;
  gap: 16px;
  padding: 10px 12px;
  background: #f9fafb;
  border-radius: 6px;
  font-size: 13px;
  margin-bottom: 14px;
}

.summary .added { color: #059669; }
.summary .removed { color: #dc2626; }
.summary .modified { color: #d97706; }

.panes {
  display: flex;
  gap: 20px;
  align-items: flex-start;
  overflow-x: auto;
}

.pane {
  display: flex;
  flex-direction: column;
  gap: 10px;
}

.pane h2 {
  font-size: 13px;
  color: #6b7280;
  margin: 0;
  font-weight: 500;
}

.overview {
  margin-top: 20px;
}

.overview h2 {
  font-size: 14px;
}

.overview ul {
  list-style: none;
  padding: 0;
  margin: 0;
  max-height: 220px;
  overflow-y: auto;
}

.overview li {
  display: flex;
  gap: 8px;
  align-items: center;
  padding: 6px 8px;
  border-radius: 4px;
  font-size: 13px;
  cursor: pointer;
}

.overview li:hover,
.overview li.active {
  background: #f3f4f6;
}

.tag {
  padding: 1px 6px;
  border-radius: 3px;
  color: #fff;
  font-size: 11px;
}

.tag.added { background: #4bde80; }
.tag.removed { background: #f87170; }
.tag.modified { background: #fbbf24; }
.tag.reference { background: #6366f1; }

.side {
  color: #9ca3af;
  font-size: 12px;
}

.text {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
</style>
