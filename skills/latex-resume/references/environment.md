# 环境准备与轻量级 Rust 核心

v0.7 起底层渲染、PDF 校验、SVG 矢量转 PDF、静态字体生成与本地编辑器服务全部由单一纯 Rust 二进制 `latex-resume` 完成：

- **零 Python 虚拟环境（`.venv`）与零 `pip` 依赖**：彻底移除 ~200 MB 的 `pdfplumber`、`fontTools` 与 AGPL-3.0 的 `PyMuPDF`。
- **全许可兼容（MIT / Apache-2.0）**：PDF 解析与光栅化采用纯 Rust `hayro` / `hayro-interpret`，SVG 矢量转 PDF 采用纯 Rust `svg2pdf`，字体静态化与标点 CMap 修复采用纯 Rust `skrifa` / `read-fonts`，HTTP 预览服务采用轻量 `tiny_http`。
- **单一外部排版引擎**：仍以 LaTeX（Tectonic 或 XeLaTeX）作为唯一权威排版引擎，确保输出 `resume.tex` 可长期手工编辑与复编译。

## 首选启动路径

需要 Rust 工具链（MSRV 1.92+）构建一次二进制（或使用已预构建的 `latex-resume` 可执行文件），首次准备字体与引擎需要网络：

```sh
# 1. 构建纯 Rust 核心（一次性，release 产物约数 MB）
cargo build --release

# 2. 只读环境诊断（输出结构化 JSON）
./target/release/latex-resume doctor

# 3. 自动下载并校验 Tectonic 引擎与静态 Noto Sans SC 字体
./target/release/latex-resume setup
```

`latex-resume setup` 完成以下动作（不修改全局 PATH、不运行 `curl | sh`、不自动提权）：

- `.tools/bin/tectonic`：已有本地或 `PATH` 中的 Tectonic / XeLaTeX 时直接复用；否则按固定 SHA-256 下载官方发行版（支持 macOS/Linux x86_64 & ARM64、Windows x86_64）。
- `<skill>/assets/fonts/`：从固定 Google Fonts 提交下载 `NotoSansSC[wght].ttf` 与 `OFL.txt`，校验 SHA-256 后由纯 Rust `skrifa`/`read-fonts` 生成静态 `NotoSansSC-Regular.ttf` 与 `NotoSansSC-Bold.ttf`，并为共享字形的标点（`-`、`·`、`•`、`‧`、`・` 等 7 个码位）分配独立 GID，保证 PDF ToUnicode 无损提取。
- `.cache/`：缓存已校验的下载文件；字体产物记录在 `assets/fonts/build.json`，重复运行自动跳过。

## 兼容脚本入口

`skills/latex-resume/scripts/{build,verify,preview,setup,add_custom_logo,fetch_school_logos}.py` 保留为**零外部依赖的 Python 标准库转发脚本**，自动定位（或在有 `cargo` 时构建）`latex-resume` 二进制并原样转发参数，无需创建 `.venv`。

## 缺少 Rust 或 TeX 引擎时的处理

| 环境 | 推荐处理方式 |
| --- | --- |
| macOS | 检测 `cargo` / `rustc`；缺少时通过官方 `rustup` 或 Homebrew（`brew install rustup`）安装；TeX 引擎由 `latex-resume setup` 自动补齐（或 `brew install tectonic`）。 |
| Linux (Debian / Ubuntu) | 安装 Rust 工具链（`rustup`），若无法使用 Tectonic 预编译包可用发行版包管理器安装 `texlive-xetex texlive-lang-chinese texlive-latex-extra` 供 `--engine xelatex` 使用。 |
| Windows | 通过 `rustup-init` 或 `winget install Rustlang.Rustup` 安装 Rust；`latex-resume setup` 自动拉取 `windows-x86_64` Tectonic 二进制。 |

## 渲染与 OCR

- PDF 页面转 PNG 与全文/字形越界检查全部由纯 Rust `hayro` 完成，**不再依赖 Poppler (`pdftoppm`) 或 PyMuPDF**。
- 处理用户上传的扫描件/图片简历时，优先直接使用 agent 的多模态视觉能力阅读原图；如需本地 OCR 草稿辅助，可在权限内选用 Tesseract 并逐字回看原图核对。

## 常见故障处理

- **网络或缓存问题**：检查代理设置并保留 `.cache/`；离线环境提前联网完成一次 `setup` 和样例构建后，后续可使用 `--only-cached` 或 `--bundle /path/to/tlextras.tar`。
- **XeLaTeX 缺包**：根据 `build.log` 补齐 `fontspec xeCJK geometry xcolor hyperref titlesec enumitem multicol`。
- **缺字警告**：Noto Sans SC 覆盖简繁中文与基础拉丁/希腊字符，但不含彩色 emoji 或生僻符号；严禁放宽验证规则绕过 `Missing character` 告警。
