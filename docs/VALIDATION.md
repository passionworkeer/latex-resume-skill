# 验证记录

验证日期：2026-10-21。公开测试只使用虚构材料；原始个人简历未加入本仓库。

## 检查范围

- 本地环境：macOS ARM64、Python 3.13、Tectonic 0.17.0。
- 从空的项目虚拟环境安装固定直接依赖，下载和校验字体，生成 Regular/Bold 静态字库。
- 模拟没有 PATH 编译器的情况，实际下载并执行固定版本的用户目录 Tectonic。
- 单元与回归检查：文本转义、Unicode、链接标签、错误输入、文字遗漏、页数、越界、缺字/替代字体/溢出日志、旧产物清理、源文件与软链接保护。
- 实际编译中文和英文虚构例子；正文逐字比对、页数、字形边界、编译日志检查和全部页面渲染。
- 独立 agent 使用额外的特殊字符与 URL 样例做前向验证；内容改写另有不夸大单次本地实验的行为演练。

示例 PDF 和预览在 `examples/`。与发布示例对应的哈希和验证结果在 `examples/validation.json`；机器报告不能替代视觉判断，视觉结果单独记录。

## 平台说明

安装器包含 macOS/Linux ARM64 与 x86_64、Windows x86_64 的官方下载和校验清单。配置了 Ubuntu、macOS、Windows 的 GitHub Actions，真实云端状态以仓库 Actions 对应提交为准，不能把配置存在当作全部平台测试通过。

本地未验证 XeLaTeX 路径、Windows ARM、其他 Linux 发行版、商业字体、任意 OCR 引擎或所有多栏模板。PDF/PNG 模板复刻是一套给 agent 执行的测量、重建和视觉比较流程，不是通用的像素自动转换器。

## 本轮修正

- 创建虚拟环境前解析 Python 启动器的真实路径，避免某些符号链接安装记录错误的标准库目录。
- 构建前清理本工具已知的旧 PDF、预览和报告，避免新编译失败后沿用旧结果；保护输入文件和无关文件。
- Windows 本地编译器路径包含 `.exe`。
- 缺失或空的指定编译日志报错；不提供日志时不能得到整体通过。
- 默认字体禁用会改变 ASCII 字符序列的排版连字；保持严格文字比对。

- 为中点、列表圆点和连字符建立独立字形映射，避免 PDF 提取把标点变成其他字符；通过保存/重载字体的回归检查。

## v0.2 编辑器与图标

- 27 项本地测试通过，新增 Host/Origin/令牌校验、草稿保存与导入冲突、并发锁、错误/超时、预览顺序、进程树清理、SVG 校验与矢量转换。
- 28 个 SVG 的固定来源、SHA-256 和元素白名单全部核对；逐个转换为矢量 PDF。Windows 超时清理分支由 mock 验证，POSIX 父孙进程清理由真实子进程验证。
- 中文、英文和图标三个虚构示例均实际编译、逐字比对、单页/边界/日志检查通过，所有最终页面已人工视觉检查。对应哈希在 examples/validation.json。
- 现有外部 Chrome 原生界面验证：初次生成真实 PNG/PDF，手动修改中文与数字后显示旧预览过期，图标选择器正确插入 GitHub 标记，再次生成新 PDF；不闭合加粗输入失败时草稿仍保存、旧 PDF 标为过期。
- 本机曾高负载导致旧 180 秒限制超时；上限调整为 600 秒并清理整个本次编译进程树。没有终止其他任务进程。
- 浏览器交互验证仅覆盖本机桌面 Chrome；没有声称已测试所有浏览器或移动设备。GitHub Actions 对三个平台的后端测试与全部示例构建以最终提交状态为准。

- 跨平台回归修正：测试草稿显式按 UTF-8 读取，下载接口逐字节保留文件；编译子进程显式输出 UTF-8。JSON 传输大小上限容纳转义开销，解码后的源码仍严格限制为 200000 字节。

## v0.3 自动 LaTeX 预览

