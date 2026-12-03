import { createApp } from 'vue'
import ElementPlus from 'element-plus'
import * as ElementPlusIconsVue from '@element-plus/icons-vue'
import { isTauri } from '@tauri-apps/api/core'
import { getCurrentWindow } from '@tauri-apps/api/window'

import 'element-plus/dist/index.css'
// Element Plus 的暗色变量挂在 html.dark 上，由 src/theme.ts 负责加/去这个类
import 'element-plus/theme-chalk/dark/css-vars.css'
import 'uno.css'
import 'virtual:svg-icons-register'

import App from './App.vue'
import SettingsView from './views/settings/index.vue'
import Icon from './components/Icon/index.vue'
import { i18n } from './i18n'
// 模块加载时立即套用主题，避免首屏先闪一下浅色
import './theme'
import './styles.css'

/**
 * 设置窗口由 Rust 侧以 label=settings 创建，复用同一份前端产物；
 * 浏览器调试时可以用 ?view=settings 打开设置页。
 */
const isSettingsWindow =
  new URLSearchParams(window.location.search).get('view') === 'settings' ||
  (isTauri() && getCurrentWindow().label === 'settings')

const app = createApp(isSettingsWindow ? SettingsView : App)

// 差异视图里的 <Icon icon-class="icon-append"> 用的是全局组件，
// 与 fe-gewu-contract 的注册方式保持一致。
app.component('Icon', Icon)

// Element Plus 的图标也全局注册，模板里可以直接 :icon="ArrowLeft" 这样用。
for (const [key, component] of Object.entries(ElementPlusIconsVue)) {
  app.component(key, component)
}

app.use(i18n)
app.use(ElementPlus)
app.mount('#app')
