#!/usr/bin/env python3
"""PageScope 引擎入口。

两种运行形态，同一份代码：
  1. 被 Tauri 作为 sidecar 拉起（--port 0 --watch-parent）
  2. 独立部署成服务（--port 8000）

启动流程：
    绑定 socket → 输出握手 JSON → 交给 uvicorn → 等 Rust 或浏览器来请求
"""

from __future__ import annotations

import argparse
import json
import os
import signal
import socket
import sys
import threading

import uvicorn

from app.api import create_app
from app.runtime import runtime

# Windows 下 stdout 默认可能是 cp1252，业务代码里的中文日志打印会抛
# UnicodeEncodeError。这里统一成 UTF-8，避免后台线程因为一行日志挂掉。
for _stream in (sys.stdout, sys.stderr):
    if hasattr(_stream, "reconfigure"):
        _stream.reconfigure(encoding="utf-8", errors="replace")


# `pnpm py:dev` 用的是 uvicorn 的 `main:app` 形式，它要求模块级存在一个
# 名为 app 的属性；而 main() 里那个 app 是函数内的局部变量，外部看不见。
# 这里补一个模块级实例，dev / 独立部署走这条路。
#
# ⚠️ 它和 main() 那条路径（sidecar）不冲突：端口绑定、握手 JSON、
#    stdin EOF 自杀这些都由 main() 自己管，跟这个对象无关。
app = create_app()


def _watch_parent() -> None:
    """父进程退出 → stdin EOF → 自杀。

    为什么需要：Tauri 的 ExitRequested 覆盖不到硬杀的场景——
    用户在任务管理器里强杀主进程，或主进程自己崩溃。
    这时事件不触发，Python 会变成孤儿进程一直占着端口和内存。

    原理：管道是父子进程共享的，父进程一死写端全部关闭，
    子进程的 readline() 立刻返回 EOF。比轮询父进程 PID 可靠，
    而且零开销、零延迟。

    只在 --watch-parent 时启用。不加这个判断的话，
    stdin 被重定向到 /dev/null 时（CI 等场景）会立刻 EOF 导致秒退。
    """
    try:
        while sys.stdin.readline():
            pass
    except Exception:
        pass
    os.kill(os.getpid(), signal.SIGTERM)


def _bind_socket(port: int) -> socket.socket:
    """绑定 127.0.0.1，返回已绑定的 socket 交给 uvicorn 复用。

    不要用「探测空闲端口 → 关闭 → 再绑定」那套：探测和绑定之间有
    窗口期，别的进程能抢走（TOCTOU）。直接 bind(port=0) 让内核分配，
    再把 socket 本身交出去，窗口期为零。

    ⚠️ 绑 127.0.0.1 而不是 0.0.0.0——后者会让局域网内其他机器
    访问到这个服务。
    """
    sock = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
    sock.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
    sock.bind(("127.0.0.1", port))
    return sock


def main() -> None:
    parser = argparse.ArgumentParser(prog="pagescope-engine")
    parser.add_argument("--port", type=int, default=0, help="0 = 由内核分配")
    parser.add_argument("--model-dir", type=str, default="", help="模型目录")
    parser.add_argument("--shutdown-token", type=str, default="", help="优雅关闭鉴权令牌")
    parser.add_argument(
        "--watch-parent",
        action="store_true",
        help="stdin EOF 时自杀。由 Tauri sidecar 拉起时传入。",
    )
    args = parser.parse_args()

    if args.model_dir:
        os.environ["PAGESCOPE_MODEL_DIR"] = args.model_dir

    sock = _bind_socket(args.port)
    port = sock.getsockname()[1]

    runtime.shutdown_token = args.shutdown_token
    runtime.model_dir = args.model_dir

    # 握手：首行输出 JSON，Rust 读到 type=ready 即认为就绪。
    # ⚠️ flush=True 必须加，否则被缓冲住不发，Rust 会一直阻塞等待。
    print(json.dumps({"type": "ready", "port": port, "pid": os.getpid()}), flush=True)

    if args.watch_parent:
        threading.Thread(target=_watch_parent, daemon=True).start()

    app = create_app()
    config = uvicorn.Config(app, log_level="info", access_log=False)
    server = uvicorn.Server(config)
    runtime.server = server
    # sockets= 让 uvicorn 直接接管已绑定的 socket，不再自己 bind
    server.run(sockets=[sock])


if __name__ == "__main__":
    main()