- 36 项 Python 测试与 2 项前端状态测试通过，覆盖草稿/字号恢复、并发保存、缓存回退和版本绑定导出；ByteMD 生产包可由锁定依赖重新构建。
- 外部桌面 Chrome 实测：追加中文与数字、按钮加粗、11 pt 字号均自动排版；不闭合加粗时保存草稿并禁用旧 PDF/PNG 导出；撤销后自动恢复。PDF、PNG 与 Markdown 下载逐字节等于本次构建 PDF、页面和当前草稿。
- 中文、英文和图标三个最终发布样例重新编译、全文/单页/边界/日志检查通过，逐页视觉检查无重叠、裁切。报告绑定新模板与 PDF 哈希。
- 前端只复用 ByteMD 编辑部分，右侧是 LaTeX PDF 渲染出的 PNG；没有 HTML 简历打印路径。UI 为独立 CSS，未引入 UNLICENSED 的 Tea npm 包。完整前端第三方许可随源码和预构建包发布。
- 自动编译在停止输入 650 ms 后触发，完成仍需要编译与验证时间；首次资源下载、机器负载和文档长度会影响延迟。未声称逐键瞬时渲染；中文文本输入和粘贴已测，系统中文 IME 组合输入未单独覆盖。

- 首次 v0.3 Windows CI 发现草稿保存时 LF 被平台转换为 CRLF；改为写入明确的 UTF-8 字节，保持下载/备份内容一致，保留原严格逐字节断言。

## v0.4 模板选择与学校校徽

- 45 项本地 Python 测试、3 项前端状态测试通过。覆盖模板白名单、设置持久化、旧工作区兼容、编译参数与结果绑定、缩略图路径、本地校徽 resolver。
- classic/minimal/two-column 对同一份中英文内容分别实际构建，6 个样例均为1页、全文精确匹配、无字体/溢出/越界告警；最终页面由模板 agent 逐页视觉检查。样例及 PDF 哈希见 examples/templates/validation.json。
- 外部 Chrome 实测缩略图面板、经典→简洁→双栏切换、切换时禁用旧导出，且切换后 Markdown 字节不变。刷新恢复双栏选择；输入“北邮”找到并插入 bupt 校徽。
- 固定来源目录含20校，当前15校本地下载成功、5校被SVG结构校验拒绝；全部28品牌+15本地校徽成功转换矢量PDF。校徽素材及含校徽的验证输出未加入公开仓库，公开发布仅目录与下载器。

## v0.5 可视化编辑与校徽发布

- Tiptap 3.35.3 取代 ByteMD；测试覆盖虚构中英文、图标与样式示例的语义往返、中文和字面标点、嵌套字号/粗体、链接中的条目分隔符、拒绝无效格式、旧导出失效。
- Python 全量 51 项测试通过。三模板实际编译的样式样例均全文匹配、1页，无字体/溢出/页面边界问题；PDF 中局部16/12.5/18pt文字与12/28pt北邮校徽高度经过提取核对，逐页视觉检查通过。
- 外部 Chrome 实测：直接改中文姓名、选区24pt与加粗、全局11pt、插入北邮校徽、点击选中后改变26.5pt尺寸、三模板切换、当前PDF下载。下载PDF共1页，包含修改后的文字；重载恢复文字、字号、校徽尺寸及双栏设置。
- 用户原工作区升级前备份原稿和设置，继续使用相同工作区；所有验证修改在独立虚构内容工作区完成。
- 公开15校 SVG 改用固定 soulteary 来源，43个公开图标包含28品牌和15学校；逐文件hash/SVG安全/矢量PDF检查和15校联系表视觉复核通过。保留上游集合许可、原作者署名及学校权利说明，不分发原受限来源素材。
- CI 继续覆盖 Linux/macOS/Windows，并增加每套模板的 example-styles.md 真实构建；本节本地验证不替代CI实际状态。

## v0.5.1 左右排版对齐

