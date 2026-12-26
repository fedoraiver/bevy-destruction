# 应用装配与交互

## 工作区与应用入口

根 `Cargo.toml` 管理 workspace 与共用依赖。默认成员 `apps/game` 提供 `bevy-destruction` 桌面程序和游戏库，库通过 `#[path]` 引入仓库根 `src/` 的功能模块。`apps/acceptance` 依赖该库，使用 `acceptance-test` 特性构建 `bevy-destruction-acceptance`。[工作区清单](../../Cargo.toml) · [游戏包](../../apps/game/Cargo.toml) · [游戏库](../../apps/game/src/lib.rs) · [验收包](../../apps/acceptance/Cargo.toml)

[游戏库](../../apps/game/src/lib.rs)在 `demo_engine_plugins(window)` 中配置引擎和资产根目录，在 `DemoPlugin` 中设置 60 Hz 固定步、背景色和共用业务插件。增加两个入口都需要的业务插件时，只改 `DemoPlugin` 的注册列表。

| 入口 | 装配顺序与设置来源 |
| --- | --- |
| [架构导出](../development.md#ecs-架构站点) | `build_app()` 装配桌面窗口和 `DemoPlugin`，使用内置默认值，不读取用户设置。 |
| [桌面启动](../../apps/game/src/main.rs) | 在 `build_app()` 返回后安装 [DemoSettingsPlugin](../../src/settings.rs)，读取用户设置并应用承载与特效开关。 |
| [无窗验收](../../apps/acceptance/src/main.rs) | 先安装验收插件和运行器，再配置逻辑窗口、禁用 `WinitPlugin` 并注册相机所需组件。依次安装 `DemoSettingsPlugin` 和 `DemoPlugin`，让业务插件初始化时保留验收设置。 |

`DemoPlugin` 在装配业务插件后统一调用 `configure_demo_schedules`。演示中有大量短系统和显式顺序约束，`PreUpdate`、`Update`、`PostUpdate`、`FixedFirst` 到 `FixedLast` 的五个固定调度及渲染子应用的 `Render` 各自在所属线程顺序执行，减少线程唤醒和同步开销。Bevy 任务池、渲染流水线和系统内部的并行工作仍然启用。系统之间的先后关系仍需[显式声明](../bevy_ecs/scheduling.md#声明依赖)。独立使用业务插件时由宿主选择执行器。加入能并行执行的重型系统后，用相同构建和场景复测调度选择。[执行器配置](../../apps/game/src/lib.rs) · [离屏性能](../testing/performance.md#离屏性能)

`DemoPlugin` 仅在已安装 `WinitPlugin` 时向 `Last` 注册[暂停菜单刷新](#暂停与窗口刷新)。无窗入口自行选择运行器，只有[性能用例](../testing/performance.md#离屏性能)会注册帧间隔采样。

桌面和无窗程序都把启动工作目录下的 `assets/` 解析为绝对路径。Python 验收从仓库根目录启动子进程，Cargo 从 `apps/game` 运行游戏库测试。测试在运行时读取仓库资产时通过 `../../assets` 定位。`include_str!` 等编译期嵌入路径相对于声明所在的源码文件。移动读取资产的代码和夹具时，核对这两类路径。[Python 启动配置](../../scripts/acceptance/run.py) · [测试资产入口](../../src/test_fixtures.rs) · [编译期嵌入示例](../../src/projectiles/tests.rs)

演示以 Bevy `bsn!` 组合相机、灯光和场景实体，建筑在 v2 清单和 GLB 校验就绪后按碎块 ID 实例化。同一资产可供多个建筑实例使用。[应用装配](../../apps/game/src/lib.rs) · [场景装配](../../src/scene/setup.rs) · [实例化](../../src/scene/instance.rs)

## 相机与工具输入

透视相机的竖直视场为 60°，裁剪距离为 0.05 至 500 m。合成移动方向归一化后以 6 m/s 移动，鼠标灵敏度为 0.002 rad/px，俯仰限制为 ±89°。没有移动或转向输入时，飞行系统保留相机位姿和变更版本。鼠标捕获模式和准星可见性仅在实际切换时写入。[自由飞行](../../src/camera/flight.rs) · [初始取景](../../src/camera/framing.rs) · [工具栏](../../src/interaction/hud.rs) · [相机回归](../../src/camera/tests.rs)

删除工具在最近的存活建筑碰撞体处命中。它会删除命中块，并从通过有效连接直接相邻的碎块中选择距离命中点不超过 0.4 m、沿命中法线的深度差不超过 0.08 m 且面法线点积至少为 0.7 的表面。按距离及碎块 ID 排序后，每次最多删除六块。删除射线以 `DamageRequest` 消息交给同次 `Update` 的 `apply_damage`，更新可见性、存活状态和相邻连接，碰撞体归属由随后的固定步重建。发射工具在相机移动后用 `TransformHelper` 读取当前层级位姿，将请求排队供固定步消费。[工具输入](../../src/interaction/input.rs) · [命中与删除](../../src/interaction/damage.rs) · [表面距离](../../src/interaction/selection.rs) · [插件固定步](physics.md#固定步)

## 发布建筑与重载

1. [instantiate_pending](../../src/scene/instance.rs) 等待清单及依赖，检查加载失败，准备几何、碰撞代理和质量属性。先排队创建碎块、连接和面片，最后向建筑根写入含索引及 `bounds` 的 `BuildingInstance` 和 `NeedsClusterRebuild`。这样下游首次读到完整索引时就能找到其中的 `Entity`。
2. [重载](../../src/menu/reload.rs)使用隐藏的 `PendingReload` 候选。当前建筑与候选可同时存在，面向当前场景的 [HUD](../../src/scene/setup.rs) 用 `Without<PendingReload>` 排除候选。`Visibility::Hidden` 本身不会让普通 `Query` 跳过它。
3. 候选出错时保留原场景并清理候选，仍在加载时继续等待。成功后才提交新设置、清理旧建筑和撞击物、重置相机并显示新建筑。此时首次分簇仍要等到[固定步](physics.md#固定步)。

验证时分别检查加载中、失败、成功和销毁，尤其要确认[共享资产的另一栋建筑](../../src/scene/tests.rs)不受影响。

## 暂停与窗口刷新

菜单开启时暂停 Bevy 虚拟时钟并释放鼠标。**Resume** 恢复游戏和先前的鼠标捕获状态，**Quit** 退出。**Reload** 用独立的 Bevy 类型注册表读取新设置，先在隐藏状态加载候选建筑。候选就绪后替换当前建筑，清理旧撞击物和粒子，重置相机并应用各开关，然后恢复游戏。切换时触发 `ResetProjectiles`，由 Observer 清空待发射请求、接触工况和计数。读取或解析设置出错、场景路径无效或建筑加载失败时，菜单显示错误，保留当前建筑及设置。[菜单输入](../../src/menu/input.rs) · [场景重载](../../src/menu/reload.rs) · [撞击状态重置](../../src/projectiles/launch.rs)

桌面暂停菜单空闲时使用 Winit 低功耗模式，等待窗口事件或约 100 ms 的刷新间隔。窗口交互可提前唤醒，移动鼠标经过其他窗口不会触发原始设备事件更新。开始加载候选场景和恢复游戏时还原原有的前台、后台更新模式。无窗验收使用独立的运行器。[窗口刷新](../../src/menu/view.rs) · [暂停与重载回归](../../src/menu/tests.rs)

操作与设置见[玩家指南](../player-guide.md)，应用验证见[无窗验收](../testing/app-acceptance.md)。
