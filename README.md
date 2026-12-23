[English](README.md) | [简体中文](README.zh-CN.md)

# PageScope-add

> PDF & Image Diff — a local desktop app for comparing documents

Compare two documents locally and highlight added, removed, and modified regions
page by page. PDFs use text-line diffing, images use pixel diffing, and nothing
leaves your machine.

## Screenshots

**Side-by-side comparison** — added, removed, and modified regions are highlighted and linked between both pages.

![Side-by-side comparison](docs/screenshots/comparison.png)

**Main window** — choose the old and new documents, then start a comparison.

![Main window](docs/screenshots/main-window.png)

**Settings** — switch theme and language, and manage comparison history.

![Settings](docs/screenshots/settings.png)

## Feature

- **PDF text comparison**: aligns two text-based PDFs line by line, highlights the exact characters that changed, and reports added / removed / modified counts.

- **Image pixel comparison**: supports PNG, JPG, and TIFF (including multi-frame TIFF), and highlights changed regions at the pixel level.

- **Side-by-side view**: synchronized scrolling, connection lines between related differences, and an overview panel for quick jumps.

- **Comparison history**: every comparison is recorded automatically; in Settings you can review history, reload a result, delete a single record, or clear all records.

- **Cache cleanup**: page images are cached locally and can be cleared in Settings to free disk space.

- **Theme and language**: follow system / light / dark, plus Simplified Chinese / English.

  

## Supported formats and limitations

| Type | Support |
|---|---|
| Text-based PDF | ✅ text-line diff |
| PNG / JPG / JPEG / TIFF | ✅ pixel-level diff |
| Scanned PDF | ⏳ OCR is not wired up yet, so text diffing is unavailable |
| Word (.doc / .docx) | ❌ not supported yet |

- Both files in a comparison must be the **same type**. PDF and image files cannot be mixed.
- Image comparison is pixel-based; recompression, scaling, or different export settings can register as differences.

## Tech stack

- **Desktop shell / backend**: Tauri 2 + Rust (`pagescope-core` / `pagescope-server`, axum + PDFium + image)
- **Frontend**: Vue 3 + Element Plus + UnoCSS + vue-i18n
- **Legacy backend**: the FastAPI implementation in `server/` is retained for reference/fallback and is not part of the default build.

## Getting started

### Requirements

- **Node.js** 20+ (22 recommended) and **pnpm**
- **Rust** stable toolchain (including Cargo)
- Platform dependencies:
  - macOS: Xcode Command Line Tools
  - Windows: Microsoft C++ Build Tools + WebView2 Runtime (usually preinstalled on Windows 10/11)
- PDFium dynamic library (required for PDF parsing):
  - put it in `src-tauri/resources/pdfium/` (`libpdfium.dylib` on macOS, `pdfium.dll` on Windows)
  - or set `PAGESCOPE_PDFIUM_PATH`
  - see `src-tauri/resources/pdfium/README.md`
- Python 3.12 and `uv` are only needed to run the legacy `server/` backend.

See the Tauri prerequisites guide: <https://v2.tauri.app/start/prerequisites/>

### Install dependencies

```bash
pnpm install
# Only needed for the legacy server/:
# uv python install 3.12
# uv sync --project server --extra dev
```

### Development

**Frontend only (browser)**

```bash
pnpm dev:all
# Rust engine: http://127.0.0.1:8000
# Vite app: http://localhost:5173
```

You can also open the Settings page directly: <http://localhost:5173/?view=settings>.

**Desktop features (file dialogs, separate Settings window, etc.)**

```bash
pnpm tauri dev
```

`tauri dev` starts `pnpm dev:all` automatically through `beforeDevCommand`,
so do not run `pnpm engine:dev` separately (the port would conflict).

**Backend only**

```bash
pnpm engine:dev
# The legacy Python backend is still available:
# pnpm py:dev
```

### Build

```bash
pnpm tauri build
```

The build order is enforced by `beforeBuildCommand: pnpm build:all`:

1. `vue-tsc` type check + Vite frontend build
2. Tauri compiles the embedded Rust engine and produces the installer

Common output locations:

- macOS app: `src-tauri/target/release/bundle/macos/PageScope.app`
- macOS DMG: `src-tauri/target/release/bundle/dmg/PageScope_*.dmg`
- Windows MSI: `src-tauri/target/release/bundle/msi/*.msi`
- Windows NSIS: `src-tauri/target/release/bundle/nsis/*-setup.exe`

## Running unsigned packages

Current builds are **not code-signed or notarized**. macOS Gatekeeper and Windows
SmartScreen will warn when opening downloaded installers. This is expected for
unsigned apps and does not necessarily mean the file is unsafe.

