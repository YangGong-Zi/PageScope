#!/usr/bin/env python3
"""把 FastAPI 的 OpenAPI schema 打到 stdout。

刻意不走 HTTP 拉 /openapi.json——那样 CI 里必须先起服务，
既慢又容易因为端口占用而 flaky。直接构造 app 拿 schema 更干净。

用法：
    uv run --project server python server/dump_openapi.py > openapi.json
"""

from __future__ import annotations

import json
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))

from app.api import create_app  # noqa: E402


def main() -> None:
    app = create_app()
    schema = app.openapi()
    json.dump(schema, sys.stdout, ensure_ascii=False, indent=2, sort_keys=True)
    sys.stdout.write("\n")


if __name__ == "__main__":
    main()
