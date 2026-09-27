/**
 * 差异激活状态 —— 与 fe-gewu-contract 的实现保持一致。
 *
 * 连线、虚线、概览高亮全部读这一个集合：谁被点开，谁才有连线。
 * 用 provide/inject 而不是全局单例，页面卸载时状态自然一起没。
 */
import { computed, inject, provide, ref, type InjectionKey, type ShallowRef } from 'vue'

export const DIFF_STATE_KEY = Symbol('DIFF_STATE') as InjectionKey<DiffState>

export interface DiffState {
  activePairIds: Readonly<ShallowRef<Set<string>>>
  isActive: (pairId: string | undefined | null) => boolean
  toggle: (pairId: string) => void
  setActive: (pairId: string, active: boolean) => void
  clearAll: () => void
}

export function createDiffState(): DiffState {
  const activePairIds = ref(new Set<string>())

  return {
    activePairIds: computed(() => activePairIds.value) as unknown as Readonly<
      ShallowRef<Set<string>>
    >,
    isActive: (pairId: string | undefined | null) => {
      if (!pairId) return false
      return activePairIds.value.has(pairId)
    },
    toggle: (pairId: string) => {
      const next = new Set(activePairIds.value)
      if (next.has(pairId)) next.delete(pairId)
      else next.add(pairId)
      activePairIds.value = next
    },
    setActive: (pairId: string, active: boolean) => {
      const next = new Set(activePairIds.value)
      if (active) next.add(pairId)
      else next.delete(pairId)
      activePairIds.value = next
    },
    clearAll: () => {
      activePairIds.value = new Set()
    },
  }
}

export function provideDiffState(): DiffState {
  const state = createDiffState()
  provide(DIFF_STATE_KEY, state)
  return state
}

export function useDiffState(): DiffState {
  const state = inject(DIFF_STATE_KEY)
  if (!state) {
    throw new Error('useDiffState must be used within a provider')
  }
  return state
}
