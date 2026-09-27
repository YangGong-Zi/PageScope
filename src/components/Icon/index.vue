<template>
  <el-icon v-if="!isElement" :size="size" :color="color" v-bind="$attrs">
    <svg aria-hidden="true">
      <use :xlink:href="iconName"></use>
    </svg>
  </el-icon>
  <el-icon v-else :size="size" :color="color" v-bind="$attrs">
    <component :is="iconClass"></component>
  </el-icon>
</template>

<script lang="ts" setup>
/**
 * 图标组件 —— 与 fe-gewu-contract 的 src/components/Icon/index.vue 同 API。
 *
 * 两种用法：
 *   icon-class="icon-append"   → 走 src/assets/svg 的雪碧图（vite-plugin-svg-icons）
 *   icon-class="Plus" is-element → 走 Element Plus 的全局图标组件
 */
import { computed } from 'vue'

const props = defineProps<{
  iconClass: string
  color?: string
  isElement?: boolean
  size?: number | string
}>()

const iconName = computed(() => `#${props.iconClass}`)
</script>
