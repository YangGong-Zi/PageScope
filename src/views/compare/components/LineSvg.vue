<template>
  <div
    @mouseover="handleMouseOver"
    @mouseout="handleMouseOut"
    class="relative h-full overflow-auto w-50px"
    ref="midDomRef"
  >
    <div ref="midDomCanvasRef" class="w-full h-full">
      <svg
        :width="svgWidth"
        :height="svgHeight"
        :style="{
          width: `${svgWidth}px`,
          height: `${svgHeight}px`,
          position: 'absolute',
          top: 0,
          left: 0,
        }"
      >
        <path
          v-for="line in connectionLines"
          :key="line.id"
          :d="line.pathData"
          :stroke="line.strokeColor"
          :stroke-width="line.strokeWidth"
          :stroke-dasharray="line.strokeDasharray"
          fill="none"
        />
      </svg>
    </div>
    <div
      class="w-full h-full absolute top-0 left-0 bg-transparent"
      :style="{ height: `${props.totalChildHeight}px` }"
    >
      <div class="relative w-full h-full">
        <!-- 中间图标列：每条差异一个图标，点它高亮对应的框与连线 -->
        <div
          class="absolute top-600px left-[calc(50%-9px)]"
          v-for="(item, index) in iconItems"
          :style="{ top: `${item.top}px` }"
          :key="index"
        >
          <div class="cursor-pointer" @click="activeRenderLine(index as number)">
            <div v-if="item.type === 'added'" class="rounded-6px p-2px bg-[var(--diff-added-badge)]">
              <Icon
                icon-class="icon-append"
                class="w-18px h-18px"
                :color="DiffTypeColorMap[item.type as DiffType]"
              />
            </div>
            <div v-if="item.type === 'removed'" class="rounded-6px p-2px bg-[var(--diff-removed-badge)]">
              <Icon
                icon-class="icon-delete"
                class="w-18px h-18px"
                :color="DiffTypeColorMap[item.type as DiffType]"
              />
            </div>
            <div v-if="item.type === 'modified'" class="rounded-6px p-2px bg-[var(--diff-modified-badge)]">
              <Icon
                icon-class="icon-icon-redact"
                class="w-18px h-18px"
                :color="DiffTypeColorMap[item.type as DiffType]"
              />
            </div>
            <div v-if="item.type === 'reference'" class="rounded-6px p-2px bg-[var(--diff-reference-badge)]">
              <Icon
                icon-class="icon-icn-yuanxinxi"
                class="w-18px h-18px"
                :color="DiffTypeColorMap[item.type as DiffType]"
              />
            </div>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>

<script lang="ts" setup>
/**
 * 中间连线列（LineSvg）—— 对应 fe-gewu-contract 的
 * contract-result/components/TargetCanvas.vue（上游组件原名）。
 *
 * 只做两件事：
 *   1. 用 SVG 把左右两侧「虚线延伸框」的端点，连到中间图标列上
 *   2. 图标列本身（按差异类型换图标/底色，25px 防重叠）
 *
 * ⚠️ 只有被激活（diffState.isActive）的 pairId 才画线——这是「点击概览/图标
 *    才高亮」的实现方式。全画出来会变成一团乱麻。
 *
 * 坐标说明：连线的 Y 取实线项在**整卷文档**里的绝对 top，再减去所在容器的
 * 滚动量，换成屏幕坐标；X 固定为中间列的 0 / 中点 / 宽度。
 */
import { computed, nextTick, onMounted, onUnmounted, ref, watch } from 'vue'
import { cloneDeep } from 'lodash'
import { DiffTypeColorMap, type DiffType, type SolidDataItem } from '../model'
import { syncScroll } from '../common'
import { useDiffState } from '../composables/useDiffState'

const props = defineProps<{
  totalChildHeight?: number
  /** 左右两个 CanvasForDoc 组件实例，用来读它们内部滚动容器的 scrollTop */
  leftDomRef?: any
  rightDomRef?: any
  leftSolidArray?: SolidDataItem[]
  rightSolidArray?: SolidDataItem[]
}>()

const emits = defineEmits(['dataAsync'])

const diffState = useDiffState()

const midDomRef = ref<HTMLElement>()
const midDomCanvasRef = ref<HTMLElement>()
const leftSolidArrayCopy = ref<SolidDataItem[]>([])
const rightSolidArrayCopy = ref<SolidDataItem[]>([])
const isMouseOverMidDom = ref(false)

const svgWidth = ref(100)
const svgHeight = ref(0)

const connectionLines = ref<
  Array<{
    id: string
    pathData: string
    strokeColor: string
    strokeWidth: string
    strokeDasharray: string
  }>
>([])

watch(
  () => props.leftSolidArray,
  (left) => {
    if (left && left.length > 0) {
      leftSolidArrayCopy.value = left
      initMidSvg({ mid: midDomRef.value?.scrollTop ?? 0 })
    }
  },
  { deep: true },
)

watch(
  () => props.rightSolidArray,
  (right) => {
    if (right && right.length > 0) {
      rightSolidArrayCopy.value = cloneDeep(right)
      initMidSvg({ mid: midDomRef.value?.scrollTop ?? 0 })
    }
  },
  { deep: true },
)

// 激活集合一变就重画：连线只跟着 activePairIds 走
watch(
  () => diffState.activePairIds,
  () => {
    initMidSvg({
      left: midDomRef.value?.scrollTop || 0,
      mid: 0,
    })
  },
  { deep: true },
)

onMounted(() => {
  midDomRef.value?.addEventListener('scroll', bindScrollEvent)
})

