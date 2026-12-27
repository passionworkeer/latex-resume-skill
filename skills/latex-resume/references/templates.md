# 可切换 LaTeX 模板（20 套）

全部 20 套模板由单一声明式配置 `assets/templates/registry.json` 定义，并接收同一套受限 Markdown 格式。切换模板只改变版式、字体、边距、色彩层级与栏目结构，**不会重写经历、移动文字或翻译内容**。

所有模板均已升级支持：

- **三级色彩层级**：深色强调（`stronggray`）、正文深灰（`bodygray`）、日期与分隔线弱化灰（`mutedgray`）与链接色（`linkblue`）。
- **中英文微距优化**：`\CJKsetecglue{\hskip 0.14em plus 0.06em minus 0.04em}` 改善中英混排视觉节奏，不向 PDF 文本流注入多余空格。
- **纸张规格切换**：默认 A4（`--paper a4`），支持国际/北美岗位常用的 US Letter（`--paper letter`）。
- **标准 PDF 元数据与无边框链接**：自动写入 `pdftitle` / `pdfauthor` 并消除默认红框。
- **自适应头像栏**：在 `# 姓名` 下方声明 `![avatar:photo.jpg]` 时切换为双栏页眉（左侧左对齐文字 + 右侧细框证件照）；省略时回退至模板默认页眉对齐。

## 岗位选型速查

| 目标岗位 / 场景 | 优先推荐模板 | 建议纸张 | 原因 |
| --- | --- | --- | --- |
| 国内互联网 / 后端 / 全栈研发 | `classic`、`modern`、`engineering` | A4 | 单栏信息密度高，技术栈与量化成果一目了然 |
| 资深工程师 / 经历较长需严控单页 | `compact`、`classic` | A4 / Letter | 窄边距、紧凑行距，利于单页容纳与 ATS 文本提取 |
| 应届生 / 校招 / 暑期实习 | `graduate`、`minimal` | A4 | 学院蓝浅底分节或舒展留白，突出教育背景与项目 |
| 投资银行 (IBD) / 私募 (PE/VC) / 资管 | `investment-banking`、`private-equity`、`asset-management` | Letter / A4 | TeX Gyre Termes 英文衬线 + 经典细线/双线，符合买方/卖方审美 |
| 量化研究 (QR) / 量化开发 (QD) / 交易 (QT) | `quant-research`、`quant-developer`、`trading` | Letter / A4 | 藏蓝/深海蓝层级，同排或竖线结构清晰区分研究与系统工程 |
| AI / ML 研究工程师 / 学术申请 (PhD / MS) | `research-engineer`、`academic` | A4 / Letter | 宽留白与清晰层级，便于呈现论文、开源与实验指标 |
| 咨询顾问 / 管理总监 (VP / Director) | `consulting`、`executive` | Letter / A4 | 稳重大标题与清晰分割，强调业务范围与组织影响力 |
| 前端 / 设计工程 / 多模块并列展示 | `two-column`、`editorial` | A4 | 平衡双栏或暖褐编辑风，结构分明（双栏需留意部分老旧 ATS 解析顺序） |

## 全部 20 套模板清单

