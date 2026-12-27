# 本地可视化简历编辑器

可视化编辑内核复用 MIT 许可的 Tiptap 3.32.0，前端已预打包，终端使用者无需安装 Node；后端服务与构建、SVG 矢量转换、PDF 验证、PNG 渲染全部运行在单一轻量级纯 Rust 进程（`latex-resume preview`）内，无需 Python `.venv`、无需 `PyMuPDF`、不再多层拉起子进程。

## 启动

先确保已完成工具链准备（`latex-resume doctor` / `latex-resume setup`），再从仓库根目录运行：

```sh
./target/release/latex-resume preview --workspace private/editor
```

也可通过兼容脚本 `python3 skills/latex-resume/scripts/preview.py --workspace private/editor` 启动。默认监听 `127.0.0.1:8765` 并使用**系统默认外部浏览器**打开页面，不对外网暴露。

导入已有 Markdown 原稿（建议使用全新工作区）：

```sh
./target/release/latex-resume preview \
  --source private/resume.md --workspace private/editor-import --pages 1
```

`--source` 会将原稿及其引用的相对路径头像一并复制到工作区，并规范头像引用，不回写原文件；若工作区已有不同草稿会拒绝覆盖。

常用参数：

- `--pages 1`：预期页数（1–20）；不符时验证报错，不静默删内容。
- `--port 0`：自动分配可用本机端口并在终端打印地址。
- `--no-open`：仅启动服务，不自动打开浏览器。
- `--engine auto|tectonic|xelatex`：指定排版引擎。

## 编辑、模板、纸张与导出

1. **所见即改**：左侧像真实纸张一样点击文字直接编辑，无需手写 Markdown 语法。
2. **格式工具栏**：支持撤销/重做、加粗、超链接（`https://` / `http://` / `mailto:`）、选区字号（8–32 pt，步进 0.5 pt）、添加章节/经历/要点/段落。经历条目包含机构、职位、日期三栏，支持 `Tab` / `Shift+Tab` 切换字段。
3. **20 套模板与纸张切换**：点击顶部「切换模板」，按「全部模板 / 金融量化 / 学术研究 / 通用工程」筛选全部 20 套排版，并可切换「中文 / English」真实样例缩略图。切换模板保留当前正文，不翻译或替换内容。在右上「排版设置」中可调节全文字号（8–18 pt）、纸张尺寸（A4 / US Letter）与预期页数。
4. **本地图标**：点击「图标」搜索内置 28 个品牌/技术图标、15 所高校校徽以及 `assets/logos/custom/` 自定义图标；插入后点击图标即可调整尺寸（8–48 pt）。
5. **实时 LaTeX 预览与版本绑定导出**：编辑停顿 **650ms** 后自动保存并在 Rust 进程内调用 TeX 编译、校验与 `hayro` PNG 渲染。只有当前修订版本、模板与纸张全部通过验证后，「导出 PDF」与「更多导出 → PNG 图片」才会启用；继续编辑立即使旧导出失效。单页 PNG 直接下载，多页 PNG 打包为 `resume-previews.zip`。

## 保存、备份与故障恢复

- Markdown 原稿保存正文、加粗、链接、局部字号与图标尺寸；模板 ID、全文字号、纸张尺寸和预期页数保存在工作区 `editor-settings.json`。
- 每次编译前先原子写入 `resume.md`，仅当内容确有变化时将旧版本备份为 `resume.previous.md`；语法错误、编译失败或 600 秒超时均保留当前草稿并清理编译进程树。
- 重启后若原稿包含不闭合标记或非法语法，编辑器自动进入「原稿修复区」，完整保留原文并支持修正后恢复可视化编辑。
- 服务启用严格的 `Host`/`Origin` 校验、常量时间 `X-Session-Token` 校验、严格 CSP（禁止 `unsafe-eval`）和静态资源路径白名单。

## 前端维护

前端源码位于仓库 `frontend/`；修改后在仓库根目录运行 `npm ci && npm run build && npm test`，将更新后的 `skills/latex-resume/assets/editor/bundle.js`、`bundle.css` 和 `THIRD_PARTY_NOTICES.md` 一并提交。
