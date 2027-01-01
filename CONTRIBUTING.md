# 参与贡献 / Contributing Guide

欢迎参与 `latex-resume-skill` 的开发与改进！本指南约定项目的标准开源协作流程，涵盖 Issue 讨论、Fork 开发、提交规范、本地门禁检查、Code Review 与安全隐私边界。

## 1. 协作流程总览

```text
[1] 先提 Issue / RFC（架构改动或新特性先对齐方案）
          │
          ▼
[2] Fork 仓库并基于最新 main 创建语义化分支
          │
          ▼
[3] 本地开发 + 原子化 Conventional Commits
          │
          ▼
[4] 跑通自动化门禁 + 逐页目视检查渲染 PNG
          │
          ▼
[5] 向 main 提交 Pull Request（关联 Closes #<id>）
          │
          ▼
[6] 维护者批准三平台 CI + Code Review → 修改/回应 → 合入
```

### 什么时候必须先开 Issue？

- **必须先开 Issue / RFC**：架构重构、破坏性变更（如依赖或 CLI 契约调整）、新增或大改模板体系、调整 Skill 核心约束。
- **可直接提 PR**：错别字修正、明显的小型 Bug 修复、单测补充或局部文档更新（仍需说明背景与验证方式）。

请使用仓库内置的 Issue 表单：
- 缺陷反馈：[Bug Report](.github/ISSUE_TEMPLATE/bug_report.yml)
- 功能建议 / 架构提案：[Feature Request / RFC](.github/ISSUE_TEMPLATE/feature_request.yml)
- 新简历模板提案：[Template Proposal](.github/ISSUE_TEMPLATE/template_proposal.yml)

---

## 2. 开发环境与分支规范

### Fork 与同步上游

```bash
git clone git@github.com:<your-account>/latex-resume-skill.git
cd latex-resume-skill
git remote add upstream https://github.com/passionworkeer/latex-resume-skill.git
git fetch upstream
git checkout -b feat/your-topic upstream/main
```

### 分支命名建议

- 新功能：`feat/<short-kebab-name>`
- 缺陷修复：`fix/<short-kebab-name>`
- 架构重构：`refactor/<short-kebab-name>`
- 模板/排版：`templates/<short-kebab-name>`
- 文档与规范：`docs/<short-kebab-name>`

### 提交信息规范（Conventional Commits）

保持提交粒度原子化——**每条提交都应可独立编译并通过测试**：

```text
<type>(<scope>): <concise imperative summary>
```

常用 `type`：`feat`、`fix`、`refactor`、`docs`、`test`、`chore`、`ci`、`perf`。
常用 `scope`：`core`、`library`、`desktop`、`templates`、`editor`、`skill`、`logos`、`ci`、`docs`。

示例：
- `feat(core): add US Letter paper option to markdown emitter`
- `fix(templates): prevent overfull hbox on long quant section titles`
- `docs(skill): clarify JD gap analysis and evidence rules`

---

## 3. 代码、模板与资产不可逾越的边界

1. **隐私与虚构样例**：严禁在公开提交、Issue 截图、测试或 `examples/` 中包含任何真实个人简历、姓名、联系方式、照片或私有项目数据。所有私有资料仅放在 `.gitignore` 覆盖的 `private/` 或 `output/`。
2. **许可证清洁**：
   - 本仓库原创代码采用 MIT License；新增依赖必须为宽松开源许可（MIT / Apache-2.0 / BSD / ISC / Zlib），**禁止重新引入 GPL / AGPL（如 PyMuPDF）或 `UNLICENSED` 包**。
   - 桌面端仅允许 Vite 间接引入的 Lightning CSS 及其平台绑定（MPL-2.0）作为构建工具例外。不得将其源码、原生模块或 `node_modules` 随应用分发。升级后运行 `npm run build` 并核对 [第三方声明](THIRD_PARTY_NOTICES.md)。
   - 新增字体、SVG 图标或参考模板必须提供可核验的固定来源、SHA-256 与上游许可文件，并在 `THIRD_PARTY_NOTICES.md` 及对应目录登记。
3. **LaTeX 权威性与安全边界**：
   - LaTeX（Tectonic / XeLaTeX）始终是最终 PDF 的唯一排版来源，禁止跳过 TeX 用 HTML/截图直接冒充成品。
   - 始终禁止 shell-escape（`--untrusted` / `-no-shell-escape`），任何用户 Markdown、URL、SVG 与本地文件均须按不可信数据严格校验与转义。
4. **模板声明式单一真源**：修改模板样式时请编辑模板定义来源并执行同步脚本，确保生成产物与源码零漂移。

