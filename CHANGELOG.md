# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Changed
- 桌面端改用 Vite 8 与 React 插件 6，源码构建要求 Node 22.12+。构建时生成前端依赖许可清单，并检查 Lightning CSS 不进入桌面分发资源。
- 同步可视化编辑器和桌面端的 Tiptap 至 3.35.3，用 esbuild 0.28.2 重新打包内置编辑器并更新第三方声明。
- 桌面端升级至 TypeScript 7.1.2 和 lucide-react 1.96.0，加载 Vite 客户端类型以检查样式导入。Dependabot 将 Vite 与 React 插件放在同一组检查。

## [1.0.0] - 2026-12-28

### Added
- **纯 Rust 离线 ATS 纯文本与自包含 HTML5 导出器（PR #73）**：新增 `crates/core/src/export.rs` 与 `latex-resume export`，支持逻辑阅读顺序 ATS 纯文本与复用模板配色/字体/边距的独立可打印 HTML5（严格 XSS 转义、`http/https/mailto` 链接白名单、转义括号 URL 支持、中英文 `<html lang>` 自动识别与 CSS Hex 校验）。
- **桌面端多格式导出与一键复制 ATS 文本（PR #74）**：新增 `render_resume_ats_text`、`export_resume_ats_text`、`export_resume_html`、`export_resume_tex` IPC 与原子写入 `write_export_atomic`，并在 `PreviewPane` 集成紧凑的 `更多导出…` 菜单与一键复制 ATS 文本按钮。
- **交互式证据台账审计面板与 STAR 模板生成器（PR #75）**：新增 `evidenceHelpers.ts` 单测与 `EvidenceAuditModal`，支持去重批量生成 STAR 核验条目至 `evidence.md` 及从占位符告警精准跳转并高亮源码对应行。
- **纯 Rust 离线简历隐私脱敏器与桌面端脱敏导出（PR #76）**：新增 `crates/core/src/redact.rs`、`latex-resume redact` 与 `RedactExportModal`，离线隐藏邮箱、手机号、头像、可选页眉姓名与自定义敏感词（零 PII 回显，且输出保持 `lint_markdown` 100% 可编译合法语法）。
- **桌面工作台交互升级：可拖拽分栏、全屏 PDF 灯箱与环境诊断弹窗（PR #77）**：新增鼠标拖拽 + 键盘 `←`/`→`/`Home` 无障碍分栏调节、全屏高清 PDF 灯箱（`←`/`→`/`Esc`）、以及支持一键复制自动脱敏本机路径用户名报告的 `DoctorDiagnosticsModal`。
- **整库批量健康体检与兼容 Rust 依赖升级（PR #78）**：新增 `check_library_health` 与 `latex-resume library check [--strict] [--json]`，批量核验全库模板、Lint、纸张、头像文件存在性、证据与占位符、文档 SHA-256 完整性及悬挂关联；升级 `roxmltree 0.21`、`sha2 0.11`、`similar 3.3`、`getrandom 0.4` 并同步双 `Cargo.lock`。

### Changed
- **CI 现代化与 Dependabot 全仓覆盖（PR #61）**：将 `verify.yml` 与 `desktop.yml` 全面升级至 Node 24 原生动作（`checkout@v7`、`setup-node@v7`、`setup-python@v7`、`upload-artifact@v7`、`download-artifact@v8`），补充 `verify.yml` 并发取消与根 `Cargo.toml`/`Cargo.lock` 桌面端触发路径，并在 `.github/dependabot.yml` 启用桌面端覆盖与 minor/patch 分组聚合。
- 统一文档与 CLI 帮助中 `jd.md` 文件名，更新 `SECURITY.md`（`1.0.x`）、`THIRD_PARTY_NOTICES.md`、`editor.md`、`SKILL.md`、`README.md` 与 `docs/VALIDATION.md` 并同步全仓 `1.0.0` 版本号与锁文件。

### Fixed
- 修复 `delete_resume` 删除简历后未从 `docs/index.json` 清理已删 ID 导致悬挂文档关联的问题（PR #78）。

## [0.9.0] - 2026-12-27

