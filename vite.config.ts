import { fileURLToPath, URL } from 'node:url'

import vue from '@vitejs/plugin-vue'
import { defineConfig } from 'vite'
import Unocss from 'unocss/vite'
import { presetAttributify, presetUno, transformerDirectives, transformerVariantGroup } from 'unocss'
import presetRemToPx from '@unocss/preset-rem-to-px'
import { createSvgIconsPlugin } from 'vite-plugin-svg-icons'

export default defineConfig({
  plugins: [
    vue(),

    // UnoCSS —— 与 fe-gewu-contract 同一套配置，差异视图的组件代码才能逐字对应。
    //
    // ⚠️ presetRemToPx 的 baseFontSize 是 4，也就是数字类工具类按 1:1 映射到 px：
    //    `p-4` = 4px，不是 Uno 默认的 16px。`w-50px` 这类显式 px 不受影响。
    //    照搬 fe-gewu-contract 的组件时这点必须一致，否则间距会整体放大 4 倍。
    Unocss({
      presets: [presetUno(), presetRemToPx({ baseFontSize: 4 }) as never, presetAttributify()],
      transformers: [transformerDirectives(), transformerVariantGroup()],
    }),

    // SVG 雪碧图：src/assets/svg/*.svg → <symbol id="文件名">，
    // 组件里用 <Icon icon-class="icon-append"> 引用（见 src/components/Icon/index.vue）。
    createSvgIconsPlugin({
      iconDirs: [fileURLToPath(new URL('./src/assets/svg', import.meta.url))],
      symbolId: '[name]',
    }),
  ],

  // Tauri 自己会打印构建信息，Vite 再清一次屏会把它的输出冲掉
  clearScreen: false,

  server: {
    port: 5173,
    // Tauri 的 devUrl 写死了 5173，端口被占时必须直接失败而不是静默换端口
    strictPort: true,
    proxy: {
      // 开发时前端统一请求 /api，由这里转发到本机 Python。
      // 好处：浏览器和 tauri dev 都能用同一份前端代码，且不涉及跨域。
      '/api': {
        target: 'http://127.0.0.1:8000',
        changeOrigin: true,
        rewrite: (path) => path.replace(/^\/api/, ''),
      },
    },
  },

  resolve: {
    alias: {
      '@': fileURLToPath(new URL('./src', import.meta.url)),
      '@common': fileURLToPath(new URL('./common', import.meta.url)),
    },
  },

  build: {
    // Tauri 的 WebView 是固定版本的 Chromium/WebKit，不用迁就老浏览器
    target: 'es2021',
    sourcemap: !!process.env.TAURI_DEBUG,
  },
})
