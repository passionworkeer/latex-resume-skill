# 源文件与命令

## 默认 Markdown 子集

这是一种有意简化的受限输入格式，不是通用 Markdown 转换器。示例见 `assets/templates/example-zh.md`、`example-en.md`、`example-quant-zh.md`、`example-quant.md`、`example-logos.md` 和 `example-styles.md`。

```markdown
# 示例姓名
![avatar:photo.jpg]
后端开发 | example@example.com | [作品集](https://example.com)

## 教育经历
### ![logo:bupt] 示例大学 | 软件工程本科 | 2021.09 - 2025.06
相关课程与已核实的教育信息。

## 工作经历
### 示例科技 | 后端开发实习生 | 2024.06 - 2024.09
- **问题与贡献：** 根据本人实际参与内容填写，不照搬示例经历。
- **验证结果：** 有测量条件和来源时再写数字。
```

- 必须以唯一的 `# 姓名` 开始；节标题前的普通文本作为页眉联系方式。
- `## 节标题`；`### 机构或项目 | 职责或角色 | 日期` 恰好三列，用未转义的 ASCII `|` 分隔；字段中的字面竖线写 `\|`。
- `- 要点`；一行一个普通段落；空行用于源码可读性。
- 支持 `**加粗**`、`<size:12>选区文字</size>` 和 `[文字](https://example.com)` / `[邮箱](mailto:a@example.com)`。选区字号为 8–32 pt，步进 0.5，可与加粗互相嵌套，最多 16 层；字号标签必须闭合且非空。链接标签也可用加粗和字号，禁止嵌套链接。URL 中的字面括号写 `\(`、`\)`。
- 只把链接的可见标签计入正文对照；PDF 链接目标需另行检查。
- 头像预留语法：在 `# 姓名` 下方的页眉区域声明 `![avatar:photo.jpg]` 或 `![avatar](photo.png)`（支持 PNG / JPG / PDF，上限 15 MB），或通过命令行 `--avatar path/to/photo.jpg` 传入。提供头像时页眉自动切换为双栏对齐（左侧左对齐文字 + 右侧带细框 2.4×3.0 cm 形象照）；未提供时平滑退回模板默认对齐。头像不计入正文对照。
- 本地图标内联语法：`![logo:github]`（默认 10.5 pt）或 `![logo:bupt@20]`（指定 20 pt），尺寸为 8–48 pt，步进 0.5。图标为装饰元素，必须与文字名称同用，不计入正文对照。内置 28 个品牌与 15 所高校 SVG，可通过 `latex-resume add-logo --file mylogo.svg --id mycorp` 安装自定义 SVG 到 `assets/logos/custom/`。详见 [logos.md](logos.md)。
- 不支持一般 Markdown 图片（如 `![描述](URL)`）、HTML、表格、代码、嵌套列表或原始 TeX。解析器遇到不支持语法会精准报出行号，绝不静默丢弃。
- ASCII 标点可用反斜杠转义为字面文字（`\*`、`\[`、`\]`、`\\`、`\<`、`\>`、`\|`、`\#` 等）；所有文本字符都会经过 LaTeX 安全转义，绝不执行输入中的 TeX 命令。

内容权威源是 Markdown；样式权威源是 `assets/templates/registry.json`（同步生成 `assets/templates/*.tex`）。构建产物 `output/.../resume.tex` 可用于检查、独立重编译或作为自定义模板起点。

## 静态预检（Lint）与工作区初始化

在调用 TeX 编译之前，推荐先用纯 Rust 预检脚本检查语法、图标 ID、示例占位符与字符密度：

```sh
./target/release/latex-resume init --dir private/my-resume --lang zh --template classic --paper a4
./target/release/latex-resume lint --source private/my-resume/resume.md --template classic
```

## 构建命令

```sh
./target/release/latex-resume build \
  --source private/resume.md \
  --output output/resume \
  --template classic \
  --paper a4 \
  --font-size 10.5 \
  --pages 1
```

主要参数：

- `--template <id>`：选择全部 20 套注册模板之一（见 [templates.md](templates.md)），默认 `classic`。
- `--paper a4|letter`：纸张尺寸，默认 `a4`（210×297 mm）；北美/国际岗位可选 `letter`（8.5×11 in）。
- `--font-size N`：全局正文字号，8–18 pt，步进 0.5，默认 `10.5`。
- `--pages N`：期望页数，默认 `1`；页数不符直接校验失败，不静默删内容或缩字。
- `--avatar PATH`：命令行传入头像路径（支持 PNG / JPG / PDF）。
- `--engine auto|tectonic|xelatex`：优先本地 `.tools/bin/tectonic`，其次 `PATH`；自动模式优先 Tectonic。
- `--only-cached`：离线复用本地 Tectonic 缓存资源。
- `--dpi N`：预览 PNG 分辨率，默认 `120`。
- `--bundle URL_OR_PATH`：Tectonic 资源包地址或本地路径，默认 `https://data1b.fullyjustified.net/tlextras-2022.0r0.tar`。

兼容入口：`python3 skills/latex-resume/scripts/build.py ...` 保留为无外部依赖的 Python 标准库转发脚本，直接调用上述纯 Rust 内核。

输出目录独立包含 `resume.pdf`、`resume.tex`、`fonts/`、`TEMPLATE-LICENSE.txt`、`expected-text.txt`、`resume.log`、`build.log`、`verification.json`、`verification.extracted.txt` 与 `preview-*.png`（含图标时附带 `logos/` 矢量 PDF、SVG 与来源许可）。

## 独立自定义模板验证

复刻图片/PDF 模板时手写独立 `main.tex` 与独立整理 `expected-text.txt`，并用纯 Rust 验证器检查：

```sh
.tools/bin/tectonic --untrusted --keep-logs main.tex
./target/release/latex-resume verify \
  --pdf main.pdf --expected expected-text.txt \
  --log main.log --pages 1 --forbid-raster-images \
  --report verification.json --render preview
```

未传 `--log` 或日志为空时验证不会通过；边界检查覆盖纸张四边但无法替代视觉审阅，**始终逐页查看生成的 PNG**。
