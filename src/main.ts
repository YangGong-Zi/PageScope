import { createApp } from 'vue'
import ElementPlus from 'element-plus'
import * as ElementPlusIconsVue from '@element-plus/icons-vue'

import 'element-plus/dist/index.css'
import 'uno.css'
import 'virtual:svg-icons-register'

import App from './App.vue'
import Icon from './components/Icon/index.vue'
import { i18n } from './i18n'
import './styles.css'

const app = createApp(App)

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
