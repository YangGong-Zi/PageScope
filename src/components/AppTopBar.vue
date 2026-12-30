<template>
  <div class="top-bar">
    <!-- 顶栏空白处也可拖动窗口；按钮等可交互元素会自动排除 -->
    <header data-tauri-drag-region="deep">
      <div class="header-actions">
        <el-tooltip :content="engineStatus" placement="bottom">
          <span
            class="engine-dot"
            :class="engineState"
            role="status"
            :aria-label="engineStatus"
          />
        </el-tooltip>
        <el-tooltip :content="settingsTooltip" placement="bottom">
          <el-button
            text
            circle
            size="small"
            :aria-label="t('settings.open')"
            @click="emit('open-settings')"
          >
            <el-icon><Setting /></el-icon>
          </el-button>
        </el-tooltip>
        <el-dropdown trigger="click" @command="onMenuCommand">
          <el-button
            text
            circle
            size="small"
            :title="t('app.menu.label')"
            :aria-label="t('app.menu.label')"
          >
            <el-icon><MoreFilled /></el-icon>
          </el-button>
          <template #dropdown>
            <el-dropdown-menu>
              <el-dropdown-item command="swap" :disabled="!canSwap || running">
                <span class="menu-item">
                  <el-icon><SwitchIcon /></el-icon>
                  <span>{{ t('app.action.swap') }}</span>
                </span>
              </el-dropdown-item>
              <el-dropdown-item command="clear" :disabled="!hasSelection || running" divided>
                <span class="menu-item">
                  <el-icon><Delete /></el-icon>
                  <span>{{ t('app.menu.clear') }}</span>
                </span>
              </el-dropdown-item>
              <el-dropdown-item
                v-if="FEATURE_FLAGS.DEVTOOLS"
                command="toggleMock"
                divided
              >
                <span class="menu-item">
                  <el-icon><Document /></el-icon>
                  <span>{{ t('app.menu.sampleData') }}</span>
                  <el-icon v-if="useMock" class="menu-check"><Check /></el-icon>
                </span>
              </el-dropdown-item>
            </el-dropdown-menu>
          </template>
        </el-dropdown>
      </div>
    </header>

    <section class="toolbar">
      <div class="doc-slots">
        <DocumentSlot
          ref="oldSlotRef"
          :label="t('app.file.oldLabel')"
          :path="oldPath"
          :placeholder="t('app.file.pickShort')"
          :clear-label="t('app.file.clear')"
          :disabled="running"
          :drop-active="dropSide === 'old'"
          @pick="emit('pick', 'old')"
          @clear="emit('clear', 'old')"
        />
        <el-button
          class="swap"
          text
          circle
          :disabled="!canSwap || running"
          :title="t('app.action.swap')"
          :aria-label="t('app.action.swap')"
          @click="emit('swap')"
        >
          <el-icon><SwitchIcon /></el-icon>
        </el-button>
        <DocumentSlot
          ref="newSlotRef"
          :label="t('app.file.newLabel')"
          :path="newPath"
          :placeholder="t('app.file.pickShort')"
          :clear-label="t('app.file.clear')"
          :disabled="running"
          :drop-active="dropSide === 'new'"
          @pick="emit('pick', 'new')"
          @clear="emit('clear', 'new')"
        />
      </div>
      <el-button
        class="run"
        type="primary"
        :disabled="!canRun"
        :loading="running"
        @click="emit('run')"
      >
        {{
          running
            ? t('app.action.running', { percent: Math.round(progress * 100) })
            : t('app.action.start')
        }}
      </el-button>
    </section>
  </div>
</template>

<script setup lang="ts">
/**
 * 应用顶栏 —— 引擎状态、设置入口、更多操作，以及文档选择工具栏。
 *
 * 只负责展示和发事件；文件路径、比对状态仍由 App.vue 持有。
 */
