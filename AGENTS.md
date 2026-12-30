# AtmaPlot 工作入口

先读[术语表](CONTEXT.md)。线图用 OriginPilot 生成可编辑 OPJU，机理图用 TikZ，流程图用 draw.io。只有线图依赖 Origin。使用 Rust 和 Common Lisp，Python 限于必要的 Origin 适配。只提交公开资料与合成样例，现场数据、逐项原始日志和未公开盲题留在本地。

## Agent skills

### Issue tracker

在 [GitHub Issues](https://github.com/s010mn/AtmaPlot/issues) 跟踪问题和决策。续办启发式学习时，先读 [AtmaPlot 科研绘图启发式学习实验决策地图](https://github.com/s010mn/AtmaPlot/issues/1)，再按[议题跟踪](docs/agents/issue-tracker.md)查询原生子议题、前置关系和认领人。原仓议题保留作历史来源。

### Triage labels

按[议题分流](docs/agents/triage-labels.md)使用五个分流标签。Wayfinder 另用 `wayfinder:*` 标识地图和决策类型。

### Domain docs

用[领域文档](docs/agents/domain.md)定位术语、实验和调研依据。修改策略前先复现失败，修改后重放已知案例并检查受影响的原生文件。已知回归题不得充当独立盲测。
