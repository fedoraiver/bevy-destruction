# ECS 数据与生命周期

## 数据归属

先确定谁拥有数据、哪些 `System` 需要访问它，以及何时清理。优先复用 Bevy 和 Avian 已有的类型。例如碎块在建筑中的静止位姿、当前物理位姿和插值后的显示位姿有不同用途，取值见[位姿来源](../bevy_plugins/avian3d/simulation.md#选择位姿来源)。

| 生命周期与访问范围 | 选择 | 项目示例 |
| --- | --- | --- |
| 随一个 `Entity` 创建、换属或销毁 | `Component`，按职责和读写范围拆分 | 每栋建筑有自己的 [BuildingInstance](../../src/scene/entities.rs)。启用承载后，[update_stress](../../src/stress_runtime/overload.rs) 为就绪的建筑按需附加 `StressState`。 |
| 同一 `World` 内按类型至多一份，多个 `System` 共享 | `Resource`，用 `Res<T>` / `ResMut<T>` 访问 | [StressSettings](../../src/stress_runtime/mod.rs) 控制全局求解参数，[ForceSamples](../../src/force_samples/mod.rs) 汇集各栋建筑的样本。 |
| 只有同一个 `System` 实例跨次使用 | `Local<T>` | [pick_target](../../src/force_debug/picking.rs) 保留几何查询缓存，按 `AssetEvent` 使变更或移除的资产失效。 |
| 由 `AssetServer` 管理、按句柄共享 | `Asset` 与 `Handle<T>` | 两栋楼可以共用 [DestructibleAsset](../../src/asset/mod.rs)，各自的断键状态保存在 `BondInstance`。 |
| 只参与计算或序列化 | 普通 Rust 类型 | [清单记录](../../src/asset/manifest.rs)、[结构图连通分量](../../src/structure/mod.rs)与求解快照。 |

`Resource` 是以 `World` 为作用域的单例 `Component`。当前只有一个实例也要看数据归属。例如飞行相机的方向随 [FreeCamera](../../src/camera/mod.rs) 保存，鼠标捕获状态由相机、工具和菜单共享，存入 `CameraControl`。

`System` 用 `SystemParam` 显式访问跨次状态。闭包只捕获固定输入，例如菜单按钮对应的操作。停用 `System` 会保留 `Local`，重载建筑也不会重建整个 `World`。缓存若持有 `Entity` 或旧场景数据，需定义失效条件和清理入口。

新增或重构 `Component`、`Resource` 时，自定义方法只做构造、只读校验和纯计算，例如 [ChunkInstance::center_in_building](../../src/scene/mod.rs)。写入由持有访问权的 `System`、`Observer` 或 `Command` 发起，共用逻辑提取到所属模块的[普通函数](systems.md#共用接口)。例如[接触处理](../../src/projectiles/contact.rs)调用 [record_force 和 record_impulse](../../src/force_samples/mod.rs) 写入有容量上限的样本队列。[prune_samples](../../src/force_debug/drawing.rs) 在绘制前淘汰过期或失效的样本，`draw` 只读队列。

缓存的键要能区分同一资产的不同版本。例如 [update_details](../../src/scene/details.rs) 用 `Local` 保存断口边带网格。新旧建筑可以同时使用同一资产 ID 和面片索引，但只有共享同一份面片几何的实例可以复用网格。缓存只持有几何的弱引用，即使关闭边带或没有破坏请求，也在每次运行时释放已失去来源的网格。[重载与回收测试](../../src/scene/tests.rs)

## Entity 与 Relationship

`Entity` 只标识当前 `World` 内的一次实例。项目创建的运行时 `Entity` 及子 `Entity` 在初始装配时提供非空、可辨认的 `Name`，用于诊断。用 `Query`、Marker Component 或 `Relationship` 找目标。仅有清单 ID 时，先确定建筑，再从其 `BuildingInstance` 索引查找。求解和排序使用稳定 ID，避免依赖 `Entity` 分配顺序。

| 要表达的含义 | 写入与读取 | 清理边界 |
| --- | --- | --- |
| 变换与显示层级 | 写 `ChildOf`，由 Bevy 维护 `Children` | 父 `Entity` 销毁时递归清理子树。拆簇时先迁出保留的碎块。 |
| 碰撞体当前所属刚体 | 本项目通过层级换属，读 Avian 维护的 `ColliderOf.body` | [重建刚体簇](../../src/physics/rebuild.rs)时，等 Avian 更新归属后再销毁旧刚体。 |
| 建筑拥有连接，连接拥有面片 | 写 `BondOfBuilding` 和 `PatchOfBond`，反向查 `BuildingBonds` 和 `BondPatches` | 两级 `RelationshipTarget` 均启用 `linked_spawn`。断键仅改变 `active`，销毁建筑才级联清理。 |
| 连接的两个端点、按 ID 或顺序遍历 | `BondInstance.endpoints`、`BuildingInstance` 的映射和面片序列 | 普通 `Entity` 字段不会维护反向集合。修改端点或索引时同步处理移除、换属和重载。 |

需要反向查找和联动清理的持久关联，优先定义业务 `Relationship`。只改来源侧，由 Bevy 维护反向集合。[结构定义](../../src/scene/entities.rs)与[场景测试](../../src/scene/tests.rs)展示了如何让连接、面片独立于显示层级，并在销毁一栋楼后保留另一栋的共享几何。

## Component Hook 与 Lifecycle Event

用 Component Hook 维护类型自身的不变量。例如 [NeedsClusterRebuild](../../src/physics/mod.rs) 的 `on_insert` 取得同一建筑上的 `BuildingInstance` 并调用 `set_changed()`。即使重建请求已存在，再次插入仍会让承载和诊断模块重查缓存。改用 `on_add` 或 `insert_if_new` 会漏掉这种情况。[重建提交](../../src/physics/rebuild.rs)也会显式标记变更。

| 常规操作 | 同一 `Component` 的阶段顺序 | 可读的值 |
| --- | --- | --- |
| 首次附加 | `Add → Insert` | 新值 |
| 覆盖已有值 | `Discard → Insert` | 前者读旧值，后者读新值 |
| 移除或成功 `take` | `Discard → Remove` | 旧值 |
| 销毁 `Entity` | `Despawn → Discard → Remove` | 旧值 |

- 只跟踪是否存在时，用 `on_add` / `on_remove`。按值维护索引时，用 `on_discard` 移除旧键、`on_insert` 登记新键。普通 `&mut T` 原地写入走 [Change Detection](systems.md#change-detection)，不会经过这对 Hook。需要限制原地修改时可用 `#[component(immutable)]`。
- 用 `#[component(on_insert = ...)]` 等属性注册，或在类型进入任何 `Archetype` 前调用 `World::register_component_hooks`。提前初始化依赖的 `Resource`。Hook 通过 `HookContext` 定位目标，用 `DeferredWorld` 访问现有数据，结构修改通过 `commands()` 排队。
- 其他功能独立响应时，用 `Observer` 监听相应阶段，例如 `On<Remove<T>>` 可读取移除前的值。只需批量取得失去 `Component` 的 `Entity` ID 时，在 `Schedule` 内读取 `RemovedComponents<T>`。记录不含旧值，长时间停读可能错过记录。

[Hook 与 Observer 的执行顺序](reference.md#hook-与-observer) · [返回 ECS 索引](README.md)
