# 项目协作规则

以下规则适用于本仓库内工作的所有 agent。

## 1. 禁止使用 computer-use

- 不得使用 computer-use 技能或工具，也不得通过其他工具间接调用 computer-use。

## 2. 维护项目文档

- 修改文档时，按[文档维护约定](docs/AGENTS.md)选择主题归属并检查入链。文档入口见[项目 README](README.md#开发文档)。
- 代码或配置变更时，同步更新受影响的文档与验证入口。
- 涉及领域术语、跨模块边界或既有设计决定时，按[领域文档读取约定](docs/domain.md)核对。符合[架构决策记录](docs/adr/README.md)条件的取舍，在仓库保留完整 ADR，并从对应主题文档链接。

## 3. 使用 Conventional Commits

Git 提交遵循 Conventional Commits 1.0.0，具体规则如下，无需查阅外部文档。

### 提交结构

```text
<type>[(<scope>)][!]: <description>

[正文]

[脚注]
```

- 尖括号表示需要填写的字段，方括号表示可选部分，不写入实际提交信息。
- 标题必须包含类型、英文冒号、一个空格及非空描述。范围可选，填写时用圆括号包围；破坏性变更的 `!` 紧接类型或范围，位于冒号前。
- 类型统一使用小写；范围使用被修改的模块或子系统名称，例如 `physics`、`graph`、`asset`。
- 描述准确说明本次变更，使用简洁的动作表述，建议标题不超过 72 个字符。
- 正文可选，与标题空一行，说明变更原因、行为和必要的取舍。
- 脚注可选，与前文空一行。普通脚注采用 `Token: value` 或 `Token #value` 格式；名称中的空格用连字符替代，例如 `Reviewed-by`。脚注值可以换行，直到下一条脚注开始。

### 类型选择

本项目采用以下类型；规范允许扩展其他类型。上文的小写类型、范围命名和标题长度要求属于项目约定。

| 类型       | 用途                                   |
| ---------- | -------------------------------------- |
| `feat`     | 新增功能                               |
| `fix`      | 修复 bug                               |
| `docs`     | 仅修改文档                             |
| `refactor` | 调整代码结构，不新增功能或修复 bug     |
| `perf`     | 改善性能                               |
| `test`     | 添加或修改测试                         |
| `style`    | 调整代码格式，不改变行为               |
| `build`    | 修改构建系统或依赖                     |
| `ci`       | 修改持续集成配置                       |
| `chore`    | 不属于上述类型的维护工作               |
| `revert`   | 撤销已有提交，正文注明原提交及撤销原因 |

新增功能必须使用 `feat`，修复 bug 必须使用 `fix`。一次提交表达一个完整的逻辑变更；包含多个独立目的时拆分提交。

### 破坏性变更与版本语义

- 任何类型的提交都可能包含破坏性变更，必须在标题冒号前添加 `!`，或添加 `BREAKING CHANGE: 说明` 脚注，也可以同时使用两者。
- 使用 `!` 且省略破坏性变更脚注时，标题描述必须说明破坏性变更；脚注中应解释不兼容行为和必要的迁移方式。
- `BREAKING CHANGE` 必须大写，允许包含这个空格；`BREAKING-CHANGE` 是等价写法。
- 按语义化版本解释，`fix` 对应补丁版本 PATCH，`feat` 对应次版本 MINOR，破坏性变更对应主版本 MAJOR。其他类型本身不隐含版本升级。

### 示例

```text
feat(physics): add collision-driven fracture
```

```text
fix(graph): preserve velocity when splitting clusters

Include the angular contribution when initializing each child cluster.
```

```text
feat(asset)!: require explicit bond identifiers

BREAKING CHANGE: assets must include stable bond identifiers; regenerate existing assets before loading them.
```

## 4. 开发与验证

- 修改代码、依赖或构建配置前，按[开发记录](docs/issue-tracker.md#开发记录)查找相关 GitHub Issue，包括已关闭的工单。已有适用工单就复用，查无匹配时按跟踪条件决定是否创建。创建或分诊时核对[类型](docs/issue-tracker.md#类型标签)和[分诊标签](docs/triage-labels.md)。
- 修改 Rust 代码前阅读[开发规范](docs/development.md)、[Bevy ECS 开发规范](docs/bevy_ecs/README.md)首页和[项目模块索引](docs/architecture/README.md#本项目模块)，再按改动选读相关专题。
- 按变更影响选择[测试指南](docs/testing/README.md)中的验证入口。文档变更核对实现、路径、锚点和命令。
- 有对应 Issue 的任务，在推进中记录关键决定，交付前将实际改动、验证结果、未验证事项和证据写回工单，并在交付时附链接。无法写入时说明原因并保留草稿。
