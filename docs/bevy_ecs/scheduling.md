# Schedule 与 Command

## 选择执行阶段

在 `Plugin::build` 中用 `add_systems` 注册 `System`，按需要读到的数据选择 `Schedule`。以下是默认流程中与本项目相关的阶段。

| 阶段 | 适用场景 | 项目实例 |
| --- | --- | --- |
| `Startup` | 一次性装配 | [场景根与相机](../../src/scene/setup.rs)、[地面](../../src/physics/ground.rs) |
| `FixedUpdate`、`FixedPostUpdate` | 按模拟时间推进 | [生成撞击物](../../src/projectiles/mod.rs)、[承载与断裂](../architecture/physics.md#固定步) |
| `Update` | 逐帧读取输入、更新业务状态 | [重载与菜单](../../src/menu/mod.rs)、[飞行相机](../../src/camera/mod.rs)、[工具](../../src/interaction/mod.rs) |
| `PostUpdate` | 依赖传播后位姿或可见性的表现 | [边带细节](../../src/scene/mod.rs)排在 `TransformSystems::Propagate` 后，[受力拾取](../../src/force_debug/mod.rs)还要等可见性检查与资产通知。 |

每次应用更新在 `Update` 之前用 `Time<Virtual>` 累积时间，运行零次、一次或多次固定步。物理相关的外层 `System` 读 `Time<Fixed>`。`Update` 提交的发射请求最早在下一帧的首个固定步消费。若下一帧没有固定步，请求继续留在队列中。固定步末尾提交的断键则等下一固定步重建，这一步可能仍在同一帧。[Avian 的内外层 Schedule](../bevy_plugins/avian3d/simulation.md#在哪个阶段读写)

## 声明依赖

- 同一 `Schedule` 内用 `.before()`、`.after()` 或 `.chain()` 表达先后。多个功能共享一组顺序时，用 `configure_sets` 排列 `SystemSet`，再用 `.in_set()` 声明成员。`.run_if()` 只控制是否执行。`Plugin` 安装顺序、元组排列和读写冲突都不能保证谁先运行。
- 核对依赖两端是否都注册到同一 `Schedule`，以及前序 `System` 被跳过时后序如何处理。跨 `Schedule` 交接时按实际阶段和数据保留期设计，[架构图](../development.md#ecs-架构站点)可以帮助追踪静态注册顺序。
- 例如同次 `Update` 先移动相机、再执行 `use_tool`，但 `GlobalTransform` 还可能是上次传播的结果。[工具瞄准](../../src/interaction/input.rs)用 `TransformHelper` 读取最新层级位姿。[同帧发射回归](../../src/projectiles/tests.rs)在这次更新结束时检查请求中的方向和起点。

## Command 的生效时机

| 写入方式 | 何时可读 |
| --- | --- |
| 通过 `Query` 或 `ResMut` 修改已有值 | 写入后即可读取。如需其他 `System` 在同一次执行中读到，仍要安排顺序。 |
| `commands.spawn(...)`、`commands.entity(id).insert(...)`、`.despawn()` 或 `commands.queue(...)` | 相关 `Command` 应用后。`commands.spawn(...).id()` 能立即取得预留的 `Entity` ID，此时 `Query` 还查不到新结构。 |
| 独占 `&mut World` | 直接修改后可读。Hook 等另外排队的操作按各自入口刷新，依赖这些结果前检查是否需要 `World::flush`。 |

在默认自动同步配置下，有序依赖可使 Bevy 插入 `ApplyDeferred`，让后序 `System` 在同一 `Schedule` 看到前序的结构修改。使用 `.chain_ignore_deferred()`、关闭自动同步或自定义 `Schedule` 时，单独核对同步点。手动获取参数的情形见 [SystemState](reference.md#手动查询与运行-system)。

[点击破坏](../../src/interaction/damage.rs)在同一次 `System` 执行中可能处理多条射线。选中碎块后立即写入 `ChunkInstance.alive = false`，这样下一条射线会跳过它。添加 `RemovedChunk`、隐藏碎块和销毁显示网格可以排队执行。

单步修改优先用内建 API。多个入口要复用同一组结构修改时，定义具名 `Command`，用 `commands.queue(...)` 提交。只携带必要的 ID 和输入。在 `apply` 中独占访问 `World`，重新检查目标及业务条件，先处理失效、重复和失败，再写入。调用方应区分“已入队”和“已完成”。耗时计算由负责该阶段的 `System` 执行。

需要在同一流程中反复修改并读取派生状态时，可使用独占 `System`，写明必须同步完成的原因。例如 [rebuild_clusters](../../src/physics/rebuild.rs) 在销毁旧簇前要确认换属生效，计算速度前还要拿到新质心。验证这类依赖时，在[消费方读取的时点](../testing/README.md#验证-ecs-行为)检查结果。

## bevy_state 与有限状态机

新增以 `World` 为作用域、具有明确进入和退出流程的有限状态机时，使用 `bevy_state`。独立演化的建筑和碎块状态随 `Component` 保存。当前[暂停菜单](../../src/menu/input.rs)用 `PauseMenu` 和 `Time<Virtual>` 暂停模拟，`Update` 仍能处理[重载](../../src/menu/reload.rs)。现有菜单没有注册自定义 `States`。

1. 用 `#[derive(States)]` 声明状态，确保 `App` 已安装 `StatesPlugin`，再用 `init_state::<S>()` 初始化。通过 `State<S>` 读取，用 `in_state` 限制 `System` 运行。
2. 用 `NextState<S>` 提交转换。它只保存一个待处理请求，多处写入以最后生效的写入为准。`Commands::set_state` 还需等 `Command` 应用。需要仲裁的请求交给同一入口。
3. 默认 `StateTransition` 在启动时排在 `PreStartup` 前，每帧排在 `PreUpdate` 后。`Update` 发出的请求通常到下一帧才生效。先应用转换，再依次运行匹配的 `OnExit`、`OnTransition`、`OnEnter`。在 `OnExit` 查询 `State<S>` 可能读到新值，或该 `Resource` 已被移除。旧值从 `PreviousState<S>` 或 `StateTransitionEvent<S>.exited` 取得。

[同值转换与清理顺序](reference.md#state-转换边界) · [返回 ECS 索引](README.md)
