#!/usr/bin/env bash
# 从 Python 的 Pydantic 模型生成 TS 类型。
#
#   server/app/schema.py  →  FastAPI OpenAPI  →  common/api/schema.d.ts
#
# schema.py 是唯一手写契约的地方。改了它就必须跑一次这个脚本。
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

echo "→ 导出 OpenAPI schema"
uv run --project server python server/dump_openapi.py > openapi.json

echo "→ 生成 TS 类型"
pnpm exec openapi-typescript openapi.json -o common/api/schema.d.ts

echo "✅ common/api/schema.d.ts 已更新"
