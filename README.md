# LaTeX Resume Skill

把简历改稿、项目背景访谈、LaTeX 排版、PDF 验证和实时可视化编辑交给你的 agent —— **v1.0 正式版基于纯 Rust 核心与跨平台 Tauri v2 桌面工作台（LaTeX Resume Studio），集成文件优先本地简历库、离线中英双语 ATS 匹配、多格式导出（PDF / HTML / ATS 纯文本 / `.tex`）、交互式证据台账审计、离线隐私脱敏、SHA-256 整库校验备份与全库健康体检**。

这是从实际简历制作流程中整理出的独立项目：**先核实内容，再组织表达，最后用可编辑的 LaTeX 排版，逐页检查成品**。支持中文和英文、A4 与 US Letter 纸张、20 套声明式简历模板、头像自适应双栏页眉、43 个本地品牌与高校矢量图标，以及 PDF / PNG / JPG 模板视觉复刻。

仓库只包含虚构示例，**没有作者的真实简历、联系方式、项目经历或历史截图**。

![虚构中文简历预览](examples/example-zh.png)

[中文示例 PDF](examples/example-zh.pdf) · [英文示例 PDF](examples/example-en.pdf) · [Skill 入口](skills/latex-resume/SKILL.md) · [岗位针对性对齐与 ATS 规范](skills/latex-resume/references/job-tailoring.md) · [完整流程](skills/latex-resume/references/workflow.md)

## v1.0 跨平台桌面工作台（LaTeX Resume Studio）

