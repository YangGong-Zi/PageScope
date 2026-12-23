[简体中文](README.zh-CN.md) | [English](README.md)

# PageScope-add

> PDF & Image Diff —— 本地文档差异比对桌面应用

在本地比对两份文档，逐页标出新增、删除、修改的区域。PDF 走文本行 diff，
图片走像素 diff，全程不依赖云端服务，文档不出本机。

## 界面截图

**并排比对**——新增、删除、修改的区域会高亮，并通过连线在两页之间对应。

![并排比对](docs/screenshots/comparison.png)

**主界面**——选择新旧两份文档后开始比对。

![主界面](docs/screenshots/main-window.png)

**设置**——切换主题、语言，管理比对历史。

![设置](docs/screenshots/settings.png)

## 功能特 

- **PDF 文本比对**：按行对齐两份电子版 PDF，高亮到具体变化的字符，并给出新增 / 删除 / 修改统计。
- **图片像素比对**：支持 PNG、JPG、TIFF（含多帧 TIFF），按像素差异标出变化区域。
- **双栏对照视图**：左右页面同步滚动，差异区域之间用连线对应，右侧提供差异概览，可快速跳转。
- **比对历史**：每次比对自动记录；在设置窗口中可以回看历史、重新加载结果、删除单条或全部记录。
- **缓存清理**：历史页面图片缓存在本机，可在设置中一键清除，释放磁盘空间。
- **主题与语言**：支持跟随系统 / 浅色 / 深色，以及简体中文 / English 切换。
- **本地运行**：Rust 引擎只监听 `127.0.0.1`，文档解析和差异计算都在本机完成。

## 支持格式与限制

| 类型 | 支持情况 |
|---|---|
| 电子版 PDF | ✅ 文本行 diff |
| PNG / JPG / JPEG / TIFF | ✅ 像素级 diff |
| 扫描件 PDF | ⏳ OCR 尚未接入，暂不能做文本 diff |
| Word（.doc / .docx） | ❌ 暂不支持 |

- 一次比对必须选择**同类型**的两个文件，PDF 和图片不能混合比对。
- 图片比对是像素级的，重新压缩、缩放、导出参数变化都可能被识别为差异。

## 技术栈

- **桌面壳 / 后端**：Tauri 2 + Rust（`pagescope-core` / `pagescope-server`，axum + PDFium + image）
- **前端**：Vue 3 + Element Plus + UnoCSS + vue-i18n
- **旧版后端**：`server/` 保留的 FastAPI 实现，用于对照和回退，不再参与默认构建

后端以独立 crate 放在 `src-tauri/crates/`：

- `pagescope-core`：schema、PDF/图片解析、diff、历史记录、流水线
- `pagescope-server`：axum HTTP 服务，兼容原有 FastAPI 接口
- `pagescope-ocr`：OCR 占位实现（后续接入 PP-OCRv5 ONNX）

开发时通过 `pnpm engine:dev` 启动 Rust 引擎；打包时引擎内嵌在 Tauri 进程中。

## 快速开始

### 环境要求

- **Node.js** 20+（推荐 22）与 **pnpm**
- **Rust** stable 工具链（含 Cargo）
- 平台依赖：
  - macOS：Xcode Command Line Tools
  - Windows：Microsoft C++ Build Tools + WebView2 Runtime（Windows 10/11 通常已自带）
- PDFium 动态库（PDF 解析必需）：
  - 放到 `src-tauri/resources/pdfium/`（macOS 为 `libpdfium.dylib`，Windows 为 `pdfium.dll`）
  - 或设置环境变量 `PAGESCOPE_PDFIUM_PATH`
  - 详见 `src-tauri/resources/pdfium/README.md`
- 如需运行旧版 Python 后端，额外需要 Python 3.12 与 `uv`

Tauri 环境配置详见官方文档：<https://v2.tauri.app/start/prerequisites/>

### 安装依赖

```bash
pnpm install
# 仅在运行旧版 server/ 时需要：
# uv python install 3.12
# uv sync --project server --extra dev
```

### 开发

**只调前端 UI（浏览器）**

```bash
pnpm dev:all
# Rust 引擎：http://127.0.0.1:8000
# Vite 页面：http://localhost:5173
```

浏览器中也可以直接打开设置页：<http://localhost:5173/?view=settings>。

**联调桌面能力（文件对话框、独立设置窗口等）**

```bash
pnpm tauri dev
```

`tauri dev` 会通过 `beforeDevCommand` 自动启动 `pnpm dev:all`，
不需要再单独开终端跑 `pnpm engine:dev`（端口会冲突）。

**只启动后端**

```bash
pnpm engine:dev
# 旧版 Python 后端仍可用：
# pnpm py:dev
```

### 打包

```bash
pnpm tauri build
```

构建顺序由 `beforeBuildCommand: pnpm build:all` 保证：

1. `vue-tsc` 类型检查 + Vite 构建前端
2. Tauri 编译并内嵌 Rust 引擎，生成安装包

首次打包需要下载 Rust 依赖，耗时会比较长。

常见产物位置：

- macOS：`src-tauri/target/release/bundle/macos/PageScope.app`
- macOS DMG：`src-tauri/target/release/bundle/dmg/PageScope_*.dmg`
- Windows MSI：`src-tauri/target/release/bundle/msi/*.msi`
- Windows NSIS：`src-tauri/target/release/bundle/nsis/*-setup.exe`

