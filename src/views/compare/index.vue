<template>
  <div class="w-full h-full relative">
    <el-empty
      v-if="!doc"
      class="w-full h-full"
      description="还没有比对结果——选择两份文档后点「开始比对」"
    />
    <div
      v-else
      class="diff_docs relative w-full h-full bg-gray-100 overflow-hidden flex flex-row justify-start items-end gap-12px p-10px"
    >
      <div class="flex-1 h-full flex flex-col min-w-0">
        <div class="w-full h-22.5px flex items-center justify-between font-500 text-14px">
          <span class="flex-1 text-left truncate">{{ doc.old.name || '原文档' }}</span>
          <span class="w-50px shrink-0"></span>
          <span class="flex-1 text-left truncate">{{ doc.new.name || '对比文档' }}</span>
        </div>
        <div class="h-full flex-1 overflow-hidden flex flex-row">
          <CanvasForDoc
            ref="leftDomRef"
            v-if="leftPages.length > 0"
            :pages="leftPages"
            :markDomList="leftMarkData"
            solidPosition="left"
            :totalPageCount="totalLeftPageCount"
            @outputSolidDataArray="getLeftSolidDataArray"
            @ReRender="TargetCanvasReRender"
            @SyncScrollingPosition="(top: number) => SyncScrollingPosition(top, 'left')"
            @close-loading="closeLoading"
            @open-loading="openLoading"
            v-loading="pageLoadingLeft"
            element-loading-background="rgba(255, 255, 255, 1)"
            class="shadow-xl rounded-12px bg-#f9fbff min-w-0 overflow-hidden"
          ></CanvasForDoc>
          <TargetCanvas
            ref="TargetCanvasRef"
            :totalChildHeight="totalChildHeight"
            :leftDomRef="leftDomRef"
            :rightDomRef="rightDomRef"
            :leftSolidArray="selectedDomSolidArray"
            :rightSolidArray="selectedDomRightSolidArray"
            @dataAsync="dataAsync"
            class="shrink-0 min-w-0"
          ></TargetCanvas>
          <CanvasForDoc
            ref="rightDomRef"
            v-if="rightPages.length > 0"
            :pages="rightPages"
            :markDomList="rightMarkData"
            solidPosition="right"
            :totalPageCount="totalRightPageCount"
            @outputSolidDataArray="getRightSoldDataArray"
            @ReRender="TargetCanvasReRender"
            @SyncScrollingPosition="(top: number) => SyncScrollingPosition(top, 'right')"
            @close-loading="closeLoading"
            @open-loading="openLoading"
            v-loading="pageLoadingRight"
            element-loading-background="rgba(255, 255, 255, 1)"
            class="shadow-xl rounded-12px bg-#f9fbff min-w-0 overflow-hidden"
          ></CanvasForDoc>
        </div>
      </div>
      <OverView
        v-if="(doc.summary?.totalDiffs ?? 0) > 0"
        :summaryData="doc.summary"
        :mark-data="overviewData"
        @goPageAndActiveItem="goPageAndActiveItem"
        class="shrink-0"
      ></OverView>
    </div>
  </div>
</template>

<script lang="ts" setup>
/**
 * 三栏：原文档 | 中间连线列 | 对比文档，右侧浮出概览面板。
 *
 * 与参考项目的差异（有意为之）：
 *   - 数据不再自己轮询（参考项目的 useContractData 轮询的是另一套后端响应结构），
 *     改成由父级传入 renderData，数据来源仍是 @/api/compare。
 *   - 页面图片 URL 由 baseURL 拼出来（dev 下是 vite 代理的 /api）。
 */
import { computed, nextTick, ref, watch } from 'vue'
import CanvasForDoc from './components/CanvasForDoc.vue'
import TargetCanvas from './components/TargetCanvas.vue'
import OverView from './components/OverView.vue'
import { provideDiffState } from './composables/useDiffState'
import { extractMarkData, initializePages } from './common'
import type { PageData } from '@/api/compare'
import type { MarkData, SolidDataItem, ViewDiffDocFieldBO, ViewPageData } from './model'

const props = withDefaults(
  defineProps<{
    /** 后端返回的 renderData（TaskData['renderData']），没有结果时为 null */
    renderData: ViewDiffDocFieldBO | null
    /** 页面图片的前缀：dev 下是 '/api'（vite 代理），打包后是 http://127.0.0.1:<端口> */
    baseUrl?: string
  }>(),
  { baseUrl: '' },
)

const diffState = provideDiffState()

const leftDomRef = ref()
const rightDomRef = ref()
const TargetCanvasRef = ref()
const selectedDomSolidArray = ref<SolidDataItem[]>([])
const selectedDomRightSolidArray = ref<SolidDataItem[]>([])
const totalChildHeight = ref(0)
const pageLoadingLeft = ref(false)
const pageLoadingRight = ref(false)

/** 已经初始化过（补过 uuid、清过 solidActive）的本地副本 */
const doc = ref<ViewDiffDocFieldBO | null>(null)

