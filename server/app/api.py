"""FastAPI 应用组装。"""

from __future__ import annotations

from fastapi import FastAPI
from fastapi.middleware.cors import CORSMiddleware

from app.routes import register_routes

VERSION = "0.1.0"

# Tauri WebView 的 origin。前端跑在这里，请求 127.0.0.1:port 属于跨域，
# 不配 CORS 的话所有请求都会被浏览器拦掉，而且报错只在 devtools 里可见。
TAURI_ORIGINS = [
    "tauri://localhost",       # macOS / Linux
    "http://tauri.localhost",  # Windows
    "http://localhost:5173",   # vite dev
    "http://127.0.0.1:5173",
]


def create_app() -> FastAPI:
    app = FastAPI(
        title="PageScope Engine",
        version=VERSION,
        docs_url="/docs",
        openapi_url="/openapi.json",
    )

    app.add_middleware(
        CORSMiddleware,
        allow_origins=TAURI_ORIGINS,
        allow_credentials=True,
        allow_methods=["*"],
        allow_headers=["*"],
    )

    register_routes(app)
    return app
