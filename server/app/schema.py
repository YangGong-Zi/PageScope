"""PageScope API 契约 —— 唯一手写的地方。

改这里的任何字段后，必须跑 `pnpm gen:types` 重新生成 TS 类型，
否则 CI 的 validate:contract 会 fail。

命名约定：
  - Python 侧写 snake_case（符合 PEP 8）
  - JSON 输出 camelCase（符合前端习惯）
  - 由 ApiModel 的 alias_generator 自动转换，不要手写 alias
"""

from __future__ import annotations

from enum import Enum

from pydantic import BaseModel, ConfigDict, Field
from pydantic.alias_generators import to_camel


class ApiModel(BaseModel):
    """所有对外模型的基类。

    populate_by_name=True 让 Python 侧既能用 snake_case 构造，
    也能用 camelCase 构造（从 JSON 反序列化时）。
    """

    model_config = ConfigDict(
        alias_generator=to_camel,
        populate_by_name=True,
        from_attributes=True,
    )


# --------------------------------------------------------------------------- #
# 枚举
# --------------------------------------------------------------------------- #


class DiffType(str, Enum):
    ADDED = "added"
    REMOVED = "removed"
    MODIFIED = "modified"
    REFERENCE = "reference"


class TaskStatus(str, Enum):
    PENDING = "pending"
    PROCESSING = "processing"
    SUCCESS = "success"
    FAILED = "failed"


# --------------------------------------------------------------------------- #
# 差异数据结构
# --------------------------------------------------------------------------- #


class BoundingBox(ApiModel):
    """相对页面图片的像素坐标，原点左上。

    ⚠️ 单位是**像素**不是 PDF point。解析层负责换算（scale = dpi / 72）。
    """

    left: float
    top: float
    width: float
    height: float


class DiffRegion(ApiModel):
    page: int
    text: str
    bbox: BoundingBox
    diff_type: DiffType
    pair_id: str
    """旧文档与新文档的配对标识。前端 LineSvg 的连线完全依赖它。

    后端必须保证：旧文档某页的某个 DiffRegion 与新文档某页的某个 DiffRegion
    共享同一个 pairId。added/removed 只有单侧有，pairId 仍要唯一。
    """

    conf: float | None = None
    """OCR 置信度，0-1。电子版 PDF 直接抽取文本时为 None（无需怀疑）。"""


class DocumentPage(ApiModel):
    page: int
    image: str
    """页面图片 URL（相对路径或绝对 URL）。"""

    width: int
    """像素宽。⚠️ 必须与实际渲染出的图片一致，否则 bbox 会全部错位。"""

    height: int
    diffs: list[DiffRegion] = Field(default_factory=list)
    total_bbox_count: int = 0
    uuid: str = ""


class DocumentDiffData(ApiModel):
    name: str
    pages: list[DocumentPage] = Field(default_factory=list)


class DiffSummary(ApiModel):
    total_diffs: int = 0
    additions: int = 0
    deletions: int = 0
    replacements: int = 0


class DiffDocFieldBO(ApiModel):
    """前端渲染差异所需的全部数据。"""

    old: DocumentDiffData
    new: DocumentDiffData
    summary: DiffSummary


# --------------------------------------------------------------------------- #
# 历史记录
# --------------------------------------------------------------------------- #


class HistoryEntry(ApiModel):
    """一次已结束的比对。只存元数据，页面图片属于可清理的缓存。"""

    task_id: str
    cache_path: str = ""
    """该次比对页面图片的缓存目录（绝对路径）。"""

    old_path: str
    new_path: str
    old_name: str
    new_name: str
    kind: str
    """pdf | image"""

    status: TaskStatus
    created_at: str
    """UTC ISO 8601 时间，前端按本地时区展示。"""

    page_count_old: int = 0
    page_count_new: int = 0
    summary: DiffSummary = Field(default_factory=DiffSummary)
    error: str | None = None


class HistoryResponse(ApiModel):
    items: list[HistoryEntry] = Field(default_factory=list)
    cache_bytes: int = 0
    """页面图片缓存占用的字节数。"""


class ClearHistoryResponse(ApiModel):
    removed: int = 0
    """删除的历史记录条数。"""

    cleared_cache: bool = False
    """是否删除了缓存目录。正在运行的任务会被保留。"""


class DeleteHistoryResponse(ApiModel):
    removed: bool = False
    """是否找到了这条记录并删除。"""

    cleared_cache: bool = False
    """是否删除了该次比对的页面缓存。"""


# --------------------------------------------------------------------------- #
# 任务接口
# --------------------------------------------------------------------------- #


class CreateTaskRequest(ApiModel):
    """POST /task 的请求体。

    文件本身走 multipart，这里只放元数据；解析参数后续再加。
    """

    dpi: int = 150
    """页面渲染 DPI。150 对中文合同够用，200 更清晰但图片体积翻倍。"""


class CreateTaskByPathRequest(ApiModel):
    """POST /task/by-path 的请求体 —— 桌面模式用。

    桌面端选文件走系统对话框，拿到的是绝对路径。直接把路径给 Python
    让它自己读，比把文件再走 HTTP 传一遍强：没有多余的拷贝，
    大文件也不占内存。

    ⚠️ 边界没破：Rust 依然只负责弹对话框返回路径，读文件的是 Python。
       这条规矩守住了，服务器部署版才有完整的业务能力。

    ⚠️ 这个接口只应该在本地桌面模式下暴露。独立部署时如果开放它，
       等于给了任意文件读取能力——需要加鉴权或直接禁用。
    """

    old_path: str
    new_path: str
    dpi: int = 150


class TaskData(ApiModel):
    status: TaskStatus
    render_data: DiffDocFieldBO | None = None
    error: str | None = None
    progress: float = 0.0
    """0-1，用于前端进度条。"""


class TaskResponse(ApiModel):
    task_id: str
    data: TaskData


class HealthResponse(ApiModel):
    ok: bool
    version: str
    model_loaded: bool = False
    """OCR 模型是否已加载。电子版 PDF 场景下始终为 False，属正常。"""
