# 决策地图导读

[AtmaPlot 科研绘图启发式学习实验决策地图](https://github.com/s010mn/AtmaPlot/issues/1) 是当前入口。要找下一张能讨论的票，按[议题跟踪](agents/issue-tracker.md)查询 GitHub 的原生子议题、认领人和前置关系。本页只做导航和历史对照。实验决议以地图链接的结论评论为准。

## 五组实验怎样分工

| 实验 | 要判断的事 | 容易误判的例子 | 议题依赖 |
| --- | --- | --- | --- |
| 科研排版 | 三类图在指定印刷和投影尺寸下能否读清 | 线段两端都在图例外，连线却穿过了文字 | [图样](https://github.com/s010mn/AtmaPlot/issues/2) ＋ [遮挡证据](https://github.com/s010mn/AtmaPlot/issues/3) → [可读性](https://github.com/s010mn/AtmaPlot/issues/4) → [冻结策略](https://github.com/s010mn/AtmaPlot/issues/5) |
| Origin 操作可靠性 | 工作表、曲线和来源列能否经受改稿、保存和重开 | 两列数值完全相同，曲线绑定了错误的列 | [工程操作](https://github.com/s010mn/AtmaPlot/issues/6) ＋ [绑定证据](https://github.com/s010mn/AtmaPlot/issues/7) → [故障判定](https://github.com/s010mn/AtmaPlot/issues/8) → [策略取舍](https://github.com/s010mn/AtmaPlot/issues/9) |
| 审美反馈 | 科学内容和读图条件可比时，读者更愿意采用哪版 | 两次都选左侧，交换顺序后选中的版本却变了 | [读者与场景](https://github.com/s010mn/AtmaPlot/issues/10) ＋ [盲评偏差](https://github.com/s010mn/AtmaPlot/issues/11) → [对照样稿](https://github.com/s010mn/AtmaPlot/issues/12) → [风格取舍](https://github.com/s010mn/AtmaPlot/issues/13) |
| TikZ 机理图 | 编辑与重编译后，尺寸、受力和物理对应是否保真 | 画面没有碰撞，受力箭头却反向了 | [物理关系](https://github.com/s010mn/AtmaPlot/issues/14) ＋ [编译证据](https://github.com/s010mn/AtmaPlot/issues/15) → [失真判定](https://github.com/s010mn/AtmaPlot/issues/16) → [改稿检验](https://github.com/s010mn/AtmaPlot/issues/17) |
| draw.io 流程图 | 节点与有向连接在改稿后能否保持 | 线端看似接触方框，源文件却只记录了一个坐标 | [节点与路径](https://github.com/s010mn/AtmaPlot/issues/18) ＋ [端点证据](https://github.com/s010mn/AtmaPlot/issues/19) → [连接判定](https://github.com/s010mn/AtmaPlot/issues/20) → [拓扑检验](https://github.com/s010mn/AtmaPlot/issues/21) |

五组可以独立推进。每组的第一张票确定范围，第二张票查证已有证据。第三张票同时依赖前两张，第四张票依赖第三张。审美组的第三张票需要先看样稿，再听取维护者的判断。讨论新策略时可参考[评分与回放](learning.md)，但公开回归用例只能说明已知问题的处理情况。

## 调研记录

下列文件按原文保留，文中的“当前实现”指原调研所查的 OriginPilot 版本。每张迁入的研究票都保留了结论原文、作者、来源日期和原始评论链接。

- [透明图例、文字与遮挡证据](HL-LAYOUT-EVIDENCE.md)
- [OPJU 重开后的数据绑定](HL-OPJU-BINDINGS.md)
- [盲评的顺序偏差和评价分歧](HL-PREFERENCE-BIAS.md)

以下两份调研依据 AtmaPlot 的公开样例，分别说明能从源文件和导出结果核实什么。改稿与验收标准留给后续讨论。

- [TikZ 坐标、箭头、编译与矢量导出](HL-TIKZ-EVIDENCE.md)
- [draw.io 节点、连接端点与改稿证据](HL-DRAWIO-EVIDENCE.md)

## 议题对照

[原决策地图](https://github.com/s010mn/OriginPilot/issues/6)和[原配置提案](https://github.com/s010mn/OriginPilot/pull/19)可供追溯。AtmaPlot 为迁入的票建立了新的 GitHub 身份。旧题沿用原标题和提问，新增讨论范围在票内单列。以后只在 AtmaPlot 续办。

| AtmaPlot 子议题 | 来源 |
| --- | --- |
| [科研排版用哪些图检验布局的泛化能力？](https://github.com/s010mn/AtmaPlot/issues/2) | [OriginPilot · 科研排版用哪些图检验布局的泛化能力？](https://github.com/s010mn/OriginPilot/issues/7) |
| [科研排版能用哪些证据定位透明图例与文字遮挡？](https://github.com/s010mn/AtmaPlot/issues/3) | [OriginPilot · 科研排版能用哪些证据定位透明图例与文字遮挡？](https://github.com/s010mn/OriginPilot/issues/8) |
| [科研排版怎样判定遮挡减少且没有牺牲可读性？](https://github.com/s010mn/AtmaPlot/issues/4) | [OriginPilot · 科研排版怎样判定遮挡减少且没有牺牲可读性？](https://github.com/s010mn/OriginPilot/issues/9) |
| [科研排版如何在实机预算内选择并冻结候选策略？](https://github.com/s010mn/AtmaPlot/issues/5) | [OriginPilot · 科研排版如何在实机预算内选择并冻结候选策略？](https://github.com/s010mn/OriginPilot/issues/10) |
| [Origin 操作可靠性优先验证哪些原生工程操作？](https://github.com/s010mn/AtmaPlot/issues/6) | [OriginPilot · Origin 操作可靠性优先验证哪些原生工程操作？](https://github.com/s010mn/OriginPilot/issues/11) |
| [重开 OPJU 后，Origin 能核实哪些原生数据绑定？](https://github.com/s010mn/AtmaPlot/issues/7) | [OriginPilot · 重开 OPJU 后，Origin 能核实哪些原生数据绑定？](https://github.com/s010mn/OriginPilot/issues/12) |
| [Origin 操作可靠性如何区分错误交付、环境故障和证据不足？](https://github.com/s010mn/AtmaPlot/issues/8) | [OriginPilot · Origin 操作可靠性如何区分错误交付、环境故障和证据不足？](https://github.com/s010mn/OriginPilot/issues/13) |
| [Origin 操作可靠性如何比较新旧策略并决定是否保留？](https://github.com/s010mn/AtmaPlot/issues/9) | [OriginPilot · Origin 操作可靠性如何比较新旧策略并决定是否保留？](https://github.com/s010mn/OriginPilot/issues/14) |
| [审美反馈以谁的偏好和哪种阅读场景为准？](https://github.com/s010mn/AtmaPlot/issues/10) | [OriginPilot · 审美反馈以谁的偏好和哪种阅读场景为准？](https://github.com/s010mn/OriginPilot/issues/15) |
| [审美反馈怎样识别成对盲评中的顺序偏差和评价分歧？](https://github.com/s010mn/AtmaPlot/issues/11) | [OriginPilot · 审美反馈怎样识别成对盲评中的顺序偏差和评价分歧？](https://github.com/s010mn/OriginPilot/issues/16) |
| [审美反馈的匿名对照样稿应怎样呈现？](https://github.com/s010mn/AtmaPlot/issues/12) | [OriginPilot · 审美反馈的匿名对照样稿应怎样呈现？](https://github.com/s010mn/OriginPilot/issues/17) |
| [审美反馈达到什么程度才值得保留新的出版风格？](https://github.com/s010mn/AtmaPlot/issues/13) | [OriginPilot · 审美反馈达到什么程度才值得保留新的出版风格？](https://github.com/s010mn/OriginPilot/issues/18) |
| [TikZ 机理图应保留哪些物理关系和可编辑操作？](https://github.com/s010mn/AtmaPlot/issues/14) | AtmaPlot 新增 |
| [TikZ 源码、编译日志与矢量导出各能证明哪些机理图事实？](https://github.com/s010mn/AtmaPlot/issues/15) | AtmaPlot 新增 |
| [机理图如何分别判定物理失真、标注冲突和编译故障？](https://github.com/s010mn/AtmaPlot/issues/16) | AtmaPlot 新增 |
| [机理图策略怎样通过改稿、重编译和留出案例检验？](https://github.com/s010mn/AtmaPlot/issues/17) | AtmaPlot 新增 |
| [draw.io 流程图要保护哪些路径、节点和改稿操作？](https://github.com/s010mn/AtmaPlot/issues/18) | AtmaPlot 新增 |
| [draw.io 的连接端点、折点与导出图各能证明哪些流程关系？](https://github.com/s010mn/AtmaPlot/issues/19) | AtmaPlot 新增 |
| [流程图怎样区分连错节点、线路难辨和编辑失效？](https://github.com/s010mn/AtmaPlot/issues/20) | AtmaPlot 新增 |
| [流程图策略怎样在未见拓扑和桌面改稿中比较取舍？](https://github.com/s010mn/AtmaPlot/issues/21) | AtmaPlot 新增 |
