# AtmaPlot

**给科研图选择布局，把源文件交给最适合编辑它的工具。**

AtmaPlot 用 Rust 读取数据并生成候选图，Common Lisp 检查遮挡、交叉和重合。选定布局后，线图交给 OriginPro，机理图写成 TikZ，流程图写成 draw.io。只有线图需要 Origin。三种图都能导出 PDF、SVG 和 PNG。

[AtmaPlot 科研绘图启发式学习实验决策地图](https://github.com/s010mn/AtmaPlot/issues/1) · [五组实验与议题对照](docs/wayfinder.md) · [领域术语](CONTEXT.md)

| [定量线图](examples/line.json) | [机理图](examples/mechanism.json) | [流程图](examples/flow.json) |
|:--:|:--:|:--:|
| ![两条归一化开度曲线](docs/gallery/line.png) | ![同一截面受压前后的轮廓和尺寸](docs/gallery/mechanism.png) | ![压力记录的分支处理与检验](docs/gallery/flow.png) |
| `figure.opju` · 工作表、曲线、图例 | `figure.tex` · 轮廓、箭头、标注 | `figure.drawio` · 节点、可连接的边 |

示例使用合成数据和示意几何。机理图放大了横向开度，不能据此量取实际缝宽或推算材料响应。预览由各引擎导出的 PDF 生成。

## 先试一次排版

安装支持 Rust 2024 的稳定版 Rust 和 [SBCL](https://www.sbcl.org/)。让命令行能找到 `sbcl`，也可用环境变量 `ATMAPLOT_SBCL` 指定可执行文件。无需 Quicklisp、模型服务或独立 Python 环境。

在仓库根目录运行以下命令。

```text
cargo build --release --locked
cargo run --release --locked -- plan examples/rising.json
cargo run --release --locked -- replay examples/replay.json
```

上升曲线经过右上角。候选 0 的图例压住曲线，候选 1 把图例移到左上角。[加一条水平参考线](examples/horizontal.json)后，两处都被占用，图例移到右下角。查看 `choice` 和 `conflicts` 可以核对选择。运行 `replay` 会检查[回放清单](examples/replay.json)，任一案例违反预期就以非零状态退出。

## 生成源文件

只写流程图和机理图源文件时，前面的两项依赖就够了。

```text
cargo run --release --locked -- render examples/flow.json --source-only -o out/flow-source
cargo run --release --locked -- render examples/mechanism.json --source-only -o out/mechanism-source
```

用 draw.io 打开 `out/flow-source/figure.drawio`，拖动节点后连线端点仍附着在框上。用文本编辑器打开 `out/mechanism-source/figure.tex`，可以直接改尺寸、线型或标注。

## 连同预览一起出图

只安装所需图类的依赖。完整导出已在 Windows 上验证。

| 图类 | 完整导出所需工具 |
|---|---|
| 线图 | Windows、已授权并完成初次启动的 OriginPro，以及 [OriginPilot 0.6.1](https://github.com/s010mn/OriginPilot/releases/tag/v0.6.1)。将 `originpilot.exe` 放在 PATH 中，或用 `ATMAPLOT_ORIGINPILOT` 指定路径。实测 OriginPro 2027。 |
| 机理图 | XeLaTeX、standalone、xeCJK、TikZ、Poppler 的 `pdftocairo`。优先使用宋体和 Times New Roman，缺失时回退到 Fandol 宋体与 TeX Gyre Termes。 |
| 流程图 | [draw.io Desktop](https://github.com/jgraph/drawio-desktop/releases)。自动查找 Windows 默认安装目录和 PATH 中的 `drawio`，也可设置 `ATMAPLOT_DRAWIO`。 |

```text
cargo run --release --locked -- render examples/line.json -o out/line
cargo run --release --locked -- render examples/mechanism.json -o out/mechanism
cargo run --release --locked -- render examples/flow.json -o out/flow
```

每次指定一个新目录。完整导出成功后，目录里有可编辑源文件、三种预览和 `report.json`。已有目录会保留。命令不会自动上传文件。原始数据可能进入 OPJU 和导出的矢量图，私有材料请保存在本地。

将 SVG 插入缺少原字体的文档时，可用 `--outline-text` 把文字转成路径。先把 Poppler 的 `pdftocairo` 加入 PATH。以下命令保留[五步流程](examples/chain.json)的可编辑节点，并从导出的 PDF 生成 `figure.svg`。

```text
cargo run --release --locked -- render examples/chain.json --outline-text -o out/chain
```

线图通过一个[固定的 Python 适配文件](bridge/origin.py)调用 OriginPilot 提供的 Origin 内置接口。程序会重开 OPJU，检查工作表各列、曲线数、数据集名称、轴标题和框内图例。出现 `LEGEND_UNCHECKED` 时，导出审计无法确定透明图例的边界。请在最终尺寸下检查文字和线样与数据的间距。

## 启发式学习

即使相邻采样点都在图例框外，连接它们的线段仍可能穿过文字。每次发现这类问题，维护者或编程代理都会保存最小用例，修改策略，重放旧例，再检查实际导出。排版时只运行已保存的策略，程序不会自行修改科研数据或训练模型。

[输入格式与限制](docs/inputs.md) · [策略与回归方法](docs/learning.md) · [Common Lisp 策略](lisp/policy.lisp)