- 本地18项前端测试、53项Python测试覆盖集合通过；新增模板度量读取、样式不改变双栏分界、非正方形logo的LaTeX宽高限制，HTTP素材解析仍通过hash/SVG安全路径。
- 外部Chrome切换三模板，核对经典同排、简洁两行、双栏三行条目；实际左右纸张宽度在适应宽度时均586px，在100%时均793.695px。使用同一Noto字体，全文11pt、选区25pt、北邮校徽28pt均同步生成成功；两侧滚动位置实测133px/133px。
- 样式示例实际双栏PDF：174/174字符完整匹配，1页，无字体、溢出或页面边界问题；浏览器实际预览已目视核对。最终换行和分页仍由TeX决定，不宣称像素级完全一致。
- 用户原工作区保留，升级前备份原稿与设置；验证用虚构内容及截图均留在private目录。

## 2026-10-25 核心体验与图片复刻

- 新增 compact/modern，两模板中英文四次真实构建均单页、正文匹配，最终PNG逐页查看；来自真实PDF的缩略图已登记。研究来源及许可证见 TEMPLATE-RESEARCH-20261025.md。
- 修复命令行导入后相对头像丢失、头像特殊文件名影响TeX、相同内容编译覆盖previous备份。五模板在class前加载fix-cm，修复默认10.5pt带头像触发数学字体替代导致严格验证失败。
- 全量64项Python测试通过（含五模板PDF头像真实构建），19项前端测试通过；生产前端包已重建。最后增加双栏仅一章节时按单栏排版，避免标题与正文跨栏分离，并单独重跑模板测试和实际单页构建。
- 外部普通Chrome（系统默认，jian profile）实测：从不闭合粗体的保存草稿进入原文修复框，修复后恢复可视化编辑；五模板选择器可见，切换modern后正文保留；服务重启/刷新恢复文字、10.5pt及模板；真实PDF下载后读取确认1页、中文姓名及数字123存在。效果图在本地 output/editor-20261025/browser-modern.png。
- 独立agent只读取 example-zh.png，不读取同名PDF/TeX/Markdown，完成转录、测量、两轮手写TeX重建。最终753个规范化字符匹配、1页、无字体/溢出/越界警告，原图与两轮PNG实际比较。证据 output/forward-image-20261025/。此样例使用逐行坐标，增删文字不自动重排；skill已补充优先流式宏与披露编辑限制的要求。
- 带头像modern最终默认10.5pt的editor snapshot链验证通过，85字符匹配、无字体警告；最终PNG已检查。双栏短内容最终PNG也已查看，标题与正文同栏。
- 上述为本地macOS验证；本轮未推送、未发布、未执行远端三平台CI。未验证任意复杂扫描件、复杂多栏OCR或商业ATS。图片复刻由agent执行，网页导入仍只接受Markdown；自定义TeX不等于可导入可视化编辑器。

## v0.6.0 — 20 套模板

- 20 套内置模板，包括 8 套金融量化主题；英文衬线使用附带许可证的 TeX Gyre Termes 2.004。研究与原创实现边界见 TEMPLATE-RESEARCH-20261025.md。
- 本地 20 × 中文/英文/局部样式/量化内容共 80 份真实 PDF 全部通过正文、字体、溢出、边界检查；全部 1 页。结果与 PDF SHA-256 见 examples/templates/validation-v0.6.0.json，量化图册见 gallery-v0.6.0.pdf。
- 中文、量化、局部样式共 60 页逐套视觉复核，缩略图均由实际 PDF 渲染。修复部分模板长英文要点的溢出，同时同步网页列表对齐方式。
- Python 64 项（含 20 套头像真实编译）、前端 21 项测试通过，skill 校验通过。外部普通 Chrome 实测 20 套模板列表、经典切换量化研究、正文保留、衬线字体双侧预览、单页 PDF 下载和刷新恢复；扩展点击超时后，通过同一 Chrome 原生界面完成操作。效果图 output/editor-release-v060/browser-quant.png。全部模板选择、持久化与编译绑定另由自动化测试覆盖。
- 发布时的三平台 CI 状态以对应提交的 GitHub Actions 和 Release 说明为准。

## v0.7.0 — 纯 Rust 核心引擎、声明式模板与 Skill 规范化

