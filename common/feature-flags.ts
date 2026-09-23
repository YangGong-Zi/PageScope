/**
 * 功能开关 —— 手写。
 *
 * 集中管理开发/生产差异，以及按客户配置的功能裁剪。
 * 分散在各处的 env 变量最后一定会失控，不如一开始就收在这里。
 */

export const FEATURE_FLAGS = {
  /**
   * 是否允许从网络下载 OCR 模型。
   * 企业内网部署时必须关掉，改用离线模型包导入。
   */
  ALLOW_MODEL_DOWNLOAD: true,

  /**
   * 是否启用语义分析层（本地小 LLM 判断改动是否实质性）。
   * 依赖本地 LLM 模型，未下载时自动降级为关闭。
   */
  ENABLE_SEMANTIC_DIFF: false,

  /**
   * 是否启用视觉 diff（检测印章、签名、图片类改动）。
   * OCR 抓不到这些，但法务最关心。
   */
  ENABLE_VISUAL_DIFF: false,

  /** 开发者工具。生产构建会强制关闭。 */
  DEVTOOLS: import.meta.env.DEV,
} as const;

export type FeatureFlags = typeof FEATURE_FLAGS;
