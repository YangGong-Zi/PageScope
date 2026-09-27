/**
 * 示例数据 —— 只在开发模式下用（App.vue 里的「示例数据」开关）。
 *
 * 为什么需要：diff 引擎还没接（server 侧 pipeline.py 里是 TODO），真实请求返回的
 * diffs 恒为空数组。没有这个开关，框、虚线、连线、概览面板搬到前端来之后全是空的，
 * 根本没法验证几何算得对不对。
 *
 * 页面图用 data URI 现画（CSP 的 img-src 里有 data:），尺寸与真实 A4 @150dpi 一致
 * （1240 × 1755），所以缩放比、页面间距、跨页偏移的算法走的是和真实数据一样的路径。
 */
import type { BoundingBox } from './model'
import type { ViewDiffDocFieldBO, ViewDiffRegion, ViewPageData } from './model'

const PAGE_W = 1240
const PAGE_H = 1755

/** 行文本的基线与框的换算：字号 34，框取基线上下各留白 */
const lineTop = (i: number) => 260 + i * 62 - 30
const lineBox = (i: number, width = 640): BoundingBox => ({
  left: 108,
  top: lineTop(i),
  width,
  height: 44,
})

const pageImage = (title: string, lines: string[], subtitle: string): string => {
  const rows = lines
    .map(
      (text, i) =>
        `<text x="110" y="${260 + i * 62}" font-size="34" font-family="Helvetica" fill="#374151">${text}</text>`,
    )
    .join('')
  const svg =
    `<svg xmlns="http://www.w3.org/2000/svg" width="${PAGE_W}" height="${PAGE_H}" viewBox="0 0 ${PAGE_W} ${PAGE_H}">` +
    `<rect width="100%" height="100%" fill="#ffffff"/>` +
    `<rect x="60" y="60" width="${PAGE_W - 120}" height="${PAGE_H - 120}" fill="none" stroke="#e5e7eb" stroke-width="3"/>` +
    `<text x="110" y="150" font-size="46" font-weight="bold" font-family="Helvetica" fill="#111827">${title}</text>` +
    `<text x="110" y="196" font-size="28" font-family="Helvetica" fill="#9ca3af">${subtitle}</text>` +
    rows +
    `<text x="${PAGE_W / 2}" y="${PAGE_H - 90}" font-size="26" text-anchor="middle" font-family="Helvetica" fill="#9ca3af">— 第 ${subtitle.match(/\d+/)?.[0] ?? '1'} 页 —</text>` +
    `</svg>`
  return `data:image/svg+xml;charset=utf-8,${encodeURIComponent(svg)}`
}

const diff = (
  page: number,
  text: string,
  bbox: BoundingBox,
  diffType: ViewDiffRegion['diffType'],
  pairId: string,
): ViewDiffRegion => ({ page, text, bbox, diffType, pairId, conf: null })

const page = (
  index: number,
  title: string,
  body: string[],
  diffs: ViewDiffRegion[],
): ViewPageData => ({
  page: index + 1,
  image: pageImage(title, body, `第 ${index + 1} 页 / 2`),
  width: PAGE_W,
  height: PAGE_H,
  diffs,
  totalBboxCount: diffs.length,
  uuid: '',
})

const OLD_BODY = [
  '甲方：北京示例科技有限公司',
  '乙方：上海测试信息技术有限公司',
  '合同金额：人民币 100,000 元',
  '服务期限：2024 年 1 月 1 日至 2024 年 12 月 31 日',
  '付款方式：验收合格后 30 日内一次性支付',
  '违约责任：任何一方违约，赔偿对方直接经济损失',
]

const NEW_BODY = [
  '甲方：北京示例科技有限公司（已更名）',
  '乙方：上海测试信息技术有限公司',
  '合同金额：人民币 120,000 元',
  '服务期限：2024 年 1 月 1 日至 2024 年 12 月 31 日',
  '付款方式：验收合格后 30 日内一次性支付',
  '违约责任：任何一方违约，赔偿对方直接经济损失',
  '附加条款：本协议保密义务在终止后仍持续两年',
]

export const MOCK_RENDER_DATA: ViewDiffDocFieldBO = {
  old: {
    name: '示例_旧版.pdf',
    pages: [
      page(0, '服务合同', OLD_BODY, [
        diff(1, OLD_BODY[0], lineBox(0), 'modified', 'demo-1'),
        diff(1, OLD_BODY[2], lineBox(2), 'removed', 'demo-2'),
      ]),
      page(1, '附件一：报价明细', ['项目一：需求分析  20,000 元', '项目二：开发实施  50,000 元'], [
        diff(2, '项目二：开发实施  50,000 元', lineBox(1), 'modified', 'demo-3'),
      ]),
    ],
  },
  new: {
    name: '示例_新版.pdf',
    pages: [
      page(0, '服务合同', NEW_BODY, [
        diff(1, NEW_BODY[0], lineBox(0), 'modified', 'demo-1'),
        diff(1, NEW_BODY[2], lineBox(2), 'added', 'demo-2'),
      ]),
      page(1, '附件一：报价明细', ['项目一：需求分析  20,000 元', '项目二：开发实施  60,000 元'], [
        diff(2, '项目二：开发实施  60,000 元', lineBox(1), 'modified', 'demo-3'),
      ]),
    ],
  },
  summary: {
    totalDiffs: 3,
    additions: 1,
    deletions: 1,
    replacements: 1,
  },
}