验证日期：2026-12-27。本地环境：macOS ARM64、Rust 1.99.1（MSRV 1.92）、Tectonic 0.17.0、Node 22、Python 3.13（仅标准库）。

- **纯 Rust 核心与零 `.venv`**：发布编译产物 `target/release/latex-resume`（stripped）约 8.7 MB；通过 `cargo metadata` 核对全部依赖均为宽松开源许可（MIT / Apache-2.0 / BSD / ISC / Zlib / Unicode-3.0 / CDLA-Permissive-2.0），彻底移除 Python `.venv` 与 AGPL-3.0 `PyMuPDF`。
- **纯 Rust 字体实例化**：`latex-resume setup` 在本机由 `NotoSansSC-Variable.ttf` 生成静态 Regular / Bold（400 / 700）并完成 GPOS PairPos/SinglePos 变体字距实例化、精确 `hmtx.lsb` 与 7 处标点独立 GID 克隆（CPU 约 0.8 s）。
- **自动化测试**：
  - `cargo clippy --all-targets -- -D warnings`：0 警告、0 错误。
  - `cargo test --release`：11/11 通过（涵盖 Markdown 解析/转义/校验、20 套模板同步、SVG 安全校验与 `svg2pdf` 矢量转换、PDF 验证与越界检查、超时进程组清理、字体标点独立 GID、本地 HTTP 编辑器安全边界、`init` 脚手架）。
  - `python3 -m unittest discover -s tests -v`：5/5 零外部依赖标准库兼容转发层测试通过。
  - `npm ci && npm run build && npm test`：22/22 前端与纸张布局测试通过，预构建包与源码完全一致。
- **全量模板与样例验证**：
  - 20 套模板 × 5 套公开样例（`zh`、`en`、`styles`、`quant`、`quant-zh`）共 100 份真实 PDF 全部通过全文逐字比对、单页、字形边界、TeX 日志无告警与 0 嵌入式位图检查（记录见 `examples/templates/validation-v0.7.0.json`），40 张缩略图均由实际 PDF 渲染更新。
  - `example-logos.md` 真实编译与纯 Rust `svg2pdf` 矢量嵌入验证通过（164/164 字符、0 嵌入式位图），US Letter（`--paper letter`）烟测通过。
  - `scripts/validate-image-reconstruction.py` 的 `original`（789/789）与 `edited`（965/965）两份图片复刻样例均 0 告警、0 越界、0 嵌入式位图通过。
  - 本地 `latex-resume preview` 实测 `GET /api/session`、`POST /api/build`、`GET /builds/.../resume.pdf`、`GET /builds/.../previews.zip` 全链路返回 200 且 PDF / ZIP 校验通过。
- **视觉复核**：人工检查了刷新后的公开交付图（`examples/example-{zh,en,logos}.png`）、`minimal` / `two-column` 中英文整页渲染、带头像与 `band`/`double` 节标题样式及新版缩略图，均无截断、重叠或字距异常。
- **范围说明**：以上为本机 macOS ARM64 实测结果；Ubuntu / macOS / Windows 三平台 GitHub Actions 结果以对应 PR / 提交的云端运行记录为准。

## v0.8.0 — Tauri v2 跨平台桌面工作台、本地简历与资料库

验证日期：2026-12-27。本地环境：macOS ARM64、Rust 1.99.1（Workspace MSRV 1.92 / Desktop MSRV 1.94）、Node 22、Tauri CLI 2.x。

- **Workspace 与本地简历库回归**：
  - `cargo clippy --workspace --all-targets -- -D warnings`：0 警告、0 错误。
  - `cargo test --workspace --locked`：13/13 通过（11 项核心/模板/字体/预览测试 + 2 项简历库 CRUD/快照去重/Diff/安全回滚/ZIP 导出/非激活删除保活/资料中心 PDF 预览与恶意输入拒绝集成测试）。
  - 根目录 `cargo build --release` 保持零 GUI 依赖，继续产出独立无头 CLI 二进制。
