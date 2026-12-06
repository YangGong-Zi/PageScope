/**
 * 比对历史接口。
 *
 * 历史记录和页面缓存都存在 Python 侧，清除历史时会一并清理缓存。
 */
import { http } from './client'

export type HistoryKind = 'pdf' | 'image'

export interface HistorySummary {
  totalDiffs: number
  additions: number
  deletions: number
  replacements: number
}

export interface HistoryEntry {
  taskId: string
  /** 该次比对页面图片的缓存目录（绝对路径） */
  cachePath: string
  oldPath: string
  newPath: string
  oldName: string
  newName: string
  kind: HistoryKind
  status: 'success' | 'failed'
  createdAt: string
  pageCountOld: number
  pageCountNew: number
  summary: HistorySummary
  error: string | null
}

export interface HistoryResponse {
  items: HistoryEntry[]
  cacheBytes: number
}

export interface ClearHistoryResponse {
  removed: number
  clearedCache: boolean
}

export interface DeleteHistoryResponse {
  removed: boolean
  clearedCache: boolean
}

export async function listHistory(): Promise<HistoryResponse> {
  const client = await http()
  const { data } = await client.get<HistoryResponse>('/history')
  return data
}

/** 清除全部历史记录与页面缓存（正在运行的任务缓存会保留）。 */
export async function clearHistory(): Promise<ClearHistoryResponse> {
  const client = await http()
  const { data } = await client.delete<ClearHistoryResponse>('/history')
  return data
}

/** 删除单条历史记录，并清理它对应的页面缓存。 */
export async function deleteHistoryEntry(
  taskId: string,
): Promise<DeleteHistoryResponse> {
  const client = await http()
  const { data } = await client.delete<DeleteHistoryResponse>(
    `/history/${encodeURIComponent(taskId)}`,
  )
  return data
}
