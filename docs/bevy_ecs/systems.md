# System 与接口

## 显式声明访问

每帧或每固定步运行的逻辑、跨 `Entity` 交互和共享状态更新，优先由所属 `Plugin` 将 `System` 注册到 [Schedule](scheduling.md)。每个 `System` 负责一个可描述输入、输出和生效时点的步骤。

- 用 `Query`、`Res`、`Commands` 等 `SystemParam` 声明实际依赖，只在需要写入时请求 `&mut T` 或 `ResMut<T>`。需要互斥时，先考虑拆分职责或用 `With` / `Without` 表达确实不相交的集合。`ParamSet` 允许内部依次借用，调度器仍按访问并集判断能否并行。
- 复用一组参数时用 `#[derive(SystemParam)]`。例如 [ImpactStructure](../../src/projectiles/contact.rs) 汇集撞击所需的多个 `Query`，只有连接状态需要可变访问。[SceneMaterials](../../src/scene/details.rs) 让管线预热、建筑实例化和边带创建共用材质缓存与资产集合。重复或过长的查询元组可用 `#[derive(QueryData)]` 命名字段，用 `#[derive(QueryFilter)]` 复用筛选条件，保留必需与可选字段的区别。
- 只筛选目标用 `With<T>` / `Without<T>`。只想得到是否存在的布尔值用 `Has<T>`，需要可选值用 `Option<&T>`，至少要有两者之一且要取值时用 `AnyOf<(&A, &B)>`。没有数据需求的标记用 Marker Component，例如 [RemovedChunk](../../src/scene/mod.rs)。

## 匹配数量与失败处理

先决定找不到目标或目标重复时，整个 `System` 是否仍有工作要做。

| 需求 | 选择 | 匹配不满足时 |
| --- | --- | --- |
| 必须恰好一个 | `Single<D, F>` | 零个或多个都跳过本次执行，如[菜单刷新](../../src/menu/view.rs)需要唯一根节点和状态文字。 |
| 至少一个 | `Populated<D, F>` | 空集合跳过本次执行。 |
| 缺少和重复均可使用相同回退 | `Option<Single<D, F>>` | 两种情况都得到 `None`，继续执行。 |
| 需要区分失败原因或先执行清理 | `Query::single()` | 显式处理 `Result`。例如[受力拾取](../../src/force_debug/picking.rs)先重置 `Aim`，再检查相机，避免保留上一帧命中。 |

同样，`Res<T>` 表示必需依赖。允许缺少时，用 `Option<Res<T>>` 保留其他工作，或用 `If<Res<T>>` 在验证失败时跳过整个 `System`。[工具输入](../../src/interaction/input.rs)允许缺少 `LaunchRequests`，移除工具仍能发送请求。

## Change Detection

`Spawned` 筛选新建的 `Entity`，`Added<T>` 筛选新附加的 `Component`，`Changed<T>` 同时匹配新增和标记为变更的值。它们与 `Ref<T>::is_changed`、`Res<T>::is_changed` 都以该 `System` 上次运行为基线。可变解引用就可能标记变更。业务上只关心不同值时，显式比较或用 `set_if_neq`，如[工具选择](../../src/interaction/input.rs)与[工具栏刷新](../../src/interaction/hud.rs)。

`Added` 和 `Changed` 逐个检查候选 `Entity` 的 change tick。先用适用的 Archetype Filter 缩小候选，再测量缓存或并行迭代的收益。若需要记录期间发生的每次操作，使用[通信或队列](communication.md)。

**复用求解结果时仍要推进时间。** [承载求解](../../src/stress_runtime/overload.rs)用建筑、可选外载、设置的 `last_changed()` 和局部重力检查缓存。移除外载也会触发复查。只在 `Changed<BuildingInstance>` 时运行会漏掉外载变化、持续损伤和失败重试。[缓存与时间回归](../../src/stress_runtime/tests.rs)

[受力显示](../../src/force_debug/drawing.rs)和承载求解共用 [StressInputs](../../src/stress_runtime/mod.rs) 构造输入快照，用 `StressState::inputs_current` 判断静态结果是否仍有效。动态受力样本另有保留期限，还要检查簇成员和连接状态。接触冲量样本则检查期限和受力碎块是否仍存活。[样本保留规则](../../src/force_samples/mod.rs) · [过期显示回归](../../src/force_debug/tests.rs)

## 共用接口

1. 同一规则有多个调用点，或独立命名能说明意图时，在所属模块提取普通函数。调用点越多，越应只传必需的值，优先做纯计算。例如 [structure::components 与 inherited_velocity](../../src/structure/mod.rs) 接收结构快照或速度和质心，调用方负责从 ECS 取值、写回结果。
2. 读取多组 `Component`、修改 `World` 或开销大的工作集中到少数入口。需要排序的 `System` 通过 `Schedule` 协作。复用结构修改用[自定义 Command](scheduling.md#command-的生效时机)，多个来源提交耗时工作用 [Message 集中处理](communication.md#message-的读写)。
3. 接口写清单位、坐标系、有效范围和失败结果。先校验，再提交状态与副作用。排队的操作应说明何时能观察到结果。合并入口时分别验证原有的边界值、跳过条件和反馈。

[按需运行与测试](reference.md#手动查询与运行-system) · [返回 ECS 索引](README.md)
