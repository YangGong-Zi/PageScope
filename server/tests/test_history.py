"""比对历史与缓存的单元测试。

历史落在 PAGESCOPE_DATA_DIR 下，测试里全部指向 tmp_path，
不会读到或写坏本机真实数据。
"""

from __future__ import annotations

from pathlib import Path

import pytest

from app import history
from app.runtime import runtime
from app.schema import TaskData, TaskStatus


@pytest.fixture()
def data_dir(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> Path:
    monkeypatch.setenv("PAGESCOPE_DATA_DIR", str(tmp_path))
    runtime.tasks.clear()
    yield tmp_path
    runtime.tasks.clear()


def entry(task_id: str, *, old_name: str = "old.pdf") -> dict:
    return {
        "task_id": task_id,
        "old_path": f"/tmp/{old_name}",
        "new_path": "/tmp/new.pdf",
        "old_name": old_name,
        "new_name": "new.pdf",
        "kind": "pdf",
        "status": "success",
        "created_at": "2026-01-01T00:00:00+00:00",
        "page_count_old": 1,
        "page_count_new": 1,
        "summary": {
            "total_diffs": 1,
            "additions": 0,
            "deletions": 0,
            "replacements": 1,
        },
    }


def test_record_keeps_newest_first_and_dedupes(data_dir: Path) -> None:
    history.record(entry("a"))
    history.record(entry("b"))
    history.record(entry("a", old_name="a2.pdf"))

    items = history.list_entries()

    assert [item["task_id"] for item in items] == ["a", "b"]
    assert items[0]["old_name"] == "a2.pdf"


def test_corrupted_history_file_is_treated_as_empty(data_dir: Path) -> None:
    (data_dir / "history.json").write_text("{not json", encoding="utf-8")

    assert history.list_entries() == []


def test_cache_path_is_derived_from_task_id(data_dir: Path) -> None:
    assert history.cache_path("abc-123") == str(data_dir / "tasks" / "abc-123")
    # 非法 task_id（老数据/手工改过）不能拼出 data_dir 之外的路径
    assert history.cache_path("../escape") == ""
    assert history.cache_path("") == ""


def test_clear_records_and_cache(data_dir: Path) -> None:
    history.record(entry("a"))
    work = data_dir / "tasks" / "a" / "old"
    work.mkdir(parents=True)
    (work / "page.png").write_bytes(b"x" * 10)
    runtime.tasks["a"] = TaskData(status=TaskStatus.SUCCESS)

    assert history.cache_stats() == (1, 10)
    assert history.clear_records() == 1
    assert history.list_entries() == []

    assert history.clear_cache() is True
    assert history.cache_stats() == (0, 0)
    assert "a" not in runtime.tasks


def test_clear_cache_keeps_running_tasks(data_dir: Path) -> None:
    root = data_dir / "tasks"
    (root / "running").mkdir(parents=True)
    (root / "done").mkdir(parents=True)
    runtime.tasks["running"] = TaskData(status=TaskStatus.PROCESSING)
    runtime.tasks["done"] = TaskData(status=TaskStatus.SUCCESS)

    assert history.clear_cache() is True

    assert (root / "running").exists()
    assert not (root / "done").exists()
    assert "running" in runtime.tasks
    assert "done" not in runtime.tasks


def test_remove_single_record_and_its_cache(data_dir: Path) -> None:
    history.record(entry("a"))
    history.record(entry("b"))
    work = data_dir / "tasks" / "a"
    work.mkdir(parents=True)
    (work / "task.json").write_text("{}", encoding="utf-8")

    assert history.remove_record("a") is True
    assert history.remove_record("a") is False
    assert [item["task_id"] for item in history.list_entries()] == ["b"]

    assert history.clear_task_cache("a") is True
    assert not work.exists()


def test_clear_task_cache_skips_running_task(data_dir: Path) -> None:
    work = data_dir / "tasks" / "running"
    work.mkdir(parents=True)
    runtime.tasks["running"] = TaskData(status=TaskStatus.PROCESSING)

    assert history.clear_task_cache("running") is False
    assert work.exists()


def test_task_route_falls_back_to_persisted_result(data_dir: Path) -> None:
    from fastapi.testclient import TestClient

    from app.api import create_app

    task_id = "abc-123"
    work = data_dir / "tasks" / task_id
    work.mkdir(parents=True)
    (work / "task.json").write_text(
        '{"status":"success","progress":1.0,"renderData":null}',
        encoding="utf-8",
    )

    response = TestClient(create_app()).get(f"/task/{task_id}")

    assert response.status_code == 200
    assert response.json()["data"]["status"] == "success"


def test_record_comparison_builds_entry_from_paths(data_dir: Path) -> None:
    history.record_comparison(
        task_id="task-1",
        old_path=Path("/docs/旧版.pdf"),
        new_path=Path("/docs/新版.pdf"),
        kind="pdf",
        status=TaskStatus.SUCCESS,
        page_count_old=2,
        page_count_new=3,
        summary={"total_diffs": 4, "additions": 1, "deletions": 1, "replacements": 2},
    )

    item = history.list_entries()[0]
    assert item["task_id"] == "task-1"
    assert item["old_name"] == "旧版.pdf"
    assert item["new_name"] == "新版.pdf"
    assert item["status"] == "success"
    assert item["page_count_new"] == 3
    assert item["summary"]["total_diffs"] == 4
