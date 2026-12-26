# Bevy ECS 机制参考

本页用于排查边界行为和查找较少使用的 API。版本对应 [Cargo.lock](../../Cargo.lock) 中的 Bevy 0.20.1。日常实现约定见[专题索引](README.md)。

## 存储与默认筛选

- **宽泛的 `Query` 多查到了哪些 `Entity`？** `#[derive(Resource)]` 同时实现 `Component`。`World` 用带 `IsResource` 的 `Entity` 保存单例值，由 `ResourceEntities` 维护 `ComponentId` 到 `Entity` 的索引。`insert_resource` 会替换同类型的现有值。只需业务对象时优先筛选其 Marker Component，必要时显式加 `Without<IsResource>`。[Resource 实现](https://github.com/bevyengine/bevy/blob/a0577b5c6a7b208719dd761c5c6a7a539e472a97/crates/bevy_ecs/src/resource.rs#L87-L206)
- **按 ID 能访问，普通 `Query` 却找不到？** 检查 `DefaultQueryFilters`。默认排除带 `Disabled` 的 `Entity`。`With<Disabled>` 只选禁用项，`Allow<Disabled>` 允许两类都参与，`Has<Disabled>` 还会返回是否带标记。其他过滤仍有效。动态新增默认筛选条件时，已有的 `Query` 缓存不会自动重建。[默认筛选](https://docs.rs/bevy_ecs/0.20.1/bevy_ecs/entity_disabling/)
- **频繁增删还是连续遍历？** 默认 `Table` 适合遍历。`SparseSet` 可降低频繁增删成本，例如 [NeedsClusterRebuild](../../src/physics/mod.rs)。比较两种存储时，同时测量写入与迭代。`Component::Mutability` 单独控制能否原地修改。[StorageType](https://docs.rs/bevy_ecs/0.20.1/bevy_ecs/component/enum.StorageType.html)

## Hook 与 Observer

每个 `ComponentId` 在每个生命周期阶段只有一个 Hook 槽。重复设置时 `try_on_*` 返回 `None`，`on_*` 会 panic。`Archetype` 汇总 Hook 标志，操作时只为涉及的类型调用对应的 `ComponentHook`。`Relationship` 正是借助 `on_discard` 从旧目标移除来源，再由 `on_insert` 安排更新新目标的反向集合。[ComponentHooks](https://docs.rs/bevy_ecs/0.20.1/bevy_ecs/lifecycle/struct.ComponentHooks.html) · [Relationship 实现](https://github.com/bevyengine/bevy/blob/a0577b5c6a7b208719dd761c5c6a7a539e472a97/crates/bevy_ecs/src/relationship/mod.rs#L149-L257)

在[普通生命周期操作](data.md#component-hook-与-lifecycle-event)中，`Add` 和 `Insert` 先执行 Hook 再执行 `Observer`，`Discard`、`Remove` 和 `Despawn` 先执行 `Observer` 再执行 Hook。`World::modify_component` 保持同一 `Archetype`，有独立的执行顺序。

`Discard Hook → Discard Observer → 修改闭包 → Insert Hook → Insert Observer`

依赖旧值或反向索引时，要验证实际使用的写入入口。[modify_component 实现](https://github.com/bevyengine/bevy/blob/a0577b5c6a7b208719dd761c5c6a7a539e472a97/crates/bevy_ecs/src/world/deferred_world.rs#L144-L230)

## 派发与层级传播

- 同一个 `System` 需要读写同类型的缓冲记录时，可用 `MessageMutator<T>`。它有自己的读取进度并独占访问 `Messages<T>`，会与同类型的 `MessageReader` 和 `MessageWriter` 冲突。[MessageMutator](https://docs.rs/bevy_ecs/0.20.1/bevy_ecs/message/struct.MessageMutator.html)
- `#[derive(Event)]` 默认使用 `GlobalTrigger`。`#[derive(EntityEvent)]` 可用 `entity` 字段或 `#[event_target]` 指定目标。默认 `EntityTrigger` 先调用全局组再调用目标组。`EventKey` 对应内部包装类型的 `ComponentId`。`Observer` 通过 Hook 注册到 `CachedObservers`，`ObservedBy` 记录目标绑定。`On<Add<(A, B)>>` 匹配本次操作涉及的任一类型。[Event](https://docs.rs/bevy_ecs/0.20.1/bevy_ecs/event/trait.Event.html) · [Observer 缓存](https://github.com/bevyengine/bevy/blob/a0577b5c6a7b208719dd761c5c6a7a539e472a97/crates/bevy_ecs/src/observer/centralized_storage.rs#L119)
- `On::observer()` 是订阅方自己的 `Entity`，`event_target()` 是当前目标。各响应借用同一份负载。`World::trigger_ref` 允许调用方在返回后检查该值。内建 `EntityTrigger` 已在回调前选好目标，修改负载不会重新选择本次派发目标。[EntityTrigger 实现](https://github.com/bevyengine/bevy/blob/a0577b5c6a7b208719dd761c5c6a7a539e472a97/crates/bevy_ecs/src/event/trigger.rs#L140-L164)
- `#[entity_event(propagate)]` 默认沿 `ChildOf` 向上传播，也能指定 `Traversal`。用 `propagate(true)` 或 `auto_propagate` 开始传播。每一跳都可能触发全局订阅，`original_event_target()` 保留起点。`propagate(false)` 只阻止下一跳，当前目标的其他订阅方仍可执行。[EntityEvent](https://docs.rs/bevy_ecs/0.20.1/bevy_ecs/event/trait.EntityEvent.html)

## 手动查询与运行 System

| 目的 | API 与边界 |
| --- | --- |
| 在独占入口重复查询 | `World::query` / `query_filtered` 创建 `QueryState`，在同一 `World` 中复用匹配信息。已知一批 ID 时可用 `iter_many`，枚举不重复的配对用 `iter_combinations::<2>()`。可独立写入且顺序无关时再评估 `par_iter_mut`。 |
| 手动取得一组 `SystemParam` | 复用 `SystemState<P>` 保留 `Local`、Change Detection 基线和 `MessageReader` 游标。借用结束后用 `SystemState::apply(world)` 应用参数缓冲中的 `Commands`。`world.flush()` 只处理已交给 `World` 的操作。 |
| 隔离一次调用 | 用 `run_system_once` 或 `run_system_once_with`。每次传入普通函数都会新建 `System` 实例，无法复现同一读取方的跨次进度。 |
| 跨调用保留状态 | `register_system` 返回 `SystemId`，在注册它的 `World` 里用 `World::run_system` 当场执行，或用 `Commands::run_system` 排队。注销后原 ID 失效。适合缓存的函数也可用 `run_system_cached`。 |
| 组合两个计算步骤 | `IntoSystem` 把函数转换成 `System`，`.pipe()` 把前者的返回值传给后者的 `In<T>`。需要独立排序和同步时，分别注册到 [Schedule](scheduling.md#声明依赖)。 |

[重建入口](../../src/physics/rebuild.rs)用 `QueryState` 收集待处理建筑，用两个 `SystemState` 分别访问 `TransformHelper` 和 `MassPropertyHelper`。[测试辅助函数](../../src/physics/mod.rs)单次执行重建，涉及真实物理顺序时改用[最小 App](../testing/README.md#验证-ecs-行为)。[SystemState](https://docs.rs/bevy_ecs/0.20.1/bevy_ecs/system/struct.SystemState.html) · [RunSystemOnce](https://docs.rs/bevy_ecs/0.20.1/bevy_ecs/system/trait.RunSystemOnce.html)

## State 转换边界

- `init_state` 为首次进入写入从 `None` 到初始值的转换记录。`StateTransition` 取出请求，`NextState` 回到 `Unchanged`。`set` 请求当前值会重跑退出和进入。单独使用 `set_if_different` 请求同值时，仍有 `StateTransitionEvent` 并运行匹配的 `OnTransition`，跳过 `OnExit` 和 `OnEnter`。已有同目标的 `set` 请求时保留原请求。[转换实现](https://github.com/bevyengine/bevy/blob/a0577b5c6a7b208719dd761c5c6a7a539e472a97/crates/bevy_state/src/state/transitions.rs#L138-L291)
- 依赖上层状态且仍可独立切换时用 `SubStates`，完全由其他状态推导时用 `ComputedStates`。来源先应用、先进入，依赖方先退出。依赖条件不成立时，对应 `State<S>` 可以不存在。[bevy_state](https://docs.rs/bevy_state/0.20.1/bevy_state/)
- `DespawnOnExit` 和 `DespawnOnEnter` 的内置清理分别与退出、进入处在同一阶段，和对应的 `OnExit`、`OnEnter` 流程之间没有显式顺序。需要在销毁前读取数据时，在一个流程中明确安排读取和清理。[内置清理注册](https://github.com/bevyengine/bevy/blob/a0577b5c6a7b208719dd761c5c6a7a539e472a97/crates/bevy_state/src/app.rs#L244-L275)

## Entity 复制与跨 World 访问

- `EntityCloner` 按 `ComponentCloneBehavior` 复制数据。`linked_cloning(true)` 只沿启用 `LINKED_SPAWN` 的反向集合递归。需要改写引用时，用 `#[entities]` 或 `MapEntities` 配合 `EntityMapper`。复制建筑图时还要核对端点和索引是否指向新实例。[EntityCloner](https://docs.rs/bevy_ecs/0.20.1/bevy_ecs/entity/struct.EntityCloner.html)
- BSN 的 `Template` / `FromTemplate` 在装配时解析依赖上下文的值，`EntityTemplate` 可解析命名的 `Entity` 引用。首次回调能看见哪些数据见 [Scene 就绪条件](assembly.md#区分三种就绪条件)。
- `ReflectComponent` 依赖类型注册与反射元数据。已知 `ComponentId` 时，`EntityRef::get_by_id` 和 `QueryBuilder::with_id` 可直接动态访问或筛选。远程观测还需要稳定的反射类型路径，见 [BRP 指南](../bevy_plugins/bevy-acceptance-test/usage.md)。
- `SubApp` 有独立的 `World` 和 `Schedule`。主应用写入的 `Resource` 不会自动出现在 `RenderApp`。跨 `World` 传递数据时，核对 `SubApp::set_extract` 或渲染侧 `ExtractSchedule`，并处理 `Entity` 映射。[SubApp](https://docs.rs/bevy_app/0.20.1/bevy_app/struct.SubApp.html)
- 线程绑定数据用 `init_non_send` / `insert_non_send` 初始化，通过 `NonSend<T>` / `NonSendMut<T>` 访问。只需要声明 `System` 在主线程运行时可用 `NonSendMarker`。[NonSendMarker](https://docs.rs/bevy_ecs/0.20.1/bevy_ecs/system/struct.NonSendMarker.html)

[返回 ECS 索引](README.md)
