<template>
  <el-dropdown trigger="click" @command="select">
    <el-button text size="small" :title="t('locale.label')">
      {{ currentLabel }}
    </el-button>
    <template #dropdown>
      <el-dropdown-menu>
        <el-dropdown-item
          v-for="item in SUPPORTED_LOCALES"
          :key="item"
          :command="item"
          :disabled="item === current"
        >
          {{ t(LABEL_KEY[item]) }}
        </el-dropdown-item>
      </el-dropdown-menu>
    </template>
  </el-dropdown>
</template>

<script setup lang="ts">
/**
 * 语言切换 —— 顶栏右侧。
 *
 * 切换后 setLocale 会同步 i18n、<html lang> 和 localStorage，
 * 所有用 useI18n() 的组件立即重新渲染。
 */
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'
import { SUPPORTED_LOCALES, setLocale, type Locale } from '@/i18n'

const LABEL_KEY: Record<Locale, string> = {
  'zh-CN': 'locale.zhCN',
  'en-US': 'locale.enUS',
}

const { locale, t } = useI18n()

const current = computed(() => locale.value as Locale)
const currentLabel = computed(() => t(LABEL_KEY[current.value]))

const select = (value: string) => {
  setLocale(value as Locale)
}
</script>
