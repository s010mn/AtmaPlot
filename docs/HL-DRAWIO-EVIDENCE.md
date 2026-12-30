# draw.io 流程图的连接与改稿证据

[draw.io 的连接端点、折点与导出图各能证明哪些流程关系？](https://github.com/s010mn/AtmaPlot/issues/19)

核对原生关系要解析边的 `source` 和 `target`，再与输入的有序节点对逐一比对。端口和折点描述走线。改稿后能否保持连接，还要观察编辑器里的移动和重开结果。

## 从输入追到原生对象

范围限于 [AtmaPlot 6a093f6 的写入器](https://github.com/s010mn/AtmaPlot/blob/6a093f6a4398965ce2c8855564ddb9596258a573/src/drawio.rs#L88-L129)。它写出单页、未压缩的 `mxfile/diagram/mxGraphModel/root`。根对象为 `0`，默认图层为 `1`。节点和边的 `parent="1"` 只说明所属图层。

| 对象 | 写入内容 | 可以核对的事实 |
|---|---|---|
| 节点 | `mxCell vertex="1"`，`id="n{i}"`，`value` 存标签，`mxGeometry` 存矩形位置和大小 | [输入节点 ID 按数组顺序映射到从零开始的下标](https://github.com/s010mn/AtmaPlot/blob/6a093f6a4398965ce2c8855564ddb9596258a573/src/drawio.rs#L27-L69)。原 ID 未单独写入。标签可重名，重排输入后要重建映射。 |
| 有向边 | `mxCell edge="1"`，`id="e{i}"`，`source="n{a}"`，`target="n{b}"` | 两端引用同页对象。先查 ID 唯一、引用可解析且指向预期节点，再比对全部边的起点、终点和数量。仅有 `sourcePoint` 或 `targetPoint` 的一端可落在框边却没有绑定。[格式 §2.4、§2.5、§6](https://www.drawio.com/docs/reference/file-format/) |
| 连接位置和箭头 | 源端用 `exitX/exitY`，目标端用 `entryX/entryY`。`exitPerimeter=0` 和 `entryPerimeter=0` 关闭轮廓投影。 | [写入器的 `port` 函数](https://github.com/s010mn/AtmaPlot/blob/6a093f6a4398965ce2c8855564ddb9596258a573/src/drawio.rs#L88-L111) 把首末点换算成相对各自矩形左上角的宽高比例，无独立端口对象。`endArrow=block` 指定末端标记。单改箭头样式不会交换节点引用。[样式参考](https://www.drawio.com/docs/reference/diagram-generation/style-reference/) |
| 中间折点 | `edgeStyle=none`，边的 `mxGeometry relative="1"` 下按顺序写 `Array as="points"` 中的 `mxPoint`。直连时省略数组。 | [中间点用画布坐标](https://github.com/s010mn/AtmaPlot/blob/6a093f6a4398965ce2c8855564ddb9596258a573/src/drawio.rs#L112-L125) `(10x, 10(70−y))`，不含首末点。折点重合或两线交叉均不能推出汇合。另建的[连接点形状](https://www.drawio.com/docs/manual/shapes/waypoint-shape/)可作为被引用的节点。 |

## 本次核对与桌面证据

本次在该提交用 `cargo build --locked --offline` 构建，再对两个示例执行 `atmaplot render <输入文件> --source-only -o <新目录>`。解析两份 XML 后，节点标签、全部有向端点与输入一致，端口比例均在 0 至 1 之间。[分支示例](../examples/flow.json) 中 `e1` 从 `window` 连到 `decay`，对应 `n1` 到 `n2`，中途有两个折点。[交叉示例](../examples/crossing.json) 中 `n0` 到 `n3`、`n1` 到 `n2` 均无中间折点。[仓库的重排测试](https://github.com/s010mn/AtmaPlot/blob/6a093f6a4398965ce2c8855564ddb9596258a573/tests/cli.rs#L63-L99)也只读取源文件。

**本次调研未运行桌面导出。** 完整渲染会[调用 draw.io Desktop 导出 SVG、PDF、PNG](https://github.com/s010mn/AtmaPlot/blob/6a093f6a4398965ce2c8855564ddb9596258a573/src/output.rs#L108-L137)。程序[检查进程成功和文件非空](https://github.com/s010mn/AtmaPlot/blob/6a093f6a4398965ce2c8855564ddb9596258a573/src/output.rs#L12-L36)，未检查箭头朝向、裁切、遮挡或编辑行为。查看成图可以判断可见线段与箭头。若 SVG 或 PNG [另含嵌入的模型](https://www.drawio.com/docs/reference/file-format/)，可提取后单独核对。当前命令未显式要求嵌入。

**移动、改名和重开未实测。** 可在副本中分别拖动源节点和目标节点，观察[固定连接点](https://www.drawio.com/docs/manual/connectors/connector-fixed-vs-floating/)是否随框移动，再改名、保存、关闭并重开。比对重开后的节点位置、新标签及所有有向引用，再次拖动确认仍能编辑。另查折点是否压框。[官方手册](https://www.drawio.com/docs/manual/connectors/waypoints-connectors/)说明默认折点可留在原位，启用 `followTerminals` 会改变行为。记录实测的 Desktop 版本和该设置，结论仅覆盖实际操作过的样例。

## 版本和格式边界

[mxGraph v4.2.2 的解码器](https://github.com/jgraph/mxgraph/blob/v4.2.2/javascript/src/js/io/mxCellCodec.js#L45-L47)将 `parent`、`source`、`target` 列为 [ID 引用并解析](https://github.com/jgraph/mxgraph/blob/v4.2.2/javascript/src/js/io/mxCellCodec.js#L146-L169)。该版本只用于解释图模型。AtmaPlot 未锁定桌面版本。按 [draw.io 文件格式 §2.6、§4、§6](https://www.drawio.com/docs/reference/file-format/)，重存后若页面已压缩，要先解码或从[编辑器读取当前页 XML](https://www.drawio.com/docs/manual/advanced/diagram-source-edit/)。若存在 `UserObject` 或 `object` 包装，需读取外层 ID。XSD 1.0 不检查 ID 唯一性、引用是否存在或样式含义。
