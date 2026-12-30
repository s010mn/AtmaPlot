# 机理图的 TikZ 源码和导出文件能证明什么

[TikZ 源码、编译日志与矢量导出各能证明哪些机理图事实？](https://github.com/s010mn/AtmaPlot/issues/15)

本次调研以 [AtmaPlot 6a093f6](https://github.com/s010mn/AtmaPlot/tree/6a093f6a4398965ce2c8855564ddb9596258a573) 的未修改输出为准。源码记录绘图指令，编译结果记录工具是否接受它。图中物理量与模型是否相符，还要对照原始输入和假设。

## 从公开示例追到 TeX

- [坐标和半轴](../src/mechanism.rs#L136-L159)。[模板](../src/mechanism.rs#L59-L74) 将横纵基向量都设为 1.4 mm，向右、向上为正。坐标和半轴保留四位小数。[TikZ 坐标变换](https://tikz.dev/tikz-transformations)与[椭圆语法](https://tikz.dev/tikz-paths)规定，无单位的 `ellipse (rx and ry)` 按两轴基向量取半径，[上游实现](https://github.com/pgf-tikz/pgf/blob/master/tex/generic/pgf/frontendlayer/tikz/tikz.code.tex#L3372-L3408)调用 `\pgfpointxy`。[示例右图](../examples/mechanism.json#L10-L12)同心椭圆的横半轴由 10 变为 5，纵半轴均为 23。纸面全宽按中心线算为 28 mm 和 14 mm。这个比例只描述示意图。
- [折线与箭头](../src/mechanism.rs#L161-L195)。点按输入次序以 `--` 连接。`none`、`end`、`both` 分别省略箭头、写 `->`、写 `<->`。`>=Latex` 指定[箭头形状](https://tikz.dev/tikz-arrows)。[示例](../examples/mechanism.json#L13-L22)中间一对箭头分别从 x=51 指向 61.5、从 x=95 指向 84.5，均朝内。路径没有定义压应力的大小、符号约定或单位。
- [文字和位置](../src/mechanism.rs#L97-L114)。生成器[转义纯文本](../src/mechanism.rs#L223-L246)，把选中的坐标写入 `\node at`。默认[节点锚点](https://tikz.dev/tikz-shapes)在中心。可对照[位置测试](../tests/cli.rs#L100-L109)区分左图“缝宽”的候选位置与最终位置。

## 三种边界

[标注估算框](../src/mechanism.rs#L201-L221)按字符类别估宽，按一个 em 估高，四周各加 0.55 个画布单位。TikZ 实际用 10.5 pt 字号、零内边距，字体随可用性回退。字形墨迹可能比估框更宽或更窄。[评分器](../lisp/policy.lisp#L98-L112)检查越界、框间重叠和线段穿框。椭圆仅以 96 条弦参与评分，填充、线宽和箭头外缘都未建模。机理图也不计线与线之间的交叉。

[模板](../src/mechanism.rs#L59-L74)用 `\useasboundingbox` 预留 100 × 70 的画布，名义纸面为 140 mm × 98 mm。`pgfinterruptboundingbox` 结束时[恢复原框](https://tikz.dev/base-scopes)。[设置边界框](https://tikz.dev/tikz-actions)本身不裁剪。即使路径中心线贴边合法，描边也可能伸出页面，越界部分在成品中可能不可见。

## 每一步的证据

| 阶段 | 当前程序做什么 | 还需单独核对什么 |
| --- | --- | --- |
| [仅写源文件](../src/output.rs#L137-L188) | `--source-only` 写 `figure.tex` 和 `report.json`，跳过编译。报告有候选索引和冲突数。 | 对照原输入核对文字、半轴、点序及箭头。手改 TeX 后原报告不能证明修改后的布局。 |
| [XeLaTeX](../src/output.rs#L79-L105) | 检查[进程退出状态](../src/output.rs#L12-L26)，并拒绝日志含 `Missing character:` 的结果。`figure.log` 留在临时构建目录，未随成品交付。 | 成功只说明通过这些检查。要确认字体、替代字形和其他警告，需保留当次日志并核查成品。 |
| [PDF 和 SVG](../src/output.rs#L93-L105) | 从 PDF 用 `pdftocairo` 生成 SVG 和 600 dpi PNG，最终仅检查[文件非空](../src/output.rs#L179-L185)。 | PDF 可查[页面框](https://pymupdf.readthedocs.io/en/latest/classes/page/index.html)、绘制路径与字形。SVG 需解析[视口和变换](https://www.w3.org/TR/SVG2/coords.html)、[复用对象](https://www.w3.org/TR/SVG2/struct.html#UseElement)及裁剪。路径化的字形无法靠搜索文字核实。 |

## 示例实测

用 `cargo run --locked -- render examples/mechanism.json -o out/full` 渲染，再以 `--source-only` 输出到另一目录。两份 TeX 逐字节一致。仅写源码时目录中只有 TeX 与报告。完整渲染选中索引 1，冲突数为 0，左图“缝宽”在 `(27,39)`。

本次用 `pdfinfo -box` 读到 PDF 页面框为 396.85 × 277.79 pt。用 PyMuPDF 的 `get_drawings()` 取三个椭圆的路径框宽度，按每英寸 72 点换算，依次约为 28、28、14 mm。`get_text()` 能提取“法向压应力”。解析 SVG 得到 `viewBox="0 0 396.85 277.79"`，字形由 `<use>` 引用路径，没有 `<text>`。这些结果只覆盖本次示例，未做独立视觉验收。

两种矢量文件共用同一份 PDF。即使外观一致，也要在目标刊印尺寸独立看图，核对箭尖是否清楚、虚实轮廓是否可辨、标注是否遮线或被裁。要把宽度减半解释为真实变形，仍需独立的载荷、材料关系与测量或计算结果。
