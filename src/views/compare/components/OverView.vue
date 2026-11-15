<template>
  <div class="w-280px h-[calc(100%-22.5px)] px-10px flex flex-col bg-#FFF rounded-12px shadow-xl">
    <div class="w-full">
      <h4>{{ t('diff.overview.title') }}</h4>
    </div>
    <div class="w-full rounded-12px p-15px flex gap-20px justify-center bg-#f5f7fbcc text-14px">
      <span class="font-500">
        {{ t('diff.overview.total', summaryData?.totalDiffs ?? 0) }}
      </span>
    </div>
    <div class="w-full py-10px flex gap-4px justify-between">
      <el-tag type="success" class="w-33%">
        {{ t('diff.overview.added', { count: summaryData?.additions ?? 0 }) }}
      </el-tag>
      <el-tag type="warning" class="w-33%">
        {{ t('diff.overview.modified', { count: summaryData?.replacements ?? 0 }) }}
      </el-tag>
      <el-tag type="danger" class="w-33%">
        {{ t('diff.overview.deleted', { count: summaryData?.deletions ?? 0 }) }}
      </el-tag>
    </div>
    <div class="w-full flex-1 overflow-hidden text-12px">
      <div class="w-full h-full flex flex-col gap-10px overflow-y-auto">
        <div
          class="w-full rounded-12px cursor-pointer"
          :class="{
            modified_bg: row.diffType === 'modified',
            deleted_bg: row.diffType === 'removed',
            added_bg: row.diffType === 'added',
            reference_bg: row.diffType === 'reference',
          }"
          :style="{
            border: isActive(row.pairId)
              ? `1px solid ${DiffTypeColorMap[row.diffType]}`
              : '1px solid #f2f2f4',
          }"
          v-for="(row, index) in rows"
          :key="index"
          @click="goPageAndActiveItem(row)"
        >
          <div class="w-full flex justify-end">
            <span
              class="rounded-[0_8px_0_8px] px-10px py-2px color-#fff"
              :style="{ 'background-color': `${DiffTypeColorMap[row.diffType]}` }"
              >{{ t(DIFF_TYPE_I18N_KEY[row.diffType]) }}</span
            >
          </div>
          <div class="w-full px-10px">
            <span class="font-500">{{ t('diff.overview.original') }}</span>
            <p>{{ row.old?.words ?? t('diff.overview.noContent') }}</p>
          </div>
          <div class="w-full px-10px">
            <span class="font-500">{{ t('diff.overview.revised') }}</span>
            <p>{{ row.new?.words ?? t('diff.overview.noContent') }}</p>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>

<script lang="ts" setup>
/**
 * 差异概览面板 —— 对应 fe-gewu-contract 的 contract-result/components/OverView.vue。
 *
 * 与参考项目的两处必要差异：
 *
 *   1. **按 pairId 配对，而不是按下标**。后端契约里 added/removed 只有单侧有区域，
 *      按下标取值会把「新增」整类差异漏掉，还会让两侧文本错位。
 *   2. **高亮状态直接读 diffState**，不再自己维护一份 solidActive 副本。
 *      参考项目的副本和连线状态是两套，点完容易不一致。
 *
 * 点击某一条 → 通知父级跳页 + 激活对应 pairId（父级负责 toggle）。
 */
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'
import { DiffTypeColorMap, DIFF_TYPE_I18N_KEY, type DiffType, type MarkData } from '../model'
import { useDiffState } from '../composables/useDiffState'

const props = defineProps<{
  summaryData?: {
    totalDiffs: number
    additions: number
    deletions: number
    replacements: number
  }
  markData?: {
    old: MarkData[]
    new: MarkData[]
  }
}>()

const emits = defineEmits(['goPageAndActiveItem'])

const diffState = useDiffState()
const { t } = useI18n()

interface OverviewRow {
  pairId: string
  diffType: DiffType
  page: number
  /** 排序用：页内纵坐标 */
  top: number
  old?: MarkData
  new?: MarkData
}

/** 把两侧的标记按 pairId 合成一行；单侧差异的另一侧留空。 */
const rows = computed<OverviewRow[]>(() => {
  const data = props.markData
  if (!data) return []

  const byPair = new Map<string, OverviewRow>()
  const upsert = (item: MarkData, side: 'old' | 'new') => {
    const key = item.pairId ?? `${side}-${item.page}-${item.location.top}`
    let row = byPair.get(key)
    if (!row) {
      row = {
        pairId: key,
        diffType: item.diffType ?? 'reference',
        page: item.page,
        top: item.location.top,
        old: undefined,
        new: undefined,
      }
      byPair.set(key, row)
    }
    row[side] = item
    if (item.diffType) row.diffType = item.diffType
  }

  data.old.forEach((item) => upsert(item, 'old'))
  data.new.forEach((item) => upsert(item, 'new'))

  return [...byPair.values()].sort((a, b) => a.page - b.page || a.top - b.top)
})

const isActive = (pairId: string) => diffState.isActive(pairId)

const goPageAndActiveItem = (row: OverviewRow) => {
  emits('goPageAndActiveItem', row.page, row.pairId)
}
</script>

<style lang="scss" scoped>
.modified_bg {
  background-image: linear-gradient(180deg, rgba(250, 208, 0, 0.15), rgba(250, 208, 0, 0) 41%);
}
.deleted_bg {
  background-image: linear-gradient(180deg, rgba(255, 0, 0, 0.15), rgba(255, 0, 0, 0) 41%);
}
.added_bg {
  background-image: linear-gradient(180deg, rgba(0, 255, 0, 0.15), rgba(0, 255, 0, 0) 41%);
}
.reference_bg {
  background-image: linear-gradient(180deg, rgb(99, 102, 241, 0.15), rgba(0, 0, 0, 0) 41%);
}
</style>