面向不想强依赖浏览器、且需要长期管理多岗位版本简历与个人工作资料的用户，`apps/desktop/` 提供了基于 **Tauri v2 + Rust** 的轻量跨平台桌面应用（Windows / macOS / Linux 原生安装包见 [GitHub Releases](https://github.com/passionworkeer/latex-resume-skill/releases)）：

- **轻量秒开、零本地 HTTP 端口**：桌面端直接通过 Tauri IPC 调用 `latex-resume-core`（macOS `.dmg` 约 8.5 MiB、Windows NSIS 约 6.0 MiB / MSI 约 8.3 MiB、Linux `.deb` 约 8.6 MiB），内置 20 套模板与 43 枚图标资源。
- **文件优先的本地简历库、跨简历 Diff 与岗位定制**：每份简历以人类可读目录保存 `resume.md`、`evidence.md`、`jd.md`、`meta.json` 与不可变快照 `snapshots/`，支持 SHA-256 去重快照、版本回滚（自动留存 `pre_restore` 备份）、**任意两份简历行级对比 Diff（支持仅看变更行）**，以及**一键基于底稿克隆定制岗位版（自动保留底稿与证据台账并附带目标 JD）**。
- **离线双语 ATS 匹配、交互式证据审计与隐私脱敏**：纯 Rust 离线计算关键词覆盖率与量化密度；交互式 `EvidenceAuditModal` 逐条列示待核验数字与占位符，支持一键生成 STAR 模板或行级定位源码；内置离线隐私脱敏导出（隐藏姓名/头像/邮箱/手机与自定义敏感词，脱敏产物保持 100% 可编译 Markdown 语法）。
- **多格式导出、旧简历导入与 SHA-256 整库备份**：支持原子导出已验 PDF、独立可打印 HTML、ATS 纯文本（及一键复制至网申表单）、可编辑 `.tex` 与完整 ZIP；支持从 `.md`、文本型 `.pdf` 及旧工作区迁移入库；支持带 `manifest.json` 哈希校验与防 Zip-Slip 的整库备份恢复。
- **个人资料中心双向关联与精选引用**：支持拖拽导入原始简历 PDF、项目复盘、目标 JD 与矢量素材，支持全文/标签筛选、简历-资料双向关联徽标跳转、内联备注/标签编辑，以及按段落精选摘录直接追加至 `evidence.md`。
- **现代化工作台体验**：支持浅色 / 深色 / 跟随系统主题、模板抽屉结构化度量标签与栏数筛选、可拖拽/键盘调节双栏宽度、全屏 PDF 灯箱目视检查、一键复制脱敏 `Doctor` 环境诊断报告，以及 `Cmd/Ctrl+S` / `Shift+S` / `K` 快捷键。

从源码运行或打包桌面端（需 Rust 1.94+ 与 Node 22.12+；Linux 另需 `libwebkit2gtk-4.1-dev libappindicator3-dev librsvg2-dev patchelf libxdo-dev`）：

```bash
cd apps/desktop
npm ci
npm run tauri:dev      # 本地热更新开发
npm run tauri:build    # 构建当前平台原生安装包 (.dmg/.app, .exe/.msi, .deb)
```

## v0.7–v0.8 架构亮点：轻量纯 Rust 内核

| 维度 | 旧版 Python 栈 (v0.6) | 新版纯 Rust 核心 (v0.7) |
| --- | --- | --- |
| 运行时依赖 | Python `.venv` + `PyMuPDF` + `pdfplumber` + `fontTools`（~200 MB） | 单一轻量原生二进制 `latex-resume`（数 MB，零 `.venv` / 零 `pip`） |
| 许可证合规 | 依赖 AGPL-3.0 `PyMuPDF` | Rust 核心依赖使用宽松许可（MIT / Apache-2.0：`hayro`、`svg2pdf`、`skrifa`、`tiny_http`） |
| 预览编译链路 | 编辑器 → `preview.py` → `build.py` → `tectonic` → `verify.py`（4 层进程） | Rust 进程内直接解析 Markdown、转 SVG、校验 PDF、光栅化 PNG（仅调用 TeX 引擎） |
| PDF 验证与渲染 | `pdfplumber` + `PyMuPDF` / `pdftoppm` | 纯 Rust `hayro` / `hayro-interpret`（~40–130 ms 完成全文提取、字形边界与 PNG 渲染） |
| 模板与工作流 | 20 份 regex 拼装 `.tex` + 运行时正则反查 | 单一声明式 `registry.json` + `sync-templates` + `init` / `lint` / `doctor` |

> LaTeX（Tectonic / XeLaTeX）仍然是唯一权威排版来源，确保每次构建都交付可长期手工编辑与独立重编译的 `resume.tex`。原有 `skills/latex-resume/scripts/*.py` 保留为零依赖的 Python 标准库转发入口。

## 直接复制给 agent

下面整段复制到 Codex、Claude Code、Antigravity 或其他能够读取文件和执行命令的 agent，再发送你的简历即可：

```text
请下载 https://github.com/passionworkeer/latex-resume-skill 到一个独立目录（已有时先检查本地修改，避免覆盖）。先阅读 README.md 和 skills/latex-resume/SKILL.md，按文档完成任务。

帮我把接下来提供的简历整理成可编辑 LaTeX 和可投递 PDF。先读取简历，结合我的目标岗位分析内容；可调整表达和结构，但不要编造项目、职责或成果数字。需要更多信息时，针对最影响简历质量的项目背景、本人贡献和验证结果向我提问；已确定的部分继续处理。

先运行 `latex-resume doctor` 检查环境；若缺少编译二进制、引擎或静态 Noto 字体，按文档运行 `cargo build --release` 和 `latex-resume setup` 自动补齐。不要让我手工重复你能完成的安装步骤。

使用 `latex-resume init --dir private/<name>` 创建私有工作区，修改后先跑 `latex-resume lint` 再构建。默认先用仓库中的简约单栏模板；如投递北美或国际岗位，可切换 `--paper letter`。如果我发送新的 PDF、PNG 或 JPG 模板，请按 reference-reconstruction.md 独立转录、测量并用真正可编辑的 LaTeX 重建，严禁把整张图贴作背景。

如果我希望自己修改文字，请启动 `latex-resume preview --workspace private/editor`，用系统默认外部浏览器打开。编辑器停顿 650ms 后自动保存并调用 LaTeX 排版，右侧显示真实 PDF 渲染的逐页 PNG。

把我的资料、证据、改稿和输出放在 private/ 或 output/ 中。不要提交或发布我的真实简历。生成后检查 verification.json（全文一致、页数、字形边界、编译日志）并逐页打开 PNG 目视检查后再交付。
```

## 上传图片，复刻成 LaTeX

把 PNG / JPG 简历截图或 PDF 发送给 agent：

```text
使用 latex-resume skill，按我上传的简历图片复刻 LaTeX。
保持原文和版式；看不清的文字标出位置并向我核对，不要猜数字或经历。
先保存原图、逐页转录和测量，再用真正的文字、章节和布局宏重建；不要整图贴背景。
交付可编辑的 main.tex、内容源码、所需字体与素材、可重复执行的构建命令、PDF 和逐页预览。
使用 `latex-resume verify --forbid-raster-images` 独立检查内容完整性，并把最终页面与原图比较，说明字体替代和仍有差异的位置。
```

详见 [图片复刻工作流](skills/latex-resume/references/reference-reconstruction.md) 与已验收样例 [examples/image-reconstruction/README.md](examples/image-reconstruction/README.md)。

## 20 套声明式模板（支持 A4 与 US Letter）

全部 20 套模板由 `skills/latex-resume/assets/templates/registry.json` 统一声明，支持三级色彩层级（深色强调 / 正文灰 / 弱化日期灰）、中英文微距 `\CJKsetecglue`、无边框 PDF 链接元数据、自适应双栏头像页眉与 `a4` / `letter` 纸张切换：

- **金融 / 量化（8）**：投行经典（`investment-banking`）、量化研究（`quant-research`）、量化开发（`quant-developer`）、资产管理（`asset-management`）、风险分析（`risk-analytics`）、交易策略（`trading`）、证券研究（`equity-research`）、私募投资（`private-equity`）。
- **学术 / 研究（2）**：学术履历（`academic`）、研究工程（`research-engineer`）。
- **通用 / 工程（10）**：经典单栏（`classic`）、简洁单栏（`minimal`）、彩色双栏（`two-column`）、紧凑单栏（`compact`）、现代左对齐（`modern`）、应届毕业生（`graduate`）、资深管理（`executive`）、咨询顾问（`consulting`）、工程技术（`engineering`）、编辑出版（`editorial`）。

![20套模板总览](examples/templates/gallery-v0.6.0.png)

[模板选型速查与完整清单](skills/latex-resume/references/templates.md) · [来源研究与许可](docs/TEMPLATE-RESEARCH-20261025.md)

## 本地快速开始

需要 Rust 1.92+（`cargo`）与首次准备字体/引擎时的网络（**无需 Python `.venv` 或任何 `pip` 包**）：

```bash
git clone https://github.com/passionworkeer/latex-resume-skill.git
cd latex-resume-skill

# 1. 构建纯 Rust 核心
cargo build --release

# 2. 检查并准备 Tectonic 引擎与静态 Noto Sans SC 字体
./target/release/latex-resume doctor
./target/release/latex-resume setup

# 3. 静态预检并构建中文示例
./target/release/latex-resume lint --source skills/latex-resume/assets/templates/example-zh.md
./target/release/latex-resume build \
  --source skills/latex-resume/assets/templates/example-zh.md \
  --template classic --paper a4 --pages 1 \
  --output output/example-zh
```

Windows PowerShell 将 `./target/release/latex-resume` 替换为 `.\target\release\latex-resume.exe`。

常用子命令一览：

- `latex-resume doctor`：输出结构化 JSON 环境诊断报告。
- `latex-resume setup`：按 SHA-256 下载校验 Tectonic 并在纯 Rust 中生成静态 Regular/Bold Noto 字体（修复标点 ToUnicode 映射）。
- `latex-resume init --dir private/my-resume --lang zh --template classic`：初始化私有工作区（含 `resume.md`、`evidence.md` 与 `editor-settings.json`）。
- `latex-resume lint --source <md> [--evidence <evidence.md>] [--strict-evidence]`：毫秒级静态语法、图标、占位符、字数密度与 STAR 证据台账数字交叉核验。
- `latex-resume match --source <md> [--jd <jd.md>] [--json] [--fail-under <score>]`：纯 Rust 离线中英双语 ATS / JD 关键词匹配、量化比例评分与 CI 阈值门禁。
- `latex-resume export --source <md> --format txt|html --output <file> [--template <id>] [--paper a4|letter]`：离线导出网申 ATS 纯文本或带模板配色与 `@media print` 样式的独立 HTML5。
- `latex-resume redact --source <md> [--output <out.md>] [--mask <term>...] [--mask-name] [--json]`：离线隐私脱敏（隐藏邮箱/手机/头像/姓名与自定义敏感词，保持可编译 Markdown 语法）。
- `latex-resume build --source <md> --output <dir> [--template <id>] [--paper a4|letter] [--avatar <img|pdf>]`：完整构建、验证并渲染逐页 PNG。
- `latex-resume verify --pdf <pdf> --expected <txt> --log <log> [--render <prefix>] [--forbid-raster-images]`：独立验证自定义 LaTeX PDF。
- `latex-resume preview --workspace private/editor`：启动本机可视化编辑器。
- `latex-resume templates [--category finance|academic|general] [--json]`：查看 20 套模板。
- `latex-resume logos [--query bupt] [--json]` / `latex-resume add-logo --file logo.svg --id mycorp`：搜索与安装本地 SVG 图标。
- `latex-resume library list|create|duplicate|tailor|import|check|snapshot|snapshots|diff|diff-resumes|restore|export|backup|verify-backup|restore-backup|docs|import-doc|delete-doc`：管理与桌面端共享的本地简历库、整库健康体检、跨简历对比、校验备份与个人资料文档。

> 旧命令 `python3 skills/latex-resume/scripts/{setup,build,verify,preview,add_custom_logo}.py` 仍作为零依赖标准库兼容脚本保留，会自动转发至上述纯 Rust 二进制。

## 可视化实时编辑与预览

```bash
./target/release/latex-resume preview --workspace private/editor
```

命令在 `127.0.0.1:8765` 启动纯 Rust 本地服务，并自动通过系统默认外部浏览器打开基于 Tiptap 3.35.3 的可视化编辑器（前端已预打包，无需 Node）：

- 左侧直接点击文字编辑，支持撤销/重做、加粗、超链接、局部字号（8–32 pt）、全文字号（8–18 pt）、A4 / US Letter 纸张切换与 20 套模板即时切换。
- 支持搜索插入内置 28 个公司/技术 SVG、15 所高校校徽以及 `assets/logos/custom/` 自定义图标，点击即可按 0.5 pt 步进调整 8–48 pt 尺寸。
- 输入停顿 **650ms** 后自动原子保存并在 Rust 进程内编译、校验、渲染右侧真实 PDF PNG；当前版本验证通过后才开放 PDF 与 PNG（多页自动打包 ZIP）导出。

详见 [编辑器说明](skills/latex-resume/references/editor.md)。

## 项目结构

```text
Cargo.toml                 Cargo Workspace 根配置（默认仅构建无 GUI 依赖的轻量 CLI）
crates/
  core/                    latex-resume-core：Markdown、20 套模板、SVG 转 PDF、PDF 校验与光栅化、字体静态化、本地简历与资料库
  cli/                     latex-resume：轻量原生 CLI 与本地 HTTP 预览服务
apps/
  desktop/                 LaTeX Resume Studio：Tauri v2 Rust 桌面端 + React 19 / TypeScript / Tiptap 3.32 三栏工作台
skills/latex-resume/
  SKILL.md                 Agent Skill 入口与模式路由
  agents/openai.yaml       Agent 集成元数据
  assets/templates/        registry.json 声明式注册表、20 套 .tex 模板、缩略图与虚构示例
  assets/editor/           预打包 Tiptap 浏览器可视化编辑器前端
  assets/logos/            28 个品牌 SVG、15 所高校 SVG 与许可证明
  assets/serif-fonts/      TeX Gyre Termes 英文衬线字体与 GUST 许可
  references/              工作流、访谈、JD 对齐、模板选型、图片复刻与环境文档
  scripts/                 零依赖 Python 标准库兼容转发脚本与下载校验清单
frontend/                  浏览器预览模式前端源码（维护者通过 npm run build 重新打包）
examples/                  可公开分享的虚构 PDF / PNG 与图片复刻样例
tests/                     前端单测（*.test.mjs）与零依赖兼容层测试（Rust 集成测试位于 crates/core/tests/ 与 crates/cli/tests/）
```

## 参与贡献、安全与许可

- **参与贡献**：欢迎通过 Issue / RFC 与 Pull Request 参与改进，请先阅读 [贡献指南 (CONTRIBUTING.md)](CONTRIBUTING.md)、[行为准则 (CODE_OF_CONDUCT.md)](CODE_OF_CONDUCT.md) 与 [变更日志 (CHANGELOG.md)](CHANGELOG.md)。
- **安全反馈**：发现安全边界问题请按 [安全策略 (SECURITY.md)](SECURITY.md) 私密上报。
- **许可与边界**：项目原创代码（含 Rust 核心、前端集成、模板与文档）采用 [MIT License](LICENSE)。所有 Rust 底层依赖均为 MIT / Apache-2.0 / BSD 宽松许可（已彻底移除旧版 AGPL-3.0 `PyMuPDF` 依赖）。模板沿用 `zheyuye/resume-chinese`、`sb2nov/resume`、`jankapunkt/latexcv` 的 MIT 署名；品牌与高校图标、Noto Sans SC（SIL OFL 1.1）与 TeX Gyre Termes（GUST Font License）的完整归属与使用边界见 [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) 与 [logos.md](skills/latex-resume/references/logos.md)。

## English

An evidence-based agent skill and cross-platform **Tauri v2 + Rust desktop workbench (`LaTeX Resume Studio`)** for resume editing, local resume library & snapshot diff/restore, personal reference docs hub, JD tailoring, editable LaTeX typesetting across 20 switchable templates (A4 & US Letter), and PDF/image reference reconstruction — powered by a lightweight pure-Rust core (`hayro`, `svg2pdf`, `skrifa`, `tiny_http`) with zero Python `.venv` and zero AGPL `PyMuPDF` dependencies. Download native macOS / Windows / Linux installers from [Releases](https://github.com/passionworkeer/latex-resume-skill/releases), or build the headless CLI with `cargo build --release` and read [SKILL.md](skills/latex-resume/SKILL.md).
