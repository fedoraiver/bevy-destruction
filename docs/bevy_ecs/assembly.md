# Scene 与 UI 装配

## 选择装配方式

- 声明初始值、静态层级和可组合的 `Scene` 时优先用 Bevy Scene Notation（BSN）的 `bsn!` 与 `spawn_scene`。例如[场景初始化](../../src/scene/setup.rs)在同一个 `bsn!` 中创建准星容器和文字。按职责提取可复用、可参数化的 `Scene` 函数。
- 数量和数据在运行时确定时，可以用 `Commands::spawn` 配合 `with_children`、`children!` 或 `related!`。例如[暂停菜单](../../src/menu/view.rs)逐个生成按钮，[连接装配](../../src/scene/entities.rs)根据清单生成面片。输入处理、交互与逐帧更新留给 `System` 或 [Observer](communication.md#event-与-observer)。
- 总是一起传入的 `Component` 可组成元组或具名 `Bundle`。缺少某项依赖就无法工作的类型，用 `#[require(...)]` 声明 Required Components。插入时 Bevy 递归补齐缺项，保留已有值和同次显式提供的值。移除来源 `Component` 时不会自动撤销这些依赖，需要时单独清理。

只有部分应用需要的依赖在对应入口注册。例如[无窗入口](../../apps/acceptance/src/main.rs)在首次创建 `DemoCamera` 前注册 `AcceptanceCamera` 和 `IsDefaultUiCamera`，让同一套场景装配适用于离屏渲染。[无窗插件接入](../bevy_plugins/bevy-acceptance-test/README.md)

## 区分三种就绪条件

| 要做的事 | 可以依赖的时机 | 容易误判的情况 |
| --- | --- | --- |
| 访问本次 BSN 装配的子树 | 成功应用 `Scene` 时，目标写入 `Bundle` 并装配关联 `Entity` 后触发 `Ready` | `On<Add<T>>` 和 Component Hook 可能更早运行。 |
| 读取 UI 实际尺寸 | 装配生效后完成相应的 `UiSystems::Layout` | `Ready` 时可能还没有布局结果。 |
| 使用建筑几何、端点和索引 | `AssetServer::is_loaded_with_dependencies` 通过，实例化成功且发布索引的 `Command` 已应用 | 有根 `Entity`、`Handle` 或 `Ready` 都不能证明 GLB 已加载、碰撞代理已创建。 |

首次 `On<Ready>` 依赖的数据和 `Observer` 要随 `Scene` 一起装配或提前注册。`commands.spawn_scene(...).insert(...)` 和链尾的 `.observe(...)` 在应用 `Scene` 的 `Command` 之后才执行。例如当前相机的 `DemoCamera` 在链尾插入，首次 `Ready` 处理函数不能假定它已存在。[spawn_scene 实现](https://github.com/bevyengine/bevy/blob/a0577b5c6a7b208719dd761c5c6a7a539e472a97/crates/bevy_scene/src/spawn.rs#L360-L371) · [Ready 触发点](https://github.com/bevyengine/bevy/blob/a0577b5c6a7b208719dd761c5c6a7a539e472a97/crates/bevy_scene/src/resolved_scene.rs#L301-L316)

## 发布建筑与重载

1. [instantiate_pending](../../src/scene/instance.rs) 等待清单及依赖，检查加载失败，准备几何、碰撞代理和质量属性。先排队创建碎块、连接和面片，最后向建筑根写入含索引及 `bounds` 的 `BuildingInstance` 和 `NeedsClusterRebuild`。这样下游首次读到完整索引时就能找到其中的 `Entity`。
2. [重载](../../src/menu/reload.rs)使用隐藏的 `PendingReload` 候选。当前建筑与候选可同时存在，面向当前场景的 [HUD](../../src/scene/setup.rs) 用 `Without<PendingReload>` 排除候选。`Visibility::Hidden` 本身不会让普通 `Query` 跳过它。
3. 候选出错时保留原场景并清理候选，仍在加载时继续等待。成功后才提交新设置、清理旧建筑和撞击物、重置相机并显示新建筑。此时首次分簇仍要等到[固定步](../plugin.md#固定步)。

验证时分别检查加载中、失败、成功和销毁，尤其要确认[共享资产的另一栋建筑](../../src/scene/tests.rs)不受影响。

[返回 ECS 索引](README.md)
