# 任务跟踪约定

本项目在 [fedoraiver/bevy-destruction 的 GitHub Issues](https://github.com/fedoraiver/bevy-destruction/issues) 跟踪需求、缺陷、PRD 和需要追溯的工作。Issue 保存目标、范围、关键决定、进度与验收结论。PR 保存实现变更、评审和合入证据。符合条件的长期架构选择另写[架构决策记录](adr/README.md)，当前行为和验证方法维护在[所属主题文档](development.md#文档维护)。

## 开发记录

### 开工前查找与复用

修改代码、依赖或构建配置前，按[领域用语](domain.md)、功能、依赖名或故障现象查找相关 Issue，范围包括开放和已关闭的工单。用户指定工单时，直接核对正文、标签和评论中的最新范围与验收条件。

| 情况 | 处理方式 |
| --- | --- |
| 现有 Issue 已覆盖目标或验收范围 | 复用原工单，当次就能完成的维护也要记录。已关闭的工单追加评论，保持关闭。 |
| 现有 Issue 只覆盖部分范围 | 只在原工单记录相关部分。对需要独立推进的其余工作另立工单，说明依赖关系。 |
| 没有匹配工单 | 为独立新需求、需要保留复现或回归依据的缺陷，以及需要单独验收、协调或追溯关键决定的变更创建 Issue。用户明确要求跟踪时按要求建单。 |
| 纯问答、只读查阅、例行文档审查、勘误或链接整理 | 直接在对话或审查报告中交付。发现独立问题时，按上面的条件另行判断。 |
| 没有匹配工单且无需独立跟踪的例行维护 | 直接交付，说明实际修改和验证。 |

例如，调整 Avian 的构建特性时，先查该依赖的接入和升级工单。若已关闭的升级工单覆盖本次兼容性检查，就在那里补记验证。若另发现可独立复现的落地断裂缺陷，按缺陷单跟踪。

### 推进与交付

1. **明确范围**。在 Issue 正文中写清目标、边界和可观察的完成条件。缺陷附最小复现条件、实际结果和预期结果。已有工单可用评论补充，保留原始报告。
2. **记录关键进展**。在范围变化、作出决定、遇到阻塞或完成阶段验证时，追加有结论的评论。写明采用的方案、理由和剩余问题。涉及长期架构取舍时，关联 ADR 和相关 PR。
3. **交付前回填**。对照验收条件逐项写入实际改动、执行的检查、观察结果、失败和未验证项。附可访问的测试报告、PR 检查或提交链接。只有本地证据时，给出可复现的命令和报告相对路径，注明产物仅在本地。
4. **核对写入结果**。重读工单与最新评论，检查目标、结果、未完成事项和链接。交付时给出对应 Issue 或评论链接。部分完成时保留待办，明确结束跟踪时写明原因。

可将下面的内容作为交付评论，按任务删去无关项。

```markdown
## 开发记录

- 目标与范围　[覆盖的验收条件及边界]
- 实际改动与决定　[改了什么、原因、当前进度及相关 ADR]
- 验证结果　[命令或场景、预期、实际观察、失败及复测结果]
- 未验证与后续　[缺口、影响、下一步或明确无遗留]
- 证据　[PR、提交、检查、报告或复现方式]
```

## 类型标签

按当前主要交付结果选一个类型标签。标题直接写问题或工作目标。分诊完成后，保留一个类型标签、一个[分诊标签](triage-labels.md)和必要的附加标签。

| 类型标签 | 用途 | 正文重点 |
| --- | --- | --- |
| `bug` | 实际行为偏离预期 | 复现条件、实际与预期行为、回归检查 |
| `enhancement` | 有明确交付目标的新增、改进、重构或集成 | 目标、范围、依赖、验收条件 |
| `proposal` | 等待决定是否采纳的提案 | 问题、备选方案、取舍、待决定事项 |
| `exploration` | 调研、可行性验证或回答特定问题的原型 | 待验证问题、方法、证据、完成条件 |

提案通常从 `proposal` 和 `needs-triage` 开始。维护者采纳并确认实施范围后，可将类型改为 `enhancement` 并重新分诊。若另开实施工单，在原提案中记录决定和实施工单链接，再按完成关闭提案。问题和方法明确、可独立执行的探索可使用 `exploration` 和 `ready-for-agent`。

## 常用操作

使用已连接的 GitHub 工具，或登录后的 `gh` CLI。先用 `git remote -v` 核对目标。CLI 显式指定 `--repo fedoraiver/bevy-destruction`。下面是只读查询，按任务替换搜索词和编号。

```powershell
gh issue list --repo fedoraiver/bevy-destruction --state all --search "avian3d in:title,body,comments" --json number,title,state,url
gh issue list --repo fedoraiver/bevy-destruction --state open --json number,title,labels,url
gh issue view 6 --repo fedoraiver/bevy-destruction --json number,title,body,labels,comments,state,url
gh label list --repo fedoraiver/bevy-destruction --limit 100
```

多行正文先保存到 `tmp/` 下的 UTF-8 文件，使用 `--body-file` 保留真实换行。下表为写操作模板，替换尖括号字段，按任务授权和工单当前状态执行。

| 操作 | 命令 |
| --- | --- |
| 补齐缺失的仓库标签 | `gh label create <标签> --repo fedoraiver/bevy-destruction --description "<用途>" --color <六位十六进制色值>` |
| 创建 | `gh issue create --repo fedoraiver/bevy-destruction --title "<标题>" --body-file tmp/issue.md --label <类型> --label <分诊状态>` |
| 追加开发记录 | `gh issue comment <编号> --repo fedoraiver/bevy-destruction --body-file tmp/record.md` |
| 切换分诊状态 | `gh issue edit <编号> --repo fedoraiver/bevy-destruction --remove-label <原状态> --add-label <新状态>` |
| 按完成关闭 | `gh issue close <编号> --repo fedoraiver/bevy-destruction --reason completed` |

“发布到任务跟踪器”指在本仓库创建 GitHub Issue。“获取相关工单”包括读取正文、标签和评论。连接、权限或授权不足时说明未完成的操作，保留可直接发布的草稿并在交付时标明。临时草稿不作为仓库内的第二套任务台账。