/** data:/http(s): 这类已经是绝对地址，不要再拼前缀（示例数据用的是 data URI） */
const withBase = (image: string): string =>
  /^(data:|https?:|blob:)/.test(image) ? image : `${props.baseUrl}${image}`

const toViewPages = (pages: PageData[]): ViewPageData[] =>
  pages.map((page) => ({
    ...page,
    image: withBase(page.image),
    uuid: page.uuid ?? '',
    diffs: page.diffs.map((diff) => ({ ...diff })),
  }))

watch(
  () => props.renderData,
  (rd) => {
    if (!rd) {
      doc.value = null
      return
    }
    const next: ViewDiffDocFieldBO = {
      old: { name: rd.old.name, pages: toViewPages(rd.old.pages) },
      new: { name: rd.new.name, pages: toViewPages(rd.new.pages) },
      summary: { ...rd.summary },
    }
    // uuid / solidActive 只在数据首次到达时初始化，重复调用会清掉用户的激活状态
    initializePages(next.old.pages)
    initializePages(next.new.pages)
    doc.value = next
  },
  { immediate: true, deep: true },
)

const leftPages = computed(() => doc.value?.old.pages ?? [])
const rightPages = computed(() => doc.value?.new.pages ?? [])
const totalLeftPageCount = computed(() => leftPages.value.length)
const totalRightPageCount = computed(() => rightPages.value.length)

const leftMarkData = computed<MarkData[]>(() => extractMarkData(leftPages.value))
const rightMarkData = computed<MarkData[]>(() => extractMarkData(rightPages.value))

const overviewData = computed(() => ({
  old: leftMarkData.value,
  new: rightMarkData.value,
}))

watch(
  () => doc.value,
  (newData) => {
    if (newData) {
      nextTick(() => {
        totalChildHeight.value = updateChildElementsHeight()
      })
    }
  },
  { once: true },
)

/** 左侧内容区（虚拟容器里的图片）的总高度，TargetCanvas 的 SVG 要用它撑高 */
const updateChildElementsHeight = (): number => {
  const targetElement = leftDomRef.value?.$el?.firstChild?.firstChild as HTMLElement | undefined
  if (!targetElement) return 0
  let total = 0
  Array.from(targetElement.children).forEach((child) => {
    const el = child as HTMLElement
    const marginBottom = parseFloat(getComputedStyle(el).marginBottom) || 0
    total += el.offsetHeight + marginBottom
  })
  return total
}

const getLeftSolidDataArray = (val: SolidDataItem[]) => {
  selectedDomSolidArray.value = val
  totalChildHeight.value = updateChildElementsHeight()
  // 带上中间列当前的滚动位置，否则滚动中重画会把连线拉回文档顶部
  TargetCanvasRef.value.init({ mid: TargetCanvasRef.value.$el.scrollTop || 0 })
}

const getRightSoldDataArray = (val: SolidDataItem[]) => {
  selectedDomRightSolidArray.value = val
}

const TargetCanvasReRender = () => {
  requestAnimationFrame(() => {
    TargetCanvasRef.value.init({
      left: TargetCanvasRef.value.$el.scrollTop || 0,
      mid: 0,
    })
  })
}

const closeLoading = (side: 'left' | 'right') => {
  if (side === 'left') pageLoadingLeft.value = false
  else pageLoadingRight.value = false
  nextTick(() => {
    totalChildHeight.value = updateChildElementsHeight()
    TargetCanvasReRender()
  })
}

const openLoading = (side: 'left' | 'right') => {
  if (side === 'left') pageLoadingLeft.value = true
  else pageLoadingRight.value = true
}

const goPageAndActiveItem = async (page: number, pairId: string) => {
  diffState.setActive(pairId, !diffState.isActive(pairId))
  leftDomRef.value?.goToPage(page)
  rightDomRef.value?.goToPage(page)
  nextTick(() => {
    TargetCanvasRef.value.$el.scrollTo({ top: leftDomRef.value.scrollTop, behavior: 'auto' })
    TargetCanvasReRender()
  })
}

const SyncScrollingPosition = (top: number, source: 'left' | 'right') => {
  const targetElement = TargetCanvasRef.value?.$el as HTMLElement | undefined
  if (targetElement) {
    targetElement.scrollTo({ top, behavior: 'auto' })
  }
  const peerRef = source === 'left' ? rightDomRef : leftDomRef
  if (peerRef.value) {
    const peerContainer = peerRef.value.$el?.querySelector('.overflow-auto') as HTMLElement
    if (peerContainer) {
      peerContainer.scrollTo({ top, behavior: 'auto' })
    }
  }
}

const dataAsync = async () => {
  if (!leftDomRef.value?.currentPage || !rightDomRef.value?.currentPage) return
  if (leftDomRef.value.currentPage === rightDomRef.value.currentPage) return
  rightDomRef.value?.goToPage(leftDomRef.value.currentPage)
}
</script>

<style lang="scss" scoped>
.diff_docs ::-webkit-scrollbar {
  display: none;
}
</style>
