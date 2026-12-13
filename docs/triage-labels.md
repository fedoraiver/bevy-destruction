# 分诊标签映射

分诊标签说明工单下一步由谁处理。待分诊列表只查[开放 Issue](https://github.com/fedoraiver/bevy-destruction/issues?q=is%3Aissue+is%3Aopen)，包括尚未加标签的工单。GitHub Issue 与 PR 共用编号，先核对对象类型。用户指定 PR 时，结合改动和评审讨论判断下一步。

## 分诊状态

| GitHub 标签 | 何时使用 | 下一步 |
| --- | --- | --- |
| `needs-triage` | 等待维护者判断是否采纳、范围或优先级 | 评估后决定需要补充信息、交给谁执行或结束跟踪。 |
| `needs-info` | 缺少报告者提供的必要信息，无法继续判断 | 留言说明缺少的复现条件或证据，收到后转回 `needs-triage`。 |
| `ready-for-agent` | 目标、范围和完成条件清楚，Agent 能独立执行 | 按[开发记录](issue-tracker.md#开发记录)推进并回填结果。 |
| `ready-for-human` | 工作需要人工操作或判断 | 写明所需操作、判断依据和期望反馈。 |
| `wontfix` | 维护者已明确决定不安排后续处理 | 在 Issue 记录理由，按决定结束跟踪。 |

切换状态时只替换原分诊标签，保留[类型标签](issue-tracker.md#类型标签)和其他附加标签。已有重复状态时核对最新决定再清理。改名时同步更新[仓库标签](https://github.com/fedoraiver/bevy-destruction/labels)和这份映射。操作命令见[任务跟踪约定](issue-tracker.md#常用操作)。

## 待评审标记

`ready-for-review` 是额外的评审标记。PR 中已有可评审的实现并覆盖工单范围时，在 GitHub Development 中[关联 Issue 和 PR](https://docs.github.com/en/issues/tracking-your-work-with-issues/using-issues/linking-a-pull-request-to-an-issue)，给两边加上 `ready-for-review`，保留原分诊状态。

仓库启用[自动关闭](https://docs.github.com/en/repositories/managing-your-repositorys-settings-and-features/managing-repository-settings/managing-auto-closing-issues)时，关联的 PR 合入默认分支后会关闭 Issue。只覆盖部分范围的 PR 在正文引用工单并说明剩余工作，避免提前关闭。合入后核对工单状态和开发记录。