> ⚠️ Only bypass these warnings for packages you built yourself or obtained from a
> trusted source. If you received the file from someone else, verify its SHA256
> and release source first.

### macOS

Common messages:

- “PageScope cannot be opened because Apple cannot check it for malicious software.”
- “PageScope is damaged and can't be opened. You should move it to the Trash.”

**Option 1: Open from the context menu**

1. Find `PageScope.app` in Finder.
2. Control-click (or right-click) it and choose **Open**.
3. Click **Open** again in the dialog.

On newer macOS versions where there is no **Open** button, try opening the app
once, then go to:

```
System Settings → Privacy & Security → Security
```

Find the blocked app near the bottom of the page and click **Open Anyway**.

**Option 2: Remove the quarantine attribute**

If macOS says the app is damaged, or the context-menu route does not work
(usually because the download added `com.apple.quarantine`), run:

```bash
xattr -dr com.apple.quarantine /Applications/PageScope.app
```

Replace the path if the app is not in `/Applications` (quote it if it contains spaces).

> Avoid `sudo spctl --master-disable`: it disables Gatekeeper globally for every
> app on the machine.

**Before public distribution**

You need an Apple Developer ID Application certificate, then:

1. Sign with `codesign` (with hardened runtime enabled)
2. Submit for notarization with `notarytool`
3. Staple the notarization ticket with `stapler`

Tauri can configure the signing identity and notarization options under
`bundle.macOS` in `tauri.conf.json`.

### Windows

Common messages:

- “Windows protected your PC”
- “Microsoft Defender SmartScreen prevented an unrecognized app from starting”

**Option 1: Allow through SmartScreen**

1. Click **More info** in the warning dialog.
2. Click **Run anyway**.

**Option 2: Unblock the file**

If the installer was downloaded through a browser or chat app, Windows may have
marked it as coming from another computer:

```powershell
Unblock-File .\PageScope_0.1.0_x64-setup.exe
```

You can also right-click the file → **Properties** → check **Unblock** → **OK**.
If you downloaded a ZIP and then extracted it, unblock the ZIP before extracting.

**Option 3: Antivirus false positives**

The PyInstaller sidecar is occasionally flagged by Defender or other antivirus
products. If you trust the build, you can:

- add the install directory to the antivirus allowlist, or
- submit the file to the vendor as a false positive

Do not disable real-time protection entirely.

**Before public distribution**

You need an Authenticode code-signing certificate (OV or EV) and must sign the
`.exe` / `.msi` files with `signtool`. Tauri can also integrate Windows signing
into the build configuration.

## Usage

1. Click **Old** and **New** to choose the two documents.
2. Click **Start comparison** and wait for the progress to finish.
3. Review differences in the side-by-side view:
   - Green: added
   - Red: removed
   - Yellow: modified
   - Indigo: reference
4. Click items in the overview panel on the right to jump to the corresponding page.
5. Click the gear icon in the top bar (or press `Cmd/Ctrl + ,`) to open Settings:
   - Switch theme and language
   - Review comparison history
   - Click **Open** to load a historical result back into the main window
   - Delete a single record, or clear all history and page cache at once

## Data & privacy

- All parsing and diffing happen locally; documents are never uploaded to any server.
- Packaged app data directories:
  - macOS: `~/Library/Application Support/com.pagescope.app/`
  - Windows: `%APPDATA%\com.pagescope.app\`
- Directory contents:
  - `history.json`: comparison history metadata
  - `tasks/<taskId>/`: page image and result cache (can be cleared in Settings)
- In development the backend uses the system temp directory by default; packaged
  builds receive the app data directory from Rust.

## Contract sync

`server/app/schema.py` is the **only** hand-written contract; TS types are
generated from it:

```bash
pnpm gen:types            # regenerate common/api/schema.d.ts
pnpm validate:contract    # CI: verify generated types match the committed version
```

If you change `schema.py`, you **must** run `gen:types`; otherwise CI fails.

## Testing

```bash
# Backend
cd server && ./.venv/bin/python -m pytest

# Frontend type check
pnpm exec vue-tsc --noEmit

# Frontend build
pnpm build
```

## Internationalization

Messages live in `src/i18n/locales/`:

- `zh-CN.ts` is the source file; add new messages there first.
- `en-US.ts` is constrained with `satisfies MessageSchema`; missing translations
  or misspelled keys fail during the `vue-tsc` step of `pnpm build`.
- Locale resolution order: `localStorage` (`pagescope.locale`) → system language
  → Simplified Chinese.
- Use `useI18n()` inside components; non-setup modules such as `src/desktop/`
  use `i18n.global.t()`.
- Element Plus built-in strings follow the locale via
  `<el-config-provider :locale="elementLocale">`.
