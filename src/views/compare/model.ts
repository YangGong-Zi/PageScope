/**
 * 差异视图层的类型 —— 与 fe-gewu-contract 的 contract-result/model.ts 对应。
 *
 * ⚠️ 契约字段不在这里重复定义：页面/差异的唯一来源是 server/app/schema.py
 *    （前端侧是 @/api/compare）。这里只补「契约里没有、纯客户端」的部分。
 */
import type { DiffRegion, PageData } from '@/api/compare'
import type { DiffType } from '@common/constants'

// 颜色沿用 fe-gewu-contract 的命名，值仍取自 @common/constants，不复制一份
export { DiffTypeColor as DiffTypeColorMap } from '@common/constants'

export type { DiffType }

/** 差异类型 → i18n key。文案放在 src/i18n/locales，不要放回 common（那是前后端共享层）。 */
export const DIFF_TYPE_I18N_KEY = {
  added: 'diff.type.added',
  removed: 'diff.type.removed',
  modified: 'diff.type.modified',
  reference: 'diff.type.reference',
} as const satisfies Record<DiffType, string>

/** 前端契约的 BoundingBox：像素坐标，原点在页面左上。 */
export interface BoundingBox {
  left: number
  top: number
  width: number
  height: number
}

/** 契约的 DiffRegion + 客户端态。 */
export interface ViewDiffRegion extends DiffRegion {
  /** 是否被概览面板钉住（只影响概览条的描边）。 */
  solidActive?: boolean
}

export interface ViewPageData extends Omit<PageData, 'diffs'> {
  diffs: ViewDiffRegion[]
}

export interface ViewDiffDocFieldBO {
  old: { name: string; pages: ViewPageData[] }
  new: { name: string; pages: ViewPageData[] }
  summary: {
    totalDiffs: number
    additions: number
    deletions: number
    replacements: number
  }
}

/**
 * 实线数据项 —— 传给 TargetCanvas 画连线用。
 *
 * `top` 是标记在整份文档里的**绝对**纵坐标（已含页码累积偏移），
 * `width/left/right` 是把差异引到画布边缘那一段虚线的几何。
 */
export interface SolidDataItem {
  words?: string
  active?: boolean
  top: number
  width: number
  right?: number
  left?: number
  diffType?: DiffType
  solidActive: boolean
  page: number
  diffIndex?: number
  pairId?: string
}

/** 标记数据 —— 由 extractMarkData 从页面差异里提取。 */
export interface MarkData {
  words?: string
  location: BoundingBox
  diffType?: DiffType
  page: number
  pageHeight: number
  pairId?: string
  active?: boolean
  solidActive: boolean
  /** 1-based 的「伪页码」，即该页在数组里的序号，用于累加偏移。 */
  fakePage?: number
  diffIndex?: number
}
