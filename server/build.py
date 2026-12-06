#!/usr/bin/env python3
"""把 Python 后端打成 PyInstaller --onedir 产物，放进 Tauri 的 resources 目录。

⚠️ 绝对不要用 --onefile。原因有三，每一个都够呛：
    1. onefile 的产物是一个**启动器**，会解压到临时目录再 re-exec 出真正的
       Python 进程。Tauri 拿到的 child.pid() 是启动器的，kill() 杀不掉真身，
       Python 会变成孤儿进程一直占着端口 —— 下次启动直接失败。
    2. 每次启动都要解压，慢 3-5 倍。
    3. 自解压行为是恶意软件的典型特征，杀软误报率显著更高。

onedir 没有这些问题：bootloader 在进程内加载 Python，kill() 杀的就是真身。
代价是产出的是目录不是单文件，所以走 bundle.resources 而不是 externalBin。

用法：
    uv run --project server --extra ocr python server/build.py
"""

from __future__ import annotations

import shutil
import subprocess
import sys
from pathlib import Path

# Windows 的 CI runner 默认用 cp1252 作为 stdio 编码，脚本里的中文/emoji
# 一 print 就会抛 UnicodeEncodeError。这里统一改成 UTF-8；
# workflow 里同时设置了 PYTHONUTF8=1 作为双保险。
if hasattr(sys.stdout, "reconfigure"):
    sys.stdout.reconfigure(encoding="utf-8")
if hasattr(sys.stderr, "reconfigure"):
    sys.stderr.reconfigure(encoding="utf-8")

SERVER_DIR = Path(__file__).parent
ROOT = SERVER_DIR.parent
DIST = SERVER_DIR / "dist"
BUILD = SERVER_DIR / "build"
TARGET = ROOT / "src-tauri" / "binaries" / "engine"
NAME = "pagescope-engine"


def main() -> None:
    shutil.rmtree(DIST, ignore_errors=True)
    shutil.rmtree(BUILD, ignore_errors=True)

    args = [
        sys.executable, "-m", "PyInstaller",
        "--onedir",              # ⚠️ 见文件头注释
        "--noconfirm",
        "--clean",
        "--name", NAME,
        "--distpath", str(DIST),
        "--workpath", str(BUILD),
        "--specpath", str(BUILD),
        # 这些包的导入是动态的，PyInstaller 的静态分析抓不到，必须显式声明。
        # 漏掉会在运行时才炸，而且报错信息很难指向根因。
        "--collect-all", "uvicorn",
        "--collect-all", "fastapi",
        "--collect-all", "pdfplumber",
        "--collect-all", "pypdfium2",
        "--hidden-import", "app",
        "--hidden-import", "app.routes",
        str(SERVER_DIR / "main.py"),
    ]

    # OCR 是可选的。装了才收，没装不报错——主输入是电子版 PDF 时根本不需要。
    try:
        import onnxruntime  # noqa: F401
    except ImportError:
        print("ℹ️  未安装 onnxruntime，跳过 OCR 打包（电子版 PDF 场景不需要）")
    else:
        args += ["--collect-all", "onnxruntime", "--collect-all", "rapidocr"]

    subprocess.run(args, check=True, cwd=SERVER_DIR)

    src = DIST / NAME
    if not src.is_dir():
        raise SystemExit(f"❌ 没找到构建产物：{src}")

    shutil.rmtree(TARGET, ignore_errors=True)
    TARGET.parent.mkdir(parents=True, exist_ok=True)
    shutil.copytree(src, TARGET)

    # 保留占位文件：tauri-build 要求 binaries/engine 目录始终存在，
    # 而上面的 rmtree 会把仓库里跟踪的 .gitkeep 一起删掉。
    (TARGET / ".gitkeep").write_text(
        "# 占位文件，保持目录存在。\n"
        "# 真正的引擎由 `pnpm py:build`（PyInstaller --onedir）生成到这里，\n"
        "# tauri.conf.json 的 bundle.resources 会把它整个搬进安装包的 engine/ 下。\n",
        encoding="utf-8",
    )

    size_mb = sum(f.stat().st_size for f in TARGET.rglob("*") if f.is_file()) / 1e6
    print(f"✅ 产物已就位：{TARGET}  ({size_mb:.1f} MB)")


if __name__ == "__main__":
    main()
