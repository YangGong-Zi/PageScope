/**
 * 前后端共享常量 —— 手写，不含实现。
 *
 * 这里放枚举值和展示映射，防止两边手写字符串拼错。
 * 类型定义不在这里：那些由 server/app/schema.py 自动生成到 common/api/schema.d.ts。
 */

/** 差异类型。⚠️ 必须与 server/app/schema.py 的 DiffType 保持一致。 */
export const DIFF_TYPES = ['added', 'removed', 'modified', 'reference'] as const;
export type DiffType = (typeof DIFF_TYPES)[number];

/** 中文标签 */
export const DiffTypeLabel: Record<DiffType, string> = {
  added: '新增',
  removed: '删除',
  modified: '修改',
  reference: '参考',
};

/** 高亮色 */
export const DiffTypeColor: Record<DiffType, string> = {
  added: '#4bde80',
  removed: '#f87170',
  modified: '#fbbf24',
  reference: '#6366f1',
};

/** 任务状态。⚠️ 必须与 server/app/schema.py 的 TaskStatus 保持一致。 */
export const TASK_STATUSES = ['pending', 'processing', 'success', 'failed'] as const;
export type TaskStatus = (typeof TASK_STATUSES)[number];

/** 轮询间隔（毫秒）。本机运行，diff 通常 1-3 秒，用不着原来服务端的 2 秒。 */
export const POLL_INTERVAL_MS = 500;

/**
 * 虚拟滚动上下各多渲染的页数，避免快速滚动白屏。
 * 沿用 fe-gewu-contract 的取值。
 */
export const BUFFER_SIZE = 2;

/** 页面之间的间距（px）。 */
export const PAGE_SPACING = 4;