- **Tauri v2 桌面端与现代化三栏前端**：
  - `cd apps/desktop && npm test`：6/6 通过（`markdownBridge` 语义往返/安全拦截/布局度量 + `shortcuts` 快捷键分类/IME 组合忽略/标签去重/快切排序）。
  - `cd apps/desktop && npm run build`（`tsc --noEmit && vite build`）：0 类型错误、0 chunk 体积告警（通过 `manualChunks` 拆分后主入口为 63.0 kB / gzip 20.1 kB）。
  - `cd apps/desktop/src-tauri && cargo clippy --all-targets -- -D warnings && cargo test --locked`：0 警告，路径沙箱单测 `preview_path_sandbox_rejects_outside_roots` 通过。
  - 本地 macOS ARM64 原生打包（`CI=true npx tauri build --bundles app,dmg`）：成功生成 `LaTeX Resume Studio.app`（**18.26 MiB**）与 `LaTeX Resume Studio_0.8.0_aarch64.dmg`（**8.39 MiB**），核对 `Contents/Resources/skills/latex-resume/` 完整包含 `SKILL.md`、20 套模板、43 枚图标与衬线字体。
  - 依赖许可核查：桌面端全部 116 个 npm 包均为宽松许可（MIT / Apache-2.0 / BSD / ISC / CC-BY-4.0），0 漏洞。
- **三平台桌面安装包云端 CI（`.github/workflows/desktop.yml`）**：
  - GitHub Actions 实测（PR #22 run `52109991213`、PR #24 run `52112949518`）全部三平台通过：
    - `ubuntu-latest`（Linux x64）：生成 `.deb` 安装包（约 8.5 MiB）。
    - `macos-latest`（macOS ARM64）：生成 `.dmg`（约 8.4 MiB）与 `.app.zip`。
    - `windows-latest`（Windows x64）：生成 NSIS `LaTeX-Resume-Studio_0.8.0_x64-setup.exe`（5.86 MiB）与 WiX `LaTeX-Resume-Studio_0.8.0_x64_en-US.msi`（8.10 MiB）。
  - 全部产物名已将空格规范为 `-` 并生成统一两空格 LF 格式 `SHA256SUMS`。
- **范围说明**：本机未实机安装运行 Windows/Linux 图形桌面窗口（其编译、测试与安装包生成由 GitHub Actions `windows-latest` / `ubuntu-latest` 验证），三端 Release 安装包状态以 `v0.8.0` Tag 触发的最终云端构建产物为准（已验证于 CI run `52117049169` 上传 5 份安装包与 `SHA256SUMS-desktop.txt`）。

## v0.9.0 — 离线 ATS 匹配、旧简历导入、整库校验备份、证据审计与多岗位协同

验证日期：2026-12-27。本地环境：macOS ARM64、Rust 1.99.1（Workspace MSRV 1.92 / Desktop MSRV 1.94）、Node 22。

- **纯 Rust 核心与 CLI 回归（`crates/core` + `crates/cli`）**：
  - `cargo clippy --workspace --all-targets -- -D warnings`：0 警告、0 错误。
  - `cargo test --workspace --locked`：**24/24 全部通过**，覆盖：
    - 核心编译/模板/字体/预览测试（11 项）；
    - 双语 ATS 关键词匹配、技术别名归一化与量化指标计数测试（3 项）；
    - Markdown / PDF / 旧工作区导入与头像路径穿越防护测试（3 项）；
    - 本地简历库 CRUD、快照防碰撞、跨简历 Diff（含自比对拦截）与岗位定制克隆测试（3 项）；
    - SHA-256 校验整库 ZIP 备份/恢复、防 Zip-Slip 与未登记文件拦截测试（2 项）；
    - 证据台账数字交叉核验与 ASCII 词边界占位符审计测试（2 项）。