## 未签名安装包如何运行

当前构建产物**没有做代码签名和公证**。macOS Gatekeeper 和 Windows SmartScreen
会对下载来的安装包弹出安全警告，这是未签名应用的正常现象，不代表文件一定有问题。

> ⚠️ 只对你自己构建、或来源可信的安装包做下面的放行操作。
> 如果是外部收到的文件，先核对 SHA256 / 发布来源。

### macOS

常见提示：

- 「无法打开 PageScope，因为 Apple 无法验证此 App 是否包含恶意软件」
- 「PageScope 已损坏，无法打开。你应该将它移到废纸篓」

**方式一：右键打开**

1. 在 Finder 中找到 `PageScope.app`
2. 按住 Control 键点击（或右键）→「打开」
3. 在弹窗中再次点击「打开」

新版 macOS 如果没有「打开」按钮，先尝试打开一次，然后到：

```
系统设置 → 隐私与安全性 → 安全性
```

在页面下方找到被拦截的应用，点击「仍要打开」。

**方式二：移除隔离属性**

如果提示「已损坏」或右键打开无效（通常是从网络下载后带上了
`com.apple.quarantine` 属性），执行：

```bash
xattr -dr com.apple.quarantine /Applications/PageScope.app
```

如果 App 不在 `/Applications`，替换成实际路径（路径有空格时用引号包住）。

> 不建议使用 `sudo spctl --master-disable` 全局关闭 Gatekeeper，
> 那会影响整台机器的所有应用。

**正式分发前**

需要 Apple Developer ID Application 证书，依次完成：

1. `codesign` 签名（启用 hardened runtime）
2. `notarytool` 提交公证
3. `stapler` 把公证票据钉到 App 上

Tauri 支持在 `tauri.conf.json` 的 `bundle.macOS` 中配置签名身份和公证参数。

### Windows

常见提示：

- 「Windows 已保护你的电脑」
- 「Microsoft Defender SmartScreen 阻止了无法识别的应用启动」

**方式一：SmartScreen 放行**

1. 点击提示窗口中的「更多信息」
2. 点击「仍要运行」

**方式二：解除文件锁定**

如果安装包是从浏览器 / 聊天工具下载的，Windows 可能给它打上了「来自其他计算机」的标记：

```powershell
Unblock-File .\PageScope_0.1.0_x64-setup.exe
```

也可以在文件上右键 →「属性」→ 勾选「解除锁定」→「确定」。
如果是先下载 ZIP 再解压，建议先对 ZIP 解除锁定，再解压运行。

**方式三：杀毒软件误报**

PyInstaller 打出来的 sidecar 偶发会被 Defender 或其他杀软误报。
确认构建来源可信后，可以：

- 把安装目录加入杀软白名单
- 或向杀软厂商提交误报样本

不建议直接关闭实时防护。

**正式分发前**

需要 Authenticode 代码签名证书（OV 或 EV），用 `signtool` 对 `.exe` / `.msi`
签名；Tauri 也可以在构建配置中接入 Windows 签名。

## 使用流程

1. 点击「旧版」「新版」分别选择两个文档。
2. 点击「开始比对」，等待进度完成。
3. 在双栏视图中查看差异：
   - 绿色：新增
   - 红色：删除
   - 黄色：修改
   - 靛蓝：参考
4. 右侧概览面板可点击差异项，快速跳到对应页面。
5. 点击顶栏齿轮（或 `Cmd/Ctrl + ,`）打开设置窗口：
   - 切换主题、语言
   - 查看比对历史
   - 点击「加载」把历史结果重新显示到主窗口
   - 删除单条历史，或一键清除全部历史与页面缓存

## 数据与隐私

- 所有解析和比对都在本机完成，文档不会上传到任何服务器。
- 打包运行时数据目录：
  - macOS：`~/Library/Application Support/com.pagescope.app/`
  - Windows：`%APPDATA%\com.pagescope.app\`
- 目录内容：
  - `history.json`：比对历史元数据
  - `tasks/<taskId>/`：页面图片和结果缓存（可在设置中清理）
- 开发模式下后端默认使用系统临时目录；打包后由 Rust 传入应用数据目录。

## 契约同步

`server/app/schema.py` 是**唯一**手写契约的地方，TS 类型由它生成：

```bash
pnpm gen:types            # 重新生成 common/api/schema.d.ts
pnpm validate:contract    # CI 用：检查生成结果和提交版本是否一致
```

任何时候改了 `schema.py`，**必须**跑一次 `gen:types`，否则 CI 会 fail。

## 测试

```bash
# 后端
cd server && ./.venv/bin/python -m pytest

# 前端类型检查
pnpm exec vue-tsc --noEmit

# 前端构建
pnpm build
```

## 国际化

文案集中在 `src/i18n/locales/`：

- `zh-CN.ts` 是源文件，新增文案先加在这里。
- `en-US.ts` 用 `satisfies MessageSchema` 约束，漏翻或 key 拼错会在 `pnpm build` 的 `vue-tsc` 阶段报错。
- 语言选择顺序：`localStorage`（`pagescope.locale`）→ 系统语言 → 简体中文。
- 组件内用 `useI18n()`；`src/desktop/` 这类非 setup 模块用 `i18n.global.t()`。
- Element Plus 的内置文案通过 `<el-config-provider :locale="elementLocale">` 跟随切换。
