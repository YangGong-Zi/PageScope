# PDFium 动态库

Rust 引擎使用 PDFium 渲染 PDF 页面并抽取文本 / 字符 bbox。

把对应平台的 PDFium 动态库放到本目录：

- macOS：`libpdfium.dylib`
- Windows：`pdfium.dll`
- Linux：`libpdfium.so`

也可以直接设置环境变量 `PAGESCOPE_PDFIUM_PATH` 指向动态库文件或所在目录。

最简单的安装方式：

```bash
pnpm pdfium:fetch
```

或手动从 <https://github.com/bblanchon/pdfium-binaries/releases> 下载对应平台压缩包，
取出 `lib/libpdfium.dylib`（macOS）、`bin/pdfium.dll`（Windows）、
`lib/libpdfium.so`（Linux）放到本目录。

动态库本身不入库（见 `.gitignore`），打包时会作为 `pdfium/` 资源随应用一起分发。