- **桌面端与前端回归（`apps/desktop` + 根目录浏览器编辑器）**：
  - `cd apps/desktop && npm test`：**9/9 通过**（`markdownBridge` 3 项、`shortcuts` 3 项、`docsHub` 筛选/双向关联/分段引用 3 项）。
  - `cd apps/desktop && npm run build`（`tsc --noEmit && vite build`）：0 类型错误、0 chunk 体积告警。
  - `cd apps/desktop/src-tauri && cargo clippy --all-targets -- -D warnings && cargo test --locked`：0 警告、2/2 通过（含偏好校验/防抖夹紧与路径沙箱）。
  - 根目录 `npm run build && npm test`（22/22）与 `python3 -m unittest discover -s tests -v`（5/5）全部通过，预构建编辑器包无漂移。
- **三平台持续集成（GitHub Actions）**：
  - 全部 v0.9 特性 PR（#32、#33、#34、#35、#36、#42、#43、#44、#45）均已在 `ubuntu-latest`、`macos-latest`、`windows-latest` 双流水线（`verify.yml` + `desktop.yml`）全绿合入 `main`。
- **范围说明**：本机未实机启动 Windows / Linux 图形桌面窗口，三平台最终 `v0.9.0` 安装包构建与 SHA-256 校验清单已由 `v0.9.0` Tag 触发的云端 `desktop.yml`（run `52148305254`）验证并上传至 GitHub Release。

## v1.0.0 — 生产级稳定版：多格式导出、隐私脱敏、交互式证据审计与整库健康体检

验证日期：2026-12-28。本地环境：macOS ARM64、Rust 1.99.1（Workspace MSRV 1.92 / Desktop MSRV 1.94）、Node 22。

- **纯 Rust 核心与 CLI 回归（`crates/core` + `crates/cli`）**：
  - `cargo clippy --workspace --all-targets -- -D warnings`：0 警告、0 错误。
  - `cargo test --workspace --locked`：**30/30 全部通过**，在 v0.9 24 项测试基础上新增：
    - ATS 纯文本与自包含 HTML5 导出、XSS 转义、非法协议拦截、转义括号 URL 与语言探测测试（3 项）；
    - 离线隐私脱敏（邮箱/中英文手机号/头像/姓名/自定义敏感词、零 PII 回显、脱敏结果通过 `lint_markdown` 合法性校验）测试（2 项）；
    - 整库批量健康体检（文档篡改 SHA-256 校验、悬挂引用、`delete_resume` 自动清理、非法纸张与缺失头像检测）测试（1 项）。
  - Rust 依赖升级验证：`roxmltree 0.21.3`、`sha2 0.11.3`、`similar 3.3.0`、`getrandom 0.4.4` 已同步更新根目录与 `apps/desktop/src-tauri` 双 `Cargo.lock`，全部锁定构建通过。
- **桌面端与前端回归（`apps/desktop` + 根目录浏览器编辑器）**：
  - `cd apps/desktop && npm test`：**14/14 通过**（`markdownBridge` 3 项、`shortcuts` 3 项、`docsHub` 3 项、`evidenceHelpers` 去重与行偏移定位 3 项、`workspaceUi` 分栏边界与三平台路径脱敏 2 项）。
  - `cd apps/desktop && npm run build`（`tsc --noEmit && vite build`）：0 类型错误、0 chunk 体积告警。
  - `cd apps/desktop/src-tauri && cargo clippy --all-targets -- -D warnings && cargo test --locked`：0 警告、**3/3 通过**（含 `write_export_atomic` 原子写入与跨平台覆盖测试）。
  - 根目录 `npm run build && npm test`（22/22）与 `python3 -m unittest discover -s tests -v`（5/5）全部通过，预构建编辑器包零漂移。
- **三平台 Node 24 CI（GitHub Actions）**：
  - 全部 v1.0 特性 PR（#61、#73、#74、#75、#76、#77、#78）均在升级至 Node 24 动作的 `ubuntu-latest`、`macos-latest`、`windows-latest` 双流水线（`verify.yml` + `desktop.yml`）全绿合入 `main`。
- **范围说明**：本机未实机启动 Windows / Linux 图形桌面窗口，三平台最终 `v1.0.0` 原生安装包与 `SHA256SUMS-desktop.txt` 由 `v1.0.0` Tag 触发的云端 `desktop.yml` 发布流水线生成并上传至 GitHub Release。

