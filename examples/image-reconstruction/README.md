# 图片 → 可编辑 LaTeX：已验收样例

输入为虚构英文单栏简历 PNG。只按图片转录和测量，没有读取配套 Markdown、TeX 或 PDF。`main.tex` 为手写版式，`content.tex` 为可编辑正文，`expected-text.txt` 来自独立转录。

- [原图](reference/original.png) · [复刻 PDF](result/resume.pdf) · [复刻 PNG](result/resume.png)
- [长文本编辑测试 PDF](edit-test/main.pdf) · [验收与差异记录](reconstruction-notes.md)
- PDF 使用真正文字，未嵌入原图；分隔线位置最大偏差 5 px（约 1.06 mm），不代表像素级完全一致。
- Portfolio 的目标地址无法从图片获知，使用 example.com 占位。

## 重编译

在仓库根目录执行（无需 Python `.venv` 或 `PyMuPDF`）：

```sh
cargo build --release
./target/release/latex-resume setup
python3 scripts/validate-image-reconstruction.py
```

脚本复制源码和已安装字体到全新的 `output/image-reconstruction-validation/`，分别编译原版与长文本编辑版，调用纯 Rust `latex-resume verify --forbid-raster-images` 检查文字、页数、日志、越界和 PDF 中是否存在栅格图片。可通过 `--output` 指定另一个全新目录。检查失败返回非零退出码，不覆盖旧构建。

字体由项目 `latex-resume setup`（或兼容脚本 `setup.py`）按固定来源下载，不重复提交到 Git；许可证见 `licenses/NotoSansSC-OFL.txt`。发布附件 `image-reconstruction-example-v0.6.2.zip` 提供包含字体、独立重编译脚本的完整项目，无需本仓库源码。

修改内容请编辑 `content.tex`；修改样式请编辑 `main.tex` 的宏。同步更新独立的期望文本，再重新验证。网页编辑器不支持任意自定义 TeX 或图片自动导入。本样例覆盖清晰单栏 PNG，不代表复杂双栏或低清扫描已验证。
