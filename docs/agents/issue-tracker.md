# GitHub Issues

在 [AtmaPlot 的公开议题](https://github.com/s010mn/AtmaPlot/issues) 记录问题、规格和决策。仅发布公开资料与合成案例。私有输入、日志、盲测题目和可反推出原始数据的产物留在本地。

## Conventions

在仓库目录运行 `git remote -v`，核对当前目标为 `s010mn/AtmaPlot`。用 `gh issue list --state all --search "关键词"` 查重，用 `gh issue view <number> --comments` 查上下文。用 `gh issue create --title "标题" --body-file <file>` 建票，`gh issue edit` 管理标签和认领人。[议题分流](triage-labels.md)与 Wayfinder 类型是两套标签。

**PRs as a request surface: no.**

## Wayfinding operations

[AtmaPlot 科研绘图启发式学习实验决策地图](https://github.com/s010mn/AtmaPlot/issues/1) 是一张带 `wayfinder:map` 标签的 GitHub 议题。正文记录终点、约定、已决事项索引、尚不明确的问题与范围外事项。当前待办和依赖以 GitHub 原生关系为准。OriginPilot 的历史票只供追溯。

### 找到当前能做的决策

按地图顺序查询子议题。下面的查询会保留原生顺序，只返回开放、无人认领且没有开放前置项的子议题。若结果正好到达查询上限，继续分页核对。

```text
gh api graphql -f query='query {repository(owner:"s010mn",name:"AtmaPlot"){issue(number:1){subIssues(first:100){nodes{number title url state assignees(first:1){totalCount} blockedBy(first:100){nodes{state}}}}}}}' --jq '.data.repository.issue.subIssues.nodes[] | select(.state=="OPEN" and .assignees.totalCount==0 and all(.blockedBy.nodes[]; .state=="CLOSED")) | [.number,.title,.url] | @tsv'
```

1. 未指定票时选第一张。按需核对 `gh api --paginate repos/s010mn/AtmaPlot/issues/<number>/dependencies/blocked_by`。先用 `gh issue edit <number> --add-assignee @me` 认领并回读。别人已认领的票跳过。确认认领后再读正文与相关结论。
2. `wayfinder:grilling` 用 `grilling` 和 `domain-modeling` 与维护者讨论。`wayfinder:prototype` 用 `prototype` 做低成本样稿，链接样稿并等待真实反馈。两者都不能代替维护者作答。
3. `wayfinder:research` 由 `research` 子代理查一手资料，在独立的 `research/<name>` 分支保存研究记录。结论链接固定提交并写明适用范围。`wayfinder:task` 仅用于解除决策阻碍的必要工作。
4. 每次会话最多解决一张非研究票。结论写在对应议题评论中，核对后关闭。在更新地图前重读最新正文，向 `Decisions so far` 追加一行题名、结论摘要和评论链接。保留其他会话的修改。
5. 问题已经明确时单独建票，即使依赖仍未满足。还无法问清的放在 `Not yet specified`。范围外的票说明理由并关闭，索引到 `Out of scope`，不计为已决事项。

### 增加原生子议题和依赖

一个决策对应一个原生子议题。正文以 `## Question` 开始，只写问题与必要背景。每张决策票从 `wayfinder:research`、`wayfinder:prototype`、`wayfinder:grilling`、`wayfinder:task` 中选一个类型标签。

先建票并加类型标签，再建立父子关系，最后设置阻塞关系。路径中的编号与请求中的数字数据库 ID 不同。先用 `gh api repos/s010mn/AtmaPlot/issues/<number> --jq .id` 获取 ID。

```text
gh api --method POST repos/s010mn/AtmaPlot/issues/1/sub_issues -F sub_issue_id=<child-id>
gh api --method POST repos/s010mn/AtmaPlot/issues/<dependent-number>/dependencies/blocked_by -F issue_id=<prerequisite-id>
```

写入后用 `gh api --paginate repos/s010mn/AtmaPlot/issues/1/sub_issues` 与对应的 `dependencies/blocked_by` 回读。遇到网络中断时先确认前次写入的实际结果，只补缺失关系。
