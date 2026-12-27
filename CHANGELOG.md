# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.7.0] - 2026-12-27

### Added
- **纯 Rust 核心引擎（`latex-resume`，MSRV 1.92）**：单一轻量原生二进制（stripped 约 8.7 MB，100% 宽松开源许可），提供 `doctor`、`setup`、`init`、`lint`、`build`、`verify`、`preview`、`templates`、`logos`、`add-logo`、`fetch-school-logos`、`sync-templates`、`thumbnail` 子命令。
- 纯 Rust PDF 文本/字形边界校验与 PNG / 缩略图光栅化（`hayro` / `hayro-interpret`）、SVG 安全白名单校验与矢量转 PDF（`svg2pdf`）、可变字体静态实例化（`skrifa` / `read-fonts`，含 GPOS 变体字距与 7 处标点独立 GID 克隆）及同进程本地预览 HTTP 服务（`tiny_http`）。
- 20 套模板单一声明式注册表 `skills/latex-resume/assets/templates/registry.json` 与幂等生成器 `sync-templates`，支持 `--paper a4|letter` 纸张切换与前端分类筛选（金融量化 / 学术研究 / 通用工程）。
- 开源社区治理文档与自动化：`CONTRIBUTING.md`、`CODE_OF_CONDUCT.md`、`SECURITY.md`、`CHANGELOG.md`、YAML Issue Forms、PR 模板、`CODEOWNERS` 与 `dependabot.yml`。

### Changed
- 优化全系列 20 套模板排版细节：三级色彩层级、中英文微距 `\CJKsetecglue`、无边框 PDF 元数据、贴边 `band` 节标题强调条、淡色双栏分隔线与 0.4pt 头像边框；刷新全部 40 张实测 PDF 缩略图与公开虚构样例。
- 重构 `SKILL.md` 为模式路由表、6 步生命周期与交付门禁清单，完善 `references/`（含 STAR/XYZ 与 JD 对齐规范）。
- `skills/latex-resume/scripts/*.py` 精简为零外部依赖的 Python 标准库转发脚本，自动调用 `latex-resume` 二进制。
- GitHub Actions 升级为 Ubuntu / macOS / Windows 三平台纯 Rust 校验与全量 20×5 模板验证流水线。

### Removed
- 移除 `skills/latex-resume/requirements.txt`、Python `.venv`、AGPL-3.0 `PyMuPDF`、`pdfplumber`、`fontTools` 依赖及旧版 `collection.json` 与耦合单测。

## [0.6.2] - 2026-10-25

### Added
- 已验收的图片简历复刻虚构样例（`examples/image-reconstruction/`），包含独立 `main.tex` / `content.tex`、长文本重排验证与差异记录。
- 跨平台图片复刻回归脚本 `scripts/validate-image-reconstruction.py`。

## [0.6.1] - 2026-10-25

### Changed
- 优化编辑器简约界面与 20 套模板的中英文缩略图预览及全量验证记录。

## [0.6.0] - 2026-10-25

### Added
- 扩展至 20 套内置简历模板（含 8 套金融量化主题与 TeX Gyre Termes 英文衬线支持）。
- 新增头像自适应排版、损坏草稿源码恢复框与更严格的图片复刻工作流。

## [0.5.1] - 2026-10-21

### Fixed
- 对齐可视化编辑器纸张宽度、缩放比例、字体与双栏分界到对应 LaTeX 模板度量。

## [0.5.0] - 2026-10-21

### Added
- 可视化编辑内核升级至 Tiptap 3.32.0，支持局部字号、行内加粗/链接与自定义图标尺寸。
- 随仓库分发 15 所高校矢量校徽（附固定来源 SHA-256、归属与权利边界说明）。

## [0.4.0] - 2026-10-21

### Added
- 新增 `classic` / `minimal` / `two-column` 三套可切换模板及缩略图选择面板。
- 支持本地高校校徽检索与下载器。

## [0.3.0] - 2026-10-21

### Added
- 本地编辑器自动保存与实时 LaTeX 预览链路，支持草稿/设置持久化与版本绑定导出。

### Fixed
- 修复 Windows 平台保存草稿时换行符被转换为 CRLF 导致逐字节校验不一致的问题。

## [0.2.0] - 2026-10-21

### Added
- 本地实时预览 HTTP 服务（含 Host/Origin/令牌校验与超时进程树清理）及 28 个内置品牌 SVG 矢量图标。

## [0.1.0] - 2026-10-21

### Added
- 首个可验证的 LaTeX 简历 Agent Skill，支持中英文 Markdown 编译、全文逐字校验、字形越界检查与逐页 PNG 渲染。

[Unreleased]: https://github.com/passionworkeer/latex-resume-skill/compare/v0.7.0...HEAD
[0.7.0]: https://github.com/passionworkeer/latex-resume-skill/compare/v0.6.2...v0.7.0
[0.6.2]: https://github.com/passionworkeer/latex-resume-skill/releases/tag/v0.6.2
[0.6.1]: https://github.com/passionworkeer/latex-resume-skill/releases/tag/v0.6.1
[0.6.0]: https://github.com/passionworkeer/latex-resume-skill/releases/tag/v0.6.0
[0.5.1]: https://github.com/passionworkeer/latex-resume-skill/releases/tag/v0.5.1
[0.5.0]: https://github.com/passionworkeer/latex-resume-skill/releases/tag/v0.5.0
[0.4.0]: https://github.com/passionworkeer/latex-resume-skill/releases/tag/v0.4.0
[0.3.0]: https://github.com/passionworkeer/latex-resume-skill/releases/tag/v0.3.0
[0.2.0]: https://github.com/passionworkeer/latex-resume-skill/releases/tag/v0.2.0
[0.1.0]: https://github.com/passionworkeer/latex-resume-skill/releases/tag/v0.1.0
