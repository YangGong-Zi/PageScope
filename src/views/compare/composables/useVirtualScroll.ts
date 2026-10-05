/**
 * 虚拟滚动 —— 与 fe-gewu-contract 的 contract-result/composables/useVirtualScroll.ts 对应。
 *
 * 页面是首尾相接绝对定位的，只把视口附近（上下各多 BUFFER_SIZE 页）的图放进 DOM。
 * 每页的渲染高度 = 原始高度 × 缩放比，缩放比由第一张图 onload 后确定。
 */
import { computed, ref, type Ref } from 'vue'
import { BUFFER_SIZE, PAGE_SPACING } from '@common/constants'
import type { MarkData, ViewPageData } from '../model'
import { extractMarkData } from '../common'

/** 虚拟滚动里的可见页项 */
export interface VirtualPageItem extends ViewPageData {
  /** 页面图片地址（image 的别名，方便模板直接用） */
  imgUrl: string
  /** 在全量 pages 里的索引 */
  virtualIndex: number
  /** 该页在虚拟容器里的绝对 Y 偏移 */
  offsetY: number
}

interface VirtualScrollOptions {
  /** 全量页面数据 */
  pages: Ref<ViewPageData[]>
  /** 图片缩放比 = 渲染宽度 / 原图宽度，首图加载后确定 */
  imageAspectRatio: Ref<number>
  /** 原图页面高度 */
  originalPageHeight: Ref<number>
}

export function useVirtualScroll(options: VirtualScrollOptions) {
  const { pages, imageAspectRatio, originalPageHeight } = options

  const scrollTop = ref(0)
  const viewportHeight = ref(0)

  /** 单页渲染高度 */
  const pageHeight = computed(() => originalPageHeight.value * imageAspectRatio.value)

  /** 单页占位高度（含间距） */
  const singlePageTotalHeight = computed(() => pageHeight.value + PAGE_SPACING)

  /** 虚拟容器总高度，用来撑出滚动条 */
  const totalHeight = computed(() => {
    if (!pageHeight.value || !pages.value.length) return 0
    return pages.value.length * singlePageTotalHeight.value - PAGE_SPACING
  })

  const visibleRange = computed(() => {
    if (!pageHeight.value) return { start: 0, end: -1 }
    const start = Math.max(
      0,
      Math.floor(scrollTop.value / singlePageTotalHeight.value) - BUFFER_SIZE,
    )
    const end = Math.min(
      pages.value.length - 1,
      Math.ceil((scrollTop.value + viewportHeight.value) / singlePageTotalHeight.value) + BUFFER_SIZE,
    )
    return { start, end }
  })

  const visiblePages = computed<VirtualPageItem[]>(() => {
    const { start, end } = visibleRange.value
    if (start > end) return []
    return pages.value.slice(start, end + 1).map((page, i) => ({
      ...page,
      imgUrl: page.image,
      virtualIndex: start + i,
      offsetY: (start + i) * singlePageTotalHeight.value,
    }))
  })

  /** 全量标记（绝对坐标，始终正确） */
  const allMarkData = computed<MarkData[]>(() => extractMarkData(pages.value))

  /** 只保留可见页的标记，减少 DOM 节点 */
  const visibleMarkData = computed<MarkData[]>(() => {
    const { start, end } = visibleRange.value
    if (start > end) return []
    return allMarkData.value.filter(
      (m) => m.fakePage !== undefined && m.fakePage >= start + 1 && m.fakePage <= end + 1,
    )
  })

  const onScroll = (e: Event) => {
    const el = e.target as HTMLElement
    scrollTop.value = el.scrollTop
    viewportHeight.value = el.clientHeight
  }

  const updateViewport = (el: HTMLElement) => {
    viewportHeight.value = el.clientHeight
  }

  const scrollToPage = (page: number, container: HTMLElement) => {
    const index = pages.value.findIndex((p) => p.page === page)
    if (index === -1) return
    container.scrollTo({ top: index * singlePageTotalHeight.value, behavior: 'auto' })
    // ⚠️ 程序化滚动不必等 scroll 事件：浏览器派发 scroll 是异步的，只靠 onScroll
    //    会让 scrollTop 慢一个事件循环。goToPage 之后（比如 goPageAndActiveItem
    //    要把中间列滚到同一位置）读到的就会是上一次的旧值。
    scrollTop.value = container.scrollTop
  }

  const detectCurrentPage = computed(() => {
    if (!pageHeight.value) return 1
    const index = Math.floor(scrollTop.value / singlePageTotalHeight.value)
    return pages.value[index]?.page ?? 1
  })

  return {
    scrollTop,
    viewportHeight,
    totalHeight,
    pageHeight,
    singlePageTotalHeight,
    visibleRange,
    visiblePages,
    allMarkData,
    visibleMarkData,
    onScroll,
    updateViewport,
    scrollToPage,
    detectCurrentPage,
    SPACING: PAGE_SPACING,
  }
}
