# PageScope

> PDF & Image Diff —— 文档差异比对桌面应用

在本地比对两份文档（电子版 PDF / 图片），逐页标出新增、删除、修改的区域。
PDF 走文本行 diff；图片走像素 diff（Pillow，不依赖 OCR）。
文档全程不出本机。

## 架构

```
┌──────────────────────────────────────────────┐
│  Tauri v2 原生窗口                            │
│  ┌────────────────────────────────────────┐  │
│  │  WebView = Vue 3 前端                   │  │
│  └───────────────┬────────────────────────┘  │
│                  │ HTTP 127.0.0.1:<动态端口>  │
│  ┌───────────────▼────────────────────────┐  │
│  │  FastAPI（Python sidecar 进程）          │  │
│  │  ├─ PDF 解析   pdfplumber / pypdfium2   │  │
│  │  ├─ OCR        RapidOCR + ONNX          │  │
│  │  └─ Diff 引擎  对齐 + 降噪               │  │
│  └────────────────────────────────────────┘  │
└──────────────────────────────────────────────┘
```

**两条通信通道，边界必须守住：**

| 通道 | 用途 | 放什么 |
|---|---|---|
| Vue → Python (HTTP) | **全部业务** | 上传文档、查任务、拿 diff 结果、取页面图 |
| Vue → Rust (invoke) | **仅桌面能力** | 文件对话框、窗口、拿端口、系统信息 |

> ⚠️ **铁律：Rust 绝不碰业务数据。**
> 读文件内容、算 diff、解析 PDF 一律由 Python 做，Rust 只负责弹对话框并返回路径。
> 这条线决定了「同一份后端既能打包进桌面、又能独立部署成服务器」这个能力还在不在。
> 一旦 Rust 里长出业务逻辑，服务器版就会缺功能，两份代码开始分叉。

## 目录

```
pagescope/
├── common/          # 前后端共享：常量、功能开关、（生成的）类型
├── src/             # 前端 Vue 3
│   ├── api/         # 业务通道 → Python (HTTP)
│   ├── desktop/     # 桌面通道 → Rust (invoke)，一能力一文件
│   └── i18n/        # 文案与语言切换（zh-CN / en-US）
├── src-tauri/       # 桌面壳 Rust
│   └── src/
│       ├── paths.rs    # ⚠️ 全项目唯一的路径解析处
│       ├── sidecar.rs  # 只管 Python 进程生命周期
│       └── commands/   # 一命令一文件
├── server/          # 后端 Python（全部业务逻辑，可独立部署）
│   └── app/
│       ├── schema.py   # ⚠️ 契约唯一来源（Pydantic）
│       └── routes/     # 一路由一文件
└── scripts/         # 类型生成、契约校验
```

## 开发

```bash
# 首次
pnpm install
uv python install 3.12
uv sync --project server

# 只调 UI（不需要 Rust，浏览器直接开）
pnpm py:dev      # 终端 1 — Python 在 8000
pnpm dev         # 终端 2 — Vite 在 5173，浏览器打开

# 联调桌面特性（需要 Rust）
pnpm tauri dev   # 三进程一起起
```

## 打包

```bash
pnpm tauri build     # 自动依次执行：前端 → Python → 安装包
```

顺序由 `beforeBuildCommand: pnpm build:all` 保证，不用手动记。

## 契约同步

`server/app/schema.py` 是**唯一**手写契约的地方，TS 类型由它生成：

```bash
pnpm gen:types            # 重新生成 common/api/schema.d.ts
pnpm validate:contract    # CI 用：检查生成结果和提交版本是否一致
```

任何时候改了 `schema.py`，**必须**跑一次 `gen:types`，否则 CI 会 fail。

## 国际化

文案集中在 `src/i18n/locales/`：

- `zh-CN.ts` 是源文件，新增文案先加在这里。
- `en-US.ts` 用 `satisfies MessageSchema` 约束，漏翻或 key 拼错会在 `pnpm build` 的 `vue-tsc` 阶段报错。
- 语言选择顺序：`localStorage`（`pagescope.locale`）→ 系统语言 → 简体中文。
- 组件内用 `useI18n()`；`src/desktop/` 这类非 setup 模块用 `i18n.global.t()`。
- Element Plus 的内置文案通过 `<el-config-provider :locale="elementLocale">` 跟随切换。

## 已知待办

- [ ] `tauri.conf.json` 里的 `identifier` 目前是占位符，**签名分发前必须改成公司真实域名**
- [ ] 模型下载/离线导入
- [ ] macOS 签名公证 / Windows 代码签名
- [ ] 实现 Word（.doc/.docx）识别
- [ ] OCR（扫描件 PDF 的文字识别）
- [ ] 实现历史对比记录和清除历史记录
- [ ] 设计一个 logo