onUnmounted(() => {
  midDomRef.value?.removeEventListener('scroll', bindScrollEvent)
})

const handleMouseOver = () => {
  isMouseOverMidDom.value = true
}

const handleMouseOut = () => {
  isMouseOverMidDom.value = false
}

const bindScrollEvent = (e: Event) => {
  if (isMouseOverMidDom.value) {
    requestAnimationFrame(() => {
      // 中间列滚动时，带着左右两侧一起滚，三者始终对齐
      if (midDomRef.value && props.leftDomRef?.$el) {
        syncScroll(midDomRef.value, props.leftDomRef.$el.firstChild as HTMLElement)
      }
      if (midDomRef.value && props.rightDomRef?.$el) {
        syncScroll(midDomRef.value, props.rightDomRef.$el.firstChild as HTMLElement)
      }
      drawConnectingLines({ left: 0, mid: (e.target as HTMLElement)?.scrollTop || 0 })
    })
    nextTick(() => {
      // 预留：滚动停止后的补帧
    })
  }
}

/**
 * 初始化 SVG 尺寸并绘制连线。
 * @param val.left 左侧容器的滚动位置（scrollTop）
 * @param val.mid  中间容器的滚动位置（scrollTop）
 */
const initMidSvg = (val: { left?: number; mid?: number } = {}) => {
  if (!midDomCanvasRef.value) return

  svgWidth.value = midDomCanvasRef.value.clientWidth || 100
  if (props.totalChildHeight) {
    svgHeight.value = props.totalChildHeight
  }

  // 调用方常常只传其中一个（另一个当作 0）——不补默认值会让 pathData 里出现 NaN
  drawConnectingLines({ left: val.left ?? 0, mid: val.mid ?? 0 })
}

/** 计算并更新连线数据（纯数据处理，不操作 DOM） */
const drawConnectingLines = (scroll: { left: number; mid: number }) => {
  if (!midDomRef.value) return

  const lines: Array<{
    id: string
    pathData: string
    strokeColor: string
    strokeWidth: string
    strokeDasharray: string
  }> = []

  const svgWidthValue = svgWidth.value
  const iconX = svgWidthValue / 2
  const iconTops = iconTopMap.value

  // 左侧：从 SVG 最左缘引到中间列
  leftSolidArrayCopy.value?.forEach((item: SolidDataItem) => {
    if (!diffState.isActive(item.pairId)) return

    const strokeColor = DiffTypeColorMap[item?.diffType ?? 'reference']
    const leftContainerScrollTop = props.leftDomRef?.$el?.firstChild?.scrollTop || 0
    const visualLeftElementY = item.top - leftContainerScrollTop + scroll.mid + scroll.left
    const iconTop = (item.pairId && iconTops.get(item.pairId)) || 0

    lines.push({
      id: `left-${item.pairId}`,
      pathData: `M 0 ${visualLeftElementY} L ${iconX} ${iconTop + 9}`,
      strokeColor,
      strokeWidth: '1.5',
      strokeDasharray: '3,3',
    })
  })

  // 右侧：从 SVG 最右缘引到中间列
  rightSolidArrayCopy.value?.forEach((item: SolidDataItem) => {
    if (!diffState.isActive(item.pairId)) return

    const strokeColor = DiffTypeColorMap[item?.diffType ?? 'modified']
    const rightContainerScrollTop = props.rightDomRef?.$el?.firstChild?.scrollTop || 0
    const visualRightElementY = item.top - rightContainerScrollTop + scroll.mid + scroll.left
    const iconTop = (item.pairId && iconTops.get(item.pairId)) || 0

    lines.push({
      id: `right-${item.pairId}`,
      pathData: `M ${svgWidthValue} ${visualRightElementY} L ${iconX} ${iconTop + 9}`,
      strokeColor,
      strokeWidth: '1.5',
      strokeDasharray: '3,3',
    })
  })

  connectionLines.value = lines
}

interface IconItem {
  type: DiffType
  top: number
  size: number
  active: boolean
  pairId?: string
}

/**
 * 图标列 —— 左右两侧的差异合并成一列。
 *
 * ⚠️ 后端契约里 added/removed 只有单侧有区域，只取左侧会把「新增」整类差异
 *    漏掉（没有图标就点不开，连线也就永远画不出来）。
 *    同一 pairId 两侧都有时以左侧为准——它在视觉上更靠近中间列。
 *
 * 位置：按 top 排序后做 25px 防重叠推移，否则同页相邻的几条差异会叠在一起。
 */
const iconItems = computed<IconItem[]>(() => {
  const byPair = new Map<string, SolidDataItem>()
  for (const item of [...(props.leftSolidArray ?? []), ...(props.rightSolidArray ?? [])]) {
    const key = item.pairId ?? `${item.diffType}-${item.page}-${item.top}`
    if (byPair.has(key)) continue
    byPair.set(key, item)
  }

  let prevTop = -Infinity
  return [...byPair.values()]
    .sort((a, b) => a.top - b.top)
    .map((item) => {
      const top = prevTop + 25 > item.top ? prevTop + 25 : item.top
      prevTop = top
      return {
        type: item.diffType!,
        top,
        size: 15,
        active: false,
        pairId: item.pairId,
      }
    })
})

/** pairId → 图标列的最终落点，连线要用它当终点。 */
const iconTopMap = computed(
  () => new Map(iconItems.value.map((item) => [item.pairId ?? '', item.top])),
)

const activeRenderLine = (index: number) => {
  const pairId = iconItems.value[index]?.pairId
  if (pairId) {
    diffState.toggle(pairId)
  }
}

defineExpose({
  init: initMidSvg,
})
</script>
