<template>
  <div class="relative flex-1 h-full">
    <div
      class="relative w-full h-full overflow-y-auto overflow-x-hidden"
      ref="canvasContentRef"
      @scroll="onContainerScroll"
    >
      <div ref="canvasCollection" :style="{ height: `${vs.totalHeight}px`, position: 'relative' }">
        <img
          v-for="page in vs.visiblePages"
          :key="page.uuid"
          class="block mx-auto object-contain w-full absolute left-0 right-0"
          :style="{
            top: `${page.offsetY}px`,
            height: `${vs.pageHeight}px`,
          }"
          :src="page.imgUrl"
          :data-page="page.page"
          @load="handleImageLoad($event, page.virtualIndex === 0)"
          alt=""
        />
        <div
          class="absolute top-0 left-0 w-full h-full bg-transparent flex flex-col items-center justify-center pointer-events-none"
          :style="{ height: `${vs.totalHeight}px` }"
          ref="canvasMask"
        >
          <div class="relative h-full" :style="{ width: `${canvasMaskWidth}px` }">
            <!-- 实心差异框：按缩放后的页内坐标定位 -->
            <div
              v-for="(item, index) in selectedDomArray"
              :key="index"
              class="absolute z-1 border-solid pointer-events-auto"
              v-show="item.active"
              :style="{
                border: `1px solid ${DiffTypeColorMap[item?.diffType ?? 'modified']}`,
                top: item.location.top + 'px',
                left: item.location.left + 'px',
                width: item.location.width + 'px',
                height: item.location.height + 'px',
              }"
              :data-pari-id="item.pairId"
            ></div>
            <!-- 虚线延伸框：把差异从框边缘引到画布边缘，只有激活的 pairId 才显示 -->
            <div
              v-for="(item, index) in selectedDomSolidArray"
              :key="index"
              class="absolute z-0 border-1px border-dashed pointer-events-auto"
              v-show="diffState.isActive(item.pairId)"
              :style="{
                border: `1px dashed ${DiffTypeColorMap[item?.diffType ?? 'modified']}`,
                top: item.top + 'px',
                width: item.width + 'px',
                right: item.right + 'px',
                left: item.left + 'px',
              }"
            ></div>
          </div>
        </div>
      </div>
    </div>

    <div
      v-if="props.showPageControl"
      class="absolute top-8 z-10 flex items-center bg-[var(--app-surface)] shadow-lg rounded-md border border-[var(--app-border)] p-4 gap-4"
      :class="pageControlSide === 'right' ? 'right-8' : 'left-8'"
    >
      <div class="flex items-center gap-2">
        <el-button size="small" :icon="ArrowLeft" @click="prevPage" :disabled="currentPage <= 1"></el-button>
        <el-input-number
          class="h-24px w-55px"
          v-model="currentPage"
          :placeholder="t('diff.pagePlaceholder')"
          @blur="goToPage(currentPage)"
          @keydown.enter="goToPage(currentPage)"
          :controls="false"
          :step="1"
          :step-strictly="true"
          :min="1"
          :max="totalPage"
          :precision="0"
        />
        <el-button
          size="small"
          :icon="ArrowRight"
          @click="nextPage"
          :disabled="currentPage >= totalPage"
        ></el-button>
      </div>
    </div>
  </div>
</template>

<script lang="ts" setup>
/**
 * 单侧文档画布 —— 对应 fe-gewu-contract 的 contract-result/components/CanvasForDoc.vue。
 *
 * 三层结构：
 *   1. 虚拟滚动的页面图片（绝对定位，只有视口附近几页在 DOM 里）
 *   2. 盖在图片上的遮罩层：实心差异框（bbox × 缩放比）
 *   3. 同层的虚线延伸框：从差异框边缘拉到画布边缘，通向中间的连线列
 *
 * ⚠️ 这里的「实线」指的是虚线延伸框（solidPosition 侧），命名词义见 common/index.ts。
 */
