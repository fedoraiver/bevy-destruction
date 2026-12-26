# Bevy 外部插件指南

根据要改动的运行入口选择插件。项目的建筑破坏逻辑见[承载与断裂](../architecture/physics.md)，通用 ECS 约定见 [Bevy ECS 开发规范](../bevy_ecs/README.md)。

| 插件 | 使用范围 | 维护入口 |
| --- | --- | --- |
| [avian3d](avian3d/README.md) | 桌面与无窗共用，0.8.0 | [接入](avian3d/usage.md) · [固定步与刚体簇](avian3d/simulation.md) · [碰撞与查询](avian3d/collision-and-queries.md) |
| [bevy-acceptance-test](bevy-acceptance-test/README.md) | 仅在无窗入口启用 `acceptance-test` 时安装 | [离屏渲染与输入](bevy-acceptance-test/README.md#接入无窗入口) · [新增 BRP 观测与断言](bevy-acceptance-test/usage.md) |

升级时对照[工作区依赖](../../Cargo.toml)、[游戏包](../../apps/game/Cargo.toml)、[验收包](../../apps/acceptance/Cargo.toml)与 [Cargo.lock](../../Cargo.lock)，核对两个入口实际启用的特性和安装顺序。按[测试指南](../testing/README.md)选择受影响的用例。
