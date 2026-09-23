<script setup lang="ts">
/**
 * 单页渲染：页面图 + 差异框。
 *
 * ⚠️ 关键设计：**差异框用页内局部坐标，不做任何全局偏移计算**。
 *
 * fe-gewu-contract 里那套 calculateScaledLocation + fakePage 累积偏移，
 * 是因为所有页面共用一个绝对定位层，必须算「这页在整卷里的绝对位置」。
 * 那个计算最容易出 bug，而且页数一多就卡。
 *
 * 这里改成每页一个独立容器（position: relative），框直接按 bbox 定位。
 * 缩放交给外层 transform，滚动交给外层虚拟滚动。坐标换算归零。
 */
import { computed } from 'vue'
import type { PageData } from '@/api/compare'
import { DiffTypeColor, DiffTypeLabel } from '@common/constants'

const props = defineProps<{
  page: PageData
  baseURL: string
  /** 当前高亮的 pairId（来自概览面板 hover/点击） */
  activeIds?: Set<string>
  /** 页面显示宽度（px）。高度按原始宽高比自动算。 */
  displayWidth: number
}>()

const src = computed(() => `${props.baseURL}${props.page.image}`)

const displayHeight = computed(() =>
  Math.round((props.page.height / props.page.width) * props.displayWidth),
)

/** 缩放比：原始像素 → 显示像素。bbox 是原始像素坐标。 */
const scale = computed(() => props.displayWidth / props.page.width)

function boxStyle(bbox: PageData['diffs'][number]['bbox']) {
  return {
    left: `${bbox.left * scale.value}px`,
    top: `${bbox.top * scale.value}px`,
    width: `${bbox.width * scale.value}px`,
    height: `${bbox.height * scale.value}px`,
  }
}

function isActive(pairId: string) {
  return props.activeIds?.has(pairId) ?? false
}
</script>

<template>
  <div
    class="page-canvas"
    :style="{ width: `${displayWidth}px`, height: `${displayHeight}px` }"
  >
    <img :src="src" :width="displayWidth" :height="displayHeight" alt="" draggable="false" />

    <div
      v-for="(diff, i) in page.diffs"
      :key="`${diff.pairId}-${i}`"
      class="diff-box"
      :class="{ active: isActive(diff.pairId) }"
      :style="{
        ...boxStyle(diff.bbox),
        '--diff-color': DiffTypeColor[diff.diffType],
      }"
      :title="`[${DiffTypeLabel[diff.diffType]}] ${diff.text}`"
    >
      <span class="diff-tag">{{ DiffTypeLabel[diff.diffType] }}</span>
    </div>
  </div>
</template>

<style scoped>
.page-canvas {
  position: relative;
  background: #fff;
  box-shadow: 0 1px 4px rgb(0 0 0 / 12%);
  contain: layout paint;
}

.page-canvas img {
  display: block;
  user-select: none;
}

.diff-box {
  position: absolute;
  border: 1.5px solid var(--diff-color);
  background: color-mix(in srgb, var(--diff-color) 18%, transparent);
  border-radius: 2px;
  transition: background 0.12s ease;
  cursor: pointer;
}

.diff-box.active {
  background: color-mix(in srgb, var(--diff-color) 45%, transparent);
  border-width: 2px;
  z-index: 2;
}

.diff-tag {
  position: absolute;
  top: -18px;
  left: -1px;
  padding: 0 4px;
  font-size: 11px;
  line-height: 16px;
  color: #fff;
  background: var(--diff-color);
  border-radius: 2px 2px 0 0;
  white-space: nowrap;
  opacity: 0;
  transition: opacity 0.12s ease;
  pointer-events: none;
}

.diff-box:hover .diff-tag,
.diff-box.active .diff-tag {
  opacity: 1;
}
</style>