| ID | 名称 | 分类 | 字体与排版特征 | 适用方向 |
| --- | --- | --- | --- | --- |
| `classic` | 经典单栏 | 通用 / 工程 | 无衬线 · 居中页眉 · 细线栏目 · 同排经历 | 软件工程、后端/全栈、通用中文简历 |
| `minimal` | 简洁单栏 | 通用 / 工程 | 无衬线 · 居中页眉 · 细线栏目 · 两行经历 | 互联网研发、产品经理、国际英文简历 |
| `two-column` | 彩色双栏 | 通用 / 工程 | 无衬线 · 居中页眉 · 深蓝双栏 · 三行经历 | 全栈/前端、设计工程、多模块展示 |
| `compact` | 紧凑单栏 | 通用 / 工程 | 无衬线 · 居中页眉 · 无横线栏目 · 两行经历 | 资深工程履历、高密度单页、ATS 文本提取 |
| `modern` | 现代左对齐 | 通用 / 工程 | 无衬线 · 左对齐页眉 · 竖条浅底栏目 · 两行经历 | 科技/AI 公司、产品与设计工程 |
| `investment-banking` | 投行经典 | 金融 / 量化 | 衬线英文/中文黑体 · 居中页眉 · 细线栏目 · 两行经历 | 投资银行 (IBD)、企业融资、并购顾问 |
| `quant-research` | 量化研究 | 金融 / 量化 | 衬线英文/中文黑体 · 左对齐页眉 · 双线栏目 · 同排经历 | 量化研究员 (QR)、算法研究、衍生品定价 |
| `quant-developer` | 量化开发 | 金融 / 量化 | 无衬线 · 左对齐页眉 · 竖线栏目 · 两行经历 | 量化开发 (QD)、低延迟 C++/Rust 系统 |
| `asset-management` | 资产管理 | 金融 / 量化 | 衬线英文/中文黑体 · 居中页眉 · 纯文字栏目 · 分隔线经历 | 资产管理、买方基金、组合管理 |
| `risk-analytics` | 风险分析 | 金融 / 量化 | 无衬线 · 左对齐页眉 · 细线栏目 · 同排经历 | 风控建模、数据分析、风险管理 |
| `trading` | 交易策略 | 金融 / 量化 | 无衬线 · 右对齐页眉 · 双线栏目 · 两行经历 | 量化交易员 (QT)、高频/做市策略 |
| `equity-research` | 证券研究 | 金融 / 量化 | 衬线英文/中文黑体 · 左对齐页眉 · 浅底栏目 · 两行经历 | 卖方行研、宏观策略、基本面分析 |
| `private-equity` | 私募投资 | 金融 / 量化 | 衬线英文/中文黑体 · 居中页眉 · 双线栏目 · 两行经历 | PE/VC 投资、战投并购、财务顾问 |
| `academic` | 学术履历 | 学术 / 研究 | 衬线英文/中文黑体 · 左对齐页眉 · 纯文字栏目 · 两行经历 | 硕博申请、高校教职、科研院所 CV |
| `research-engineer` | 研究工程 | 学术 / 研究 | 无衬线 · 左对齐页眉 · 竖线栏目 · 同排经历 | AI/ML 研究工程、大模型训练与推理 |
| `graduate` | 应届毕业生 | 通用 / 工程 | 无衬线 · 居中页眉 · 浅底栏目 · 两行经历 | 校招/暑期实习、应届本硕 |
| `executive` | 资深管理 | 通用 / 工程 | 衬线英文/中文黑体 · 左对齐页眉 · 细线栏目 · 分隔线经历 | 技术总监/VP、架构负责人、管理岗 |
| `consulting` | 咨询顾问 | 通用 / 工程 | 无衬线 · 居中页眉 · 双线栏目 · 同排经历 | 管理/战略咨询、商业分析 (BA) |
| `engineering` | 工程技术 | 通用 / 工程 | 无衬线 · 左对齐页眉 · 纯文字栏目 · 同排经历 | 系统/基础设施研发、开源维护者 |
| `editorial` | 编辑出版 | 通用 / 工程 | 衬线英文/中文黑体 · 右对齐页眉 · 竖线栏目 · 两行经历 | 内容策略/编辑、技术文档、创意管理 |

## 命令行与编辑器使用

查看可用模板（支持 `--category finance|academic|general` 与 `--json`）：

```sh
./target/release/latex-resume templates
./target/release/latex-resume templates --category finance --json
```

指定模板与纸张构建：

```sh
./target/release/latex-resume build \
  --source private/resume.md --output output/resume-qr \
  --template quant-research --paper a4 --font-size 10.5 --pages 1
```

在可视化编辑器中点击顶部「切换模板」，可按「全部模板 / 金融量化 / 学术研究 / 通用工程」筛选，并在「中文 / English」真实样例缩略图间切换。

## 新增或修改模板

1. 核对来源与许可证；不引入商业字体或未授权上游类文件。
2. 在 `skills/latex-resume/assets/templates/registry.json` 中新增或编辑声明式模板配置。
3. 运行 `./target/release/latex-resume sync-templates` 重新生成所有 `.tex` 文件。
4. 运行 `cargo test` 及 `python3 scripts/validate-template-collection.py <template-id>`，验证中英文与样式样例均为单页、全文匹配、零告警，并逐页目视检查渲染 PNG 与更新缩略图。

模板来源、固定提交与完整许可位于 `assets/templates/THIRD_PARTY_NOTICES.md`、`docs/TEMPLATE-RESEARCH-20261025.md` 及 `assets/serif-fonts/`。
