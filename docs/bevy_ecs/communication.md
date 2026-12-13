# ECS 通信

## 按消费时机选择

| 需求 | 机制 | 从写入追到消费 |
| --- | --- | --- |
| 同一次 `Update` 的后续处理 | `Message` 加显式顺序 | [use_tool](../../src/interaction/input.rs) 写 `DamageRequest`，[apply_damage](../../src/interaction/damage.rs) 依次处理射线。 |
| 多个来源共用一次批处理 | `Message` 加统一的消费 `System` | 点击移除、承载断键和撞击写 `BreakBurst`，[spawn_bursts](../../src/vfx/emission.rs) 统一分配粒子预算。 |
| 每个请求都要保留到固定步 | `Resource` 中的显式队列 | `LaunchRequests.queue` 保存每次发射的起点、方向和形状，[spawn_projectiles](../../src/projectiles/launch.rs) 在下一次 `FixedUpdate` 依次取出。 |
| 重复请求可合并，条件未满足时要重试 | Marker Component | `NeedsClusterRebuild` 留在建筑上，[重建](../../src/physics/rebuild.rs)成功后才移除。重复插入仍触发 [on_insert](data.md#component-hook-与-lifecycle-event)。 |
| 触发时让订阅方响应 | `Event` 或 `EntityEvent` 配合 `Observer` | [重载](../../src/menu/reload.rs)触发 `ResetProjectiles`。[菜单按钮](../../src/menu/view.rs)收到 `PointerClick` 后写 `MenuAction`，由[菜单输入](../../src/menu/input.rs)与键盘操作统一处理。 |

当同一段逻辑的后续操作必须马上看到新值，直接修改已借用的数据。例如 `apply_damage` 在处理下一条射线前写 `ChunkInstance.alive = false`，隐藏和清理则可交给 [Commands](scheduling.md#command-的生效时机)。

## Message 的读写

派生 `Message` 并由 `Plugin` 用 `add_message::<T>()` 初始化 `Messages<T>`。单独搭建测试 `App` 时，检查所有读写方需要的类型。例如 [InteractionPlugin](../../src/interaction/mod.rs) 只注册 `DamageRequest`，`apply_damage` 还需要 `BreakBurst`，可由 [VfxPlugin](../../src/vfx/mod.rs) 等注册，或在夹具中显式注册。

- `MessageWriter<T>` 独占访问同类型缓冲。每个 `MessageReader<T>` 用 `Local<MessageCursor<T>>` 记录进度，遍历时推进，互不消费对方的记录。需要同一次 `Schedule` 读到新值时明确先写后读。`run_if(on_message::<T>)` 也有自己的游标。
- 没有未读记录就可以跳过整个 `System` 时，可用 `PopulatedMessageReader<T>`。还要维护统计或清理缓存时保留普通 `MessageReader<T>`。例如 `spawn_bursts` 在关闭特效时仍读取并计数，跳过粒子生成。
- 同类高开销或副作用大的请求由多个入口提交，在明确的阶段统一校验目标、安排顺序、合并或限额。决定哪些请求能舍弃，哪些必须保留到下次处理。延迟期间目标可能已销毁或换属。
- `Messages::update` 轮换双缓冲，写入后的第二次轮换会清除该条记录。`TimePlugin` 会协调轮换与固定步，不能直接按渲染帧数推算保留期。必须跨暂停或长期停用保留的数据，用 `Component`、`Resource` 或带有清理规则的队列。[Messages](https://docs.rs/bevy_ecs/0.20.1/bevy_ecs/message/struct.Messages.html) · [TimePlugin](https://github.com/bevyengine/bevy/blob/a0577b5c6a7b208719dd761c5c6a7a539e472a97/crates/bevy_time/src/lib.rs#L95-L104)

## Event 与 Observer

用 `Event` 通知全局订阅方，用 `EntityEvent` 指定派发目标。普通 `Event` 的 `Entity` 字段只携带数据。`Observer` 通过 `On<T>` 接收触发，保持响应短小。同组订阅方不能依赖彼此的执行顺序，需要排序时交给同一个入口或 `Schedule`。

给承载 `Observer` 的 `Entity` 单独提供非空 `Name`。目标上的 `Name` 只标识目标本身。

- [撞击物重置](../../src/projectiles/mod.rs)用 `(Name::new("Reset projectiles"), Observer::new(reset))` 注册全局订阅，在[重置回归](../../src/projectiles/tests.rs)中检查同帧的新请求仍被保留。
- [菜单按钮](../../src/menu/view.rs)用 `Observer::new(handler).with_entity(button)` 绑定单个按钮，按操作命名。点击子标签时事件向上冒泡到按钮，只有主键点击会写入 `MenuAction`。所有绑定目标销毁后，Bevy 会排队清理该 `Observer`。[目标绑定与清理回归](../../src/menu/tests.rs)

`World::trigger` 在调用中执行 `Observer`，`Commands::trigger` 和 `DeferredWorld::trigger` 则在排队的 `Command` 应用时触发。响应内部再排队的修改也要等应用后才能读取。限制嵌套触发的深度，避免循环。

重载成功时，`complete_reload` 负责销毁旧撞击物，并排队触发 `ResetProjectiles`。[reset](../../src/projectiles/launch.rs) 清空旧发射队列、撞击状态和统计。重置必须早于本次 `Update` 的新发射输入，否则会误清新请求。[同次重置与发射回归](../../src/projectiles/tests.rs)

[派发与层级传播](reference.md#派发与层级传播) · [返回 ECS 索引](README.md)