### Added
- **纯 Rust 离线中英双语 JD / ATS 匹配引擎（PR #32）**：新增 `crates/core/src/ats.rs` 与 `latex-resume match` CLI（支持技术别名归一化、中英文词组抽取、量化要点占比与 `--fail-under` 门禁退出码 2）。
- **桌面端实时 ATS 匹配仪表盘（PR #33）**：在 `PreviewPane.tsx` 集成无感离线 ATS 评分卡、缺失高权关键词标签与一键复制缺失词功能。
- **纯 Rust 旧简历导入与工作区迁移（PR #34）**：新增 `crates/core/src/import.rs` 与 `latex-resume library import`，支持从 `.md`、文本型 `.pdf`（`hayro` 抽取并自动归档原件）及旧版工作区迁移入库，具备头像路径穿越防护与旧设置安全回退。
- **桌面端简历导入向导（PR #35）**：新增 `ImportResumeModal` 与 `Cmd/Ctrl+K` 快速导入入口，失败时原地保留错误反馈。
- **SHA-256 校验整库 ZIP 备份与无损恢复（PR #36）**：新增 `crates/core/src/backup.rs` 与 `library backup` / `verify-backup` / `restore-backup` 子命令，严格校验 `manifest.json` 哈希、拦截未登记文件与 Zip-Slip 路径穿越，并支持 `skip` / `rename` 冲突策略及文档关联自动重映射。
- **桌面端偏好设置、Dark Mode 与一键备份恢复界面（PR #42）**：新增 `SettingsModal`、`:root[data-theme="dark"]` 语义色板、引擎/防抖/默认纸张持久化及一键整库备份恢复 UI。
- **纯 Rust 证据台账数字交叉核验与占位符审计（PR #43）**：新增 `crates/core/src/evidence.rs`、`latex-resume lint --evidence --strict-evidence` 与桌面端 Lint 状态栏核验胶囊，支持 ASCII 词边界占位符精准匹配。
- **跨简历行级 Diff 与克隆定制岗位版工作流（PR #44）**：新增 `diff_two_resumes`、`tailor_resume_from_base`、`library diff-resumes` / `tailor` CLI、`TailorResumeModal` 及 `DiffModal` 仅看变更行与零差异提示。
- **桌面端个人资料中心全文筛选、双向关联与精选引用（PR #45）**：新增 `docsHub.ts` 辅助模块与单测、侧栏全文/标签/已关联筛选、简历卡关联资料徽标双向跳转、`DocViewerModal` 内联备注/标签编辑与按段落精选摘录追加至 `evidence.md`。
- **模板抽屉结构化度量展示与按栏数筛选（PR #46）**：在 `TemplateDrawerModal` 展示强调色点、单双栏、衬线/无衬线、标题/节字号及页边距度量，并同步 `0.9.0` 版本号与文档。

### Fixed
- 修复同毫秒内连续创建快照时因内容哈希与时间戳相同引发的快照 ID 覆盖竞争，追加单调递增后缀避免碰撞（PR #36）。
- 修复暗色模式下校验抽屉与卡片文字对比度及新建简历弹窗未应用默认纸张偏好的问题（PR #42）。

## [0.8.0] - 2026-12-27

### Added
- **Cargo Workspace 分层架构（PR #19）**：将纯 Rust 核心拆分为独立库 crate `crates/core`（`latex-resume-core`）与轻量 CLI crate `crates/cli`（`latex-resume`，默认工作区成员），桌面端与 CLI 共享同一套编译、模板、校验与渲染逻辑，同时保持根目录 `cargo build --release` 零 GUI 依赖。
- **文件优先的本地简历库、版本快照与个人资料文档中心（PR #20）**：新增 `crates/core/src/library.rs` 与 `latex-resume library` CLI 子命令，支持多简历管理（`resume.md` / `evidence.md` / `jd.md`）、SHA-256 去重自动快照与手动里程碑快照、`similar` 行级 Unified Diff、带 `pre_restore` 保护的安全回滚、ZIP 归档导出，以及原始简历 PDF/图片/Markdown 资料导入与 `hayro` 首页预览渲染。
- **Tauri v2 跨平台桌面工作台 `LaTeX Resume Studio`（PR #21）**：基于 Tauri v2 + Rust 后端（27 个 IPC 命令、零本地 HTTP 端口、只读包资源自动同步至可写 `app_data_dir/skill-runtime`、严格路径沙箱与原生态矢量图标）以及 React 19 + TypeScript + Tiptap 3.32 现代化三栏前端工作台，支持一键在系统文件管理器中打开本地简历库目录。
- **桌面端快捷交互与草稿保护（PR #24）**：新增 `Cmd/Ctrl+S` 立即保存预览、`Cmd/Ctrl+Shift+S` 快捷里程碑快照、`Cmd/Ctrl+K` 键盘快速切换简历面板、`Esc` 关闭弹窗、防抖窗口内切换/复制/删除竞态保护及顶部简历元信息编辑弹窗。
- **Windows / macOS / Linux 三端桌面安装包 CI 与自动发布（PR #22）**：新增 `.github/workflows/desktop.yml`，在三端自动执行前端与 Rust 校验并打包发布 Linux `.deb`、macOS `.dmg` / `.app.zip`、Windows NSIS `-setup.exe` / WiX `.msi` 与规范化 `SHA256SUMS-desktop.txt`。

### Fixed
- `crates/core/src/setup.rs` 的 `download_verified` 增加 4 次指数退避重试与 Windows 安全重命名回退，修复偶发 `HTTP 503` 导致的首次环境准备中断（PR #19）。
- `delete_resume` 删除非当前激活简历时保留原有 `active_resume_id`，并补全 CLI `library list --query/--tag` 与 `library create --tag` 过滤能力（PR #20）。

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

[Unreleased]: https://github.com/passionworkeer/latex-resume-skill/compare/v1.0.0...HEAD
[1.0.0]: https://github.com/passionworkeer/latex-resume-skill/compare/v0.9.0...v1.0.0
[0.9.0]: https://github.com/passionworkeer/latex-resume-skill/compare/v0.8.0...v0.9.0
[0.8.0]: https://github.com/passionworkeer/latex-resume-skill/compare/v0.7.0...v0.8.0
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
