/**
 * 差异视图的公共几何计算 —— 与 fe-gewu-contract 的 contract-result/common/index.ts 对应。
 *
 * 这里全是纯函数：输入页面数据/容器尺寸，输出位置数字，不碰 DOM 状态。
 * 坐标换算集中在文件里，组件只负责把算好的数字塞进 style。
 */
import type { MarkData, SolidDataItem, ViewPageData } from '../model'

/**
 * 生成页面唯一键。
 *
 * ⚠️ 不用 crypto.randomUUID：它要求安全上下文，打包后 WebView 走 tauri:// 协议时
 *    可能取不到。这里只当 DOM key 用，不需要密码学强度。
 */
const generateUUID = (): string => {
  if (typeof crypto !== 'undefined' && typeof crypto.randomUUID === 'function') {
    return crypto.randomUUID().replace(/-/g, '')
  }
  let out = ''
  for (let i = 0; i < 32; i += 1) out += Math.floor(Math.random() * 16).toString(16)
  return out
}

/**
 * 检测视口里当前显示的是第几页（可见比例最高的那页）。
 * 返回 0 表示「没检测到有效页」，调用方应保持原页码不变。
 */
export const detectVisiblePage = (
  domCollection: HTMLElement | null | undefined,
  viewportDom: HTMLElement | null | undefined,
  currentPage: number,
): number => {
  if (!domCollection || !viewportDom) return 0

  const children = Array.from(domCollection.children) as HTMLElement[]
  const viewportRect = viewportDom.getBoundingClientRect()
  let maxVisibleRatio = 0
  let visiblePageNumber = 1

  children.forEach((child, index) => {
    const childRect = child.getBoundingClientRect()
    const childHeight = childRect.bottom - childRect.top
    const pageAttr = child.getAttribute('data-page')
    const parsedPage = pageAttr ? parseInt(pageAttr, 10) : index + 1

    if (childHeight <= 0) return

    const visibleTop = Math.max(childRect.top, viewportRect.top)
    const visibleBottom = Math.min(childRect.bottom, viewportRect.bottom)
    const visibleHeight = Math.max(0, visibleBottom - visibleTop)
    const visibleRatio = visibleHeight / childHeight

    if (visibleRatio > maxVisibleRatio) {
      maxVisibleRatio = visibleRatio
      visiblePageNumber = parsedPage
    }
  })

  return maxVisibleRatio > 0.1 && visiblePageNumber !== currentPage ? visiblePageNumber : 0
}

/**
 * 从页面数据里提取标记。
 *
 * ⚠️ location.top 要加上「该页之前所有页的原始高度」——因为整卷页面是首尾相接
 *    排布的，而 bbox 是页内局部坐标。这里加的是**原始像素**高度，
 *    缩放和页面间距留到 calculateScaledLocation 一并处理。
 */
export const extractMarkData = (pages: ViewPageData[]): MarkData[] =>
  pages.flatMap((page, i) =>
    page.diffs.map((diff, index) => {
      const tmpLocation = { ...diff.bbox }
      tmpLocation.top = diff.bbox.top + i * page.height
      return {
        words: diff.text,
        location: tmpLocation,
        diffType: diff.diffType,
        diffIndex: index,
        page: diff.page,
        pageHeight: page.height,
        pairId: diff.pairId,
        fakePage: i + 1,
        active: true,
        solidActive: !!diff.solidActive,
      }
    }),
  )

/**
 * 初始化页面：补 uuid、把差异的 solidActive 归零。
 *
 * 只在数据首次到达时调用一次——重复调用会把用户点开的激活状态清掉。
 */
export const initializePages = (pages: ViewPageData[]): ViewPageData[] => {
  pages.forEach((page) => {
    page.uuid = generateUUID()
    page.diffs.forEach((diff) => {
      diff.solidActive = false
    })
  })
  return pages
}

/** 按滚动比例同步两个滚动容器。 */
export const syncScroll = (sourceElement: HTMLElement, targetElement: HTMLElement): void => {
  if (!sourceElement || !targetElement) {
    console.warn('syncScroll: sourceElement or targetElement is null')
    return
  }
  const sourceMaxScroll = sourceElement.scrollHeight - sourceElement.clientHeight
  if (sourceMaxScroll === 0) {
    targetElement.scrollTo({ top: 0, behavior: 'auto' })
    return
  }
  const scrollRatio = Math.max(0, Math.min(1, sourceElement.scrollTop / sourceMaxScroll))
  const targetMaxScroll = targetElement.scrollHeight - targetElement.clientHeight
  const targetScrollTop = scrollRatio * targetMaxScroll
  targetElement.scrollTo({
    top: Math.max(0, Math.min(targetScrollTop, targetMaxScroll)),
    behavior: 'auto',
  })
}

/** 计算容器内所有子元素的高度总和（含 margin-bottom）。 */
export const calculateChildrenHeight = (
  parentElement: HTMLElement | null | undefined,
): number => {
  if (!parentElement) return 0
  let totalHeight = 0
  Array.from(parentElement.children).forEach((child) => {
    const el = child as HTMLElement
    const marginBottom = parseFloat(getComputedStyle(el).marginBottom) || 0
    totalHeight += el.offsetHeight + marginBottom
  })
  return totalHeight
}

/**
 * 把标记的原始坐标换算成渲染坐标。
 *
 * scale 之外还要加上页面之间的间距：第 N 页的上边距 = (N-1) × 页面间距。
 */
export const calculateScaledLocation = (
  item: MarkData,
  aspectRatio: number,
  spacingNum: number,
): MarkData => {
  const tmpObj = { ...item }
  tmpObj.location = {
    ...item.location,
    top: item.location.top * aspectRatio + ((item.fakePage as number) - 1) * spacingNum,
    left: item.location.left * aspectRatio,
    width: item.location.width * aspectRatio,
    height: item.location.height * aspectRatio,
  }
  tmpObj.location.top = Number(tmpObj.location.top.toFixed(2))
  return tmpObj
}

/** 图片在容器里居中后，左侧的空白宽度。 */
export const calculateImageOffset = (containerWidth: number, canvasWidth: number): number =>
  Number(((containerWidth - canvasWidth) / 2).toFixed(2))

/** 实线项的基础字段：取标记的垂直中点，连线从框的腰部引出。 */
export const createSolidItem = (
  item: MarkData,
  extra: { width: number; left?: number; right?: number },
): SolidDataItem => ({
  diffType: item.diffType,
  top: Number((item.location.top + item.location.height / 2).toFixed(2)),
  solidActive: item.solidActive,
  page: item.page,
  diffIndex: item.diffIndex,
  words: item.words,
  pairId: item.pairId,
  ...extra,
})

/** 左侧：虚线从差异框的右边缘拉到画布右缘，所以算的是「剩余宽度」。 */
export const createSolidItemsForLeft = (
  items: MarkData[],
  containerWidth: number,
  canvasWidth: number,
  imgLeft: number,
): SolidDataItem[] => {
  const solidRight = Number((containerWidth - (canvasWidth + imgLeft)).toFixed(2))
  return items.map((item) =>
    createSolidItem(item, {
      width: Number((containerWidth - item.location.width - item.location.left - imgLeft).toFixed(2)),
      right: -solidRight,
    }),
  )
}

/** 右侧：虚线从差异框的左边缘拉到画布左缘，算的是「左侧已占宽度」。 */
export const createSolidItemsForRight = (
  items: MarkData[],
  imgLeft: number,
): SolidDataItem[] =>
  items.map((item) =>
    createSolidItem(item, {
      width: Number((imgLeft + item.location.left).toFixed(2)),
      left: -imgLeft,
    }),
  )
