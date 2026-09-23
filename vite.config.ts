import { fileURLToPath, URL } from 'node:url'

import vue from '@vitejs/plugin-vue'
import { defineConfig } from 'vite'

export default defineConfig({
  plugins: [vue()],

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