import { computed, nextTick, onMounted, onUnmounted, reactive, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { throttle } from 'lodash'
import { ArrowLeft, ArrowRight } from '@element-plus/icons-vue'
import { DiffTypeColorMap, type MarkData, type SolidDataItem, type ViewPageData } from '../model'
import {
  calculateImageOffset,
  calculateScaledLocation,
  createSolidItemsForLeft,
  createSolidItemsForRight,
  detectVisiblePage,
} from '../common'
import { useDiffState } from '../composables/useDiffState'
import { useVirtualScroll } from '../composables/useVirtualScroll'

const props = withDefaults(
  defineProps<{
    pages: ViewPageData[]
    markDomList?: MarkData[]
    solidPosition?: 'left' | 'right'
    /** 翻页控件停靠位置；不传时按 solidPosition 决定（右侧文档默认右上角）。 */
    pageControlPosition?: 'left' | 'right'
    showPageControl?: boolean
    totalPageCount?: number
  }>(),
  {
    solidPosition: 'left',
    showPageControl: true,
    totalPageCount: 1,
  },
)

const emits = defineEmits([
  'outputSolidDataArray',
  'ReRender',
  'closeLoading',
  'openLoading',
  'SyncScrollingPosition',
])

const diffState = useDiffState()
const { t } = useI18n()

const canvasContentRef = ref<HTMLElement>()
const canvasCollection = ref<HTMLElement | null>()
const canvasMask = ref<HTMLElement>()
const canvasMaskWidth = ref(0)
const selectedDomArray = ref<MarkData[]>()
const selectedDomSolidArray = ref<SolidDataItem[]>()
const AspectRatio = ref(1)
const currentPage = ref(1)
const totalPage = computed(() => props.totalPageCount)

/** 翻页控件的停靠侧：显式配置优先，否则跟随文档所在侧。 */
const pageControlSide = computed(
  () => props.pageControlPosition ?? (props.solidPosition === 'right' ? 'right' : 'left'),
)

const imageAspectRatio = ref(1)
const originalPageHeight = computed(() => props.pages[0]?.height ?? 0)

const vs = reactive(
  useVirtualScroll({
    pages: computed(() => props.pages),
    imageAspectRatio,
    originalPageHeight,
  }),
)

const throttledDetectPage = throttle(() => {
  const detectedPage = detectVisiblePage(
    canvasCollection.value,
    canvasContentRef.value,
    currentPage.value,
  )
  // 只有检测到有效页面时才更新
  if (detectedPage > 0) {
    currentPage.value = detectedPage
  }
}, 100)

watch(
  () => props.pages,
  (newPages) => {
    if (newPages && newPages.length > 0) {
      emits('openLoading', props.solidPosition)
      nextTick(() => {
        if (canvasContentRef.value) vs.updateViewport(canvasContentRef.value)
      })
    }
  },
)

watch(
  () => props.markDomList,
  () => {
    nextTick(() => renderLine())
  },
  { deep: true },
)

onMounted(() => {
  if (props.pages?.length) {
    emits('openLoading', props.solidPosition)
  }
  if (canvasContentRef.value) {
    vs.updateViewport(canvasContentRef.value)
  }
  nextTick(() => {
    currentPage.value = detectVisiblePage(
      canvasCollection.value,
      canvasContentRef.value,
      currentPage.value,
    )
  })
})

onUnmounted(() => {
  throttledDetectPage.cancel()
})

const onContainerScroll = (e: Event) => {
  vs.onScroll(e)
  emits('ReRender')
  throttledDetectPage()
}

const renderLine = () => {
  // 1. 校验数据
  if (!props?.markDomList?.length) {
    selectedDomArray.value = []
    selectedDomSolidArray.value = []
    emits('outputSolidDataArray', [])
    return
  }

  // 2. 计算缩放后的标记位置
  selectedDomArray.value = props.markDomList.map((item) =>
    calculateScaledLocation(item, AspectRatio.value, vs.SPACING),
  )

  // 3. 计算图片偏移量
  const containerWidth = canvasMask.value?.clientWidth ?? 0
  const imgLeft = calculateImageOffset(containerWidth, canvasMaskWidth.value)

  // 4. 按侧别生成虚线延伸框
  if (props.solidPosition === 'left') {
    selectedDomSolidArray.value = createSolidItemsForLeft(
      selectedDomArray.value,
      containerWidth,
      canvasMaskWidth.value,
      imgLeft,
    )
  } else if (props.solidPosition === 'right') {
    selectedDomSolidArray.value = createSolidItemsForRight(selectedDomArray.value, imgLeft)
  } else {
    console.warn('Invalid solidPosition')
    selectedDomSolidArray.value = []
  }

  // 5. 输出给 TargetCanvas 画连线
  emits('outputSolidDataArray', selectedDomSolidArray.value)
}

/**
 * 首图加载完成 → 确定缩放比与遮罩宽度 → 再算一次标记位置。
 * 缩放比必须等图片真正渲染出来才知道，所以这里是整条链路的起点。
 */
const handleImageLoad = (e: Event, isFirst: boolean) => {
  const img = e.target as HTMLImageElement
  if (isFirst) {
    const naturalWidth = img.naturalWidth
    const renderedWidth = img.width
    canvasMaskWidth.value = renderedWidth
    AspectRatio.value = renderedWidth / naturalWidth
    imageAspectRatio.value = renderedWidth / naturalWidth
    nextTick(() => {
      renderLine()
      emits('closeLoading', props.solidPosition)
    })
  }
}

const prevPage = () => {
  if (currentPage.value > 1) {
    currentPage.value--
    goToPage(currentPage.value)
  }
}

const nextPage = () => {
  if (currentPage.value < totalPage.value) {
    currentPage.value++
    goToPage(currentPage.value)
  }
}

const goToPage = async (page: number) => {
  if (!canvasContentRef.value) return
  vs.scrollToPage(page, canvasContentRef.value)
  currentPage.value = page
  await nextTick()
}

defineExpose({
  goToPage,
  currentPage,
  scrollTop: computed(() => vs.scrollTop),
})
</script>

<style lang="scss" scoped>
.canvas-scrollbar {
  // WebKit 内核浏览器（Chrome、Safari、Edge）
  &::-webkit-scrollbar {
    width: 6px;
    height: 0;
  }

  &::-webkit-scrollbar-track {
    background: transparent;
    border-radius: 3px;
  }

  &::-webkit-scrollbar-thumb {
    background-color: rgba(144, 147, 153, 0.3);
    border-radius: 3px;
    transition: background-color 0.2s ease;

    &:hover {
      background-color: rgba(144, 147, 153, 0.5);
    }
  }

  &::-webkit-scrollbar-corner {
    background: transparent;
  }

  // Firefox 浏览器
  scrollbar-width: thin;
  scrollbar-color: rgba(144, 147, 153, 0.3) transparent;
}
</style>
