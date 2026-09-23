#!/usr/bin/env bash
# CI 用：检查提交的 TS 类型与 Python 契约是否一致。
#
# 挡住的是这个经典问题：改了 schema.py 但忘了跑 gen:types，
# 结果字段在运行时才对不上。在 CI 就 fail 掉。
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

if [[ ! -f common/api/schema.d.ts ]]; then
  echo "❌ common/api/schema.d.ts 不存在，先跑 pnpm gen:types"
  exit 1
fi

cp common/api/schema.d.ts /tmp/pagescope-schema.before.d.ts

bash scripts/gen-types.sh > /dev/null

if ! diff -q /tmp/pagescope-schema.before.d.ts common/api/schema.d.ts > /dev/null; then
  echo "❌ 契约已漂移——schema.py 改了但生成的类型没同步。"
  echo "   跑一下 pnpm gen:types 并提交结果。"
  echo
  diff -u /tmp/pagescope-schema.before.d.ts common/api/schema.d.ts | head -40 || true
  exit 1
fi

echo "✅ 契约一致"