---

## 4. 提交 PR 前的本地验收门禁

在发起 PR 前，请按改动范围运行对应的本地检查（完整命令见 [README.md](README.md) 与 `.github/workflows/verify.yml`）：

1. **Rust 核心工作区（`crates/core` + `crates/cli`）**：
   ```bash
   cargo clippy --workspace --all-targets -- -D warnings
   cargo test --workspace --locked
   cargo build --release --locked
   ```
2. **Tauri v2 桌面工作台（涉及 `apps/desktop/` 或 `crates/core/` 时）**：
   ```bash
   cd apps/desktop
   npm ci
   npm test
   npm run build
   cd src-tauri
   cargo clippy --all-targets -- -D warnings
   cargo test --locked
   ```
   > Linux 本地构建桌面端需先安装 `libwebkit2gtk-4.1-dev libappindicator3-dev librsvg2-dev patchelf libxdo-dev`。
3. **模板同步与零依赖兼容脚本**：
   ```bash
   ./target/release/latex-resume sync-templates
   git diff --exit-code -- skills/latex-resume/assets/templates/*.tex
   python3 -m unittest discover -s tests -v
   ```
4. **浏览器模式前端编辑器（涉及 `frontend/`、`package.json` 或模板元数据时）**：
   ```bash
   npm ci
   npm run build
   npm test
   git diff --exit-code -- skills/latex-resume/assets/editor/bundle.js skills/latex-resume/assets/editor/bundle.css skills/latex-resume/assets/editor/THIRD_PARTY_NOTICES.md
   ```
5. **端到端真实编译与视觉复核**：
   - 对受影响的模板/样例执行真实编译与 `verification.json` 检查（全文一致、页数达标、0 字形越界、0 TeX 字体/溢出告警）。
   - 若涉及排版、字体、图标或编辑器纸张视图，**必须打开生成的逐页 PNG 目视检查**并在 PR 说明中写明检查范围。
6. **变更日志**：对用户可见的功能、修复或兼容性变更，请同步更新 [CHANGELOG.md](CHANGELOG.md) 的 `[Unreleased]`（或目标版本）条目。

---

## 5. Pull Request 与 Code Review 规范

- **小步快跑与单一职责**：单个 PR 聚焦一类清晰目标（如核心基础模块、模板排版或文档/CI 切换）。涉及跨模块大型重构时，先在 Tracking RFC Issue 中拆解阶段，再分多个独立可编译、CI 全绿的小 PR 逐步合入，避免一次提交上万行、上百文件的巨型 PR 导致无法有效评审。
- 使用 [PR 模板](.github/PULL_REQUEST_TEMPLATE.md) 清晰说明：**为什么改、改了什么、兼容性影响、实际验证与未覆盖项**。
- 若 PR 解决已有 Issue，请在正文写明 `Closes #<issue-number>`，以便合入时自动闭环。
- 首次外部 Fork 贡献者的 GitHub Actions 需等待维护者点击 **Approve and run**，CI 在 **Ubuntu、macOS、Windows** 三平台全部通过且维护者 `Approve` 后合入。
- 请在 Review 讨论中直接回应每条意见；需要更新分支时优先 `git rebase upstream/main` 并使用 `git push --force-with-lease`。

---

## 6. 行为准则与安全报告

- 参与讨论与协作请遵守 [行为准则 (CODE_OF_CONDUCT.md)](CODE_OF_CONDUCT.md)。
- 发现安全漏洞（如命令注入、路径穿越、XSS/CSRF 或 SVG/TeX 逃逸）请勿公开提 Issue，请按 [安全策略 (SECURITY.md)](SECURITY.md) 私密上报。

---

## English Summary

1. **Open an Issue / RFC first** for architectural changes, breaking updates, or new templates.
2. **Fork** the repo, branch from `upstream/main`, and write atomic **Conventional Commits** (`feat`, `fix`, `refactor`, `docs`, `test`, `ci`).
3. **Never commit personal resume data** or non-permissive (`GPL`/`AGPL`/`UNLICENSED`) dependencies; preserve upstream licenses in `THIRD_PARTY_NOTICES.md`. The only build-tool exception is Vite’s Lightning CSS and its platform bindings (MPL-2.0), which must stay out of the shipped app.
4. **Run all local checks** (Rust clippy/tests, Node editor build/tests, Python shim tests, template sync diff check, and visual PNG review) before opening a PR referencing `Closes #<id>`.
5. All PRs require passing 3-platform CI (Linux, macOS, Windows) and maintainer review approval.
