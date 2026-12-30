/**
 * 桌面通道的统一出口。
 *
 * 前端其他地方一律从这里 import，不要直接 import '@tauri-apps/api'——
 * 这样将来要 mock、要加日志、要限制能力范围，都只有一个地方要改。
 *
 * 业务请求在 src/api/，不要混进来。
 */
export { getApiPort, engineInfo, type EngineInfo } from './engine'
export { pickDocument } from './dialog'
export { openSettingsWindow } from './settings'
export { watchFileDrop, type DropPoint, type FileDropHandlers } from './dragDrop'