import { computed, onMounted, onUnmounted, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { Check, Delete, Document, MoreFilled, Setting, Switch as SwitchIcon } from '@element-plus/icons-vue'
import DocumentSlot from '@/components/DocumentSlot.vue'
import { FEATURE_FLAGS } from '@common/feature-flags'
import { watchFileDrop, type DropPoint } from '@/desktop'
import { isDocumentPath } from '@/utils/document'
import { settingsShortcutLabel } from '@/utils/platform'

const props = defineProps<{
  oldPath: string
  newPath: string
  running: boolean
  /** 0–1 */
  progress: number
  useMock: boolean
  /** 已本地化的引擎状态文案，用于 tooltip */
  engineStatus: string
  engineState: 'ok' | 'pending' | 'bad'
}>()

const emit = defineEmits<{
  pick: [side: 'old' | 'new']
  clear: [side: 'old' | 'new']
  drop: [side: 'old' | 'new', path: string]
  swap: []
  'clear-all': []
  'toggle-mock': []
  'open-settings': []
  run: []
}>()

const { t } = useI18n()

const settingsTooltip = computed(() => `${t('settings.open')} (${settingsShortcutLabel})`)

const canRun = computed(() => !!props.oldPath && !!props.newPath && !props.running)
const canSwap = computed(() => !!props.oldPath && !!props.newPath)
const hasSelection = computed(() => !!props.oldPath || !!props.newPath)

const onMenuCommand = (command: string | number | object) => {
  if (command === 'swap') emit('swap')
  else if (command === 'clear') emit('clear-all')
  else if (command === 'toggleMock') emit('toggle-mock')
}

/** 拖拽悬停目标槽位；null 表示没有命中或拖入的不是受支持文档。 */
const dropSide = ref<'old' | 'new' | null>(null)
const oldSlotRef = ref<InstanceType<typeof DocumentSlot> | null>(null)
const newSlotRef = ref<InstanceType<typeof DocumentSlot> | null>(null)

/** 按拖拽坐标（已由 desktop/dragDrop 统一成 CSS 像素）做槽位命中测试。 */
function slotAt(position: DropPoint): 'old' | 'new' | null {
  if (props.running) return null
  const { x, y } = position
  const slots: Array<['old' | 'new', InstanceType<typeof DocumentSlot> | null]> = [
    ['old', oldSlotRef.value],
    ['new', newSlotRef.value],
  ]
  for (const [side, slot] of slots) {
    const el = slot?.$el as HTMLElement | undefined
    if (!el) continue
    const rect = el.getBoundingClientRect()
    if (x >= rect.left && x <= rect.right && y >= rect.top && y <= rect.bottom) return side
  }
  return null
}

let stopDragDropWatch: (() => void) | null = null
let draggingSupported = false

// 拖拽选文件走 Tauri 的 drag-drop 事件，而不是 el-input / HTML5 drop：
// 槽位需要的是磁盘绝对路径，浏览器 File 对象给不了；且 Tauri 默认接管系统
// 文件拖放（dragDropEnabled），HTML5 drop 事件根本不会触发。
onMounted(() => {
  stopDragDropWatch = watchFileDrop({
    enter: (paths, position) => {
      draggingSupported = paths.some(isDocumentPath)
      dropSide.value = draggingSupported ? slotAt(position) : null
    },
    over: (position) => {
      dropSide.value = draggingSupported ? slotAt(position) : null
    },
    leave: () => {
      draggingSupported = false
      dropSide.value = null
    },
    drop: (paths, position) => {
      const side = draggingSupported ? slotAt(position) : null
      const path = paths.find(isDocumentPath)
      draggingSupported = false
      dropSide.value = null
      if (side && path) emit('drop', side, path)
    },
  })
})

onUnmounted(() => {
  stopDragDropWatch?.()
  stopDragDropWatch = null
})
</script>

<style scoped>
.top-bar {
  flex-shrink: 0;
}

header {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 12px 20px 0;
}

.header-actions {
  display: flex;
  align-items: center;
  gap: 8px;
  margin-left: auto;
}

.engine-dot {
  display: inline-block;
  width: 8px;
  height: 8px;
  flex-shrink: 0;
  border-radius: 50%;
  background: #f59e0b;
  cursor: help;
}

.engine-dot.ok {
  background: #10b981;
}

.engine-dot.bad {
  background: #ef4444;
}

.engine-dot.pending {
  animation: engine-pulse 1.4s ease-in-out infinite;
}

@keyframes engine-pulse {
  0%,
  100% {
    opacity: 1;
  }
  50% {
    opacity: 0.35;
  }
}

.toolbar {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 12px 20px;
}

.doc-slots {
  display: flex;
  align-items: center;
  gap: 8px;
  flex: 1;
  min-width: 0;
}

.swap {
  flex-shrink: 0;
}

.run {
  flex-shrink: 0;
  min-width: 150px;
}

.menu-item {
  display: inline-flex;
  align-items: center;
  gap: 8px;
  width: 100%;
}

.menu-check {
  margin-left: auto;
  display: inline-flex;
  justify-content: center;
  width: 14px;
}
</style>
