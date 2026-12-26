# Avian3D 使用指南

本项目用 Avian 模拟刚体运动、求解接触并查询碰撞体。建筑的支撑状态由[结构图](../../architecture/structure.md#实例与刚体簇)判定，连接失效由[承载和撞击系统](../../architecture/physics.md)判定。失去锚点的残骸在地面上休眠时仍属于动态簇。

| 要改什么 | 从哪里开始 |
| --- | --- |
| 装配应用、创建碰撞体或复现物理问题 | [接入与无窗测试](usage.md) |
| 调整固定步顺序、读取运动状态或重建刚体簇 | [固定步与刚体换属](simulation.md) |
| 判定撞击、选中碎块或让碎屑反弹 | [接触与空间查询](collision-and-queries.md) |

适用版本为 Bevy `0.20.1`、`avian3d` `0.8.0`。升级时对照[工作区配置](../../../Cargo.toml)、[锁定版本](../../../Cargo.lock)和 [Avian API](https://docs.rs/avian3d/0.8.0/avian3d/)，按[测试指南](../../testing/README.md#选择验证入口)检查相关行为。

[返回 Bevy 插件索引](../README.md)
