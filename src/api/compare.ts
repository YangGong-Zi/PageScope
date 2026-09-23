/**
 * 比对业务接口。
 */
import { POLL_INTERVAL_MS, type TaskStatus } from '@common/constants'
import { http } from './client'

export interface TaskData {
  status: TaskStatus
  renderData: {
    old: { name: string; pages: PageData[] }
    new: { name: string; pages: PageData[] }
    summary: {
      totalDiffs: number
      additions: number
      deletions: number
      replacements: number
    }
  } | null
  error: string | null
  progress: number
}

export interface PageData {
  page: number
  image: string
  width: number
  height: number
  diffs: DiffRegion[]
  totalBboxCount: number
  uuid: string
}

export interface DiffRegion {
  page: number
  text: string
  bbox: { left: number; top: number; width: number; height: number }
  diffType: 'added' | 'removed' | 'modified' | 'reference'
  pairId: string
  conf: number | null
}

export interface TaskResponse {
  taskId: string
  data: TaskData
}

/** 桌面模式：传两个绝对路径。 */
export async function createTaskByPath(
  oldPath: string,
  newPath: string,
  dpi = 150,
): Promise<TaskResponse> {
  const client = await http()
  const { data } = await client.post<TaskResponse>('/task/by-path', {
    oldPath,
    newPath,
    dpi,
  })
  return data
}

export async function getTask(taskId: string): Promise<TaskResponse> {
  const client = await http()
  const { data } = await client.get<TaskResponse>(`/task/${taskId}`)
  return data
}

/**
 * 轮询直到任务结束。
 *
 * 本地电子版 PDF 通常 1-3 秒出结果，500ms 的间隔足够了。
 * 服务端那套 2 秒轮询是为分钟级的 OCR 设计的，本地用不着。
 */
export async function pollTask(
  taskId: string,
  onProgress?: (data: TaskData) => void,
  signal?: AbortSignal,
): Promise<TaskData> {
  for (;;) {
    if (signal?.aborted) throw new DOMException('aborted', 'AbortError')

    const { data } = await getTask(taskId)
    onProgress?.(data)

    if (data.status === 'success' || data.status === 'failed') {
      return data
    }
    await new Promise((r) => setTimeout(r, POLL_INTERVAL_MS))
  }
}
