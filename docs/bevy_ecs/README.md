# Bevy ECS 开发规范

修改 Rust 代码前先读本页，再按改动选择专题。以下约定用于新增代码和重构，示例取自本项目。API 以 [Cargo.lock](../../Cargo.lock) 锁定的 Bevy 0.20.1 为准。

| 要解决的问题 | 按需查阅 |
| --- | --- |
| 两栋楼共享资产时，哪些数据必须各存一份？换属和销毁由谁维护？ | [数据与生命周期](data.md) · `Entity`、`Component`、`Resource`、`Local`、`Relationship`、Component Hook |
| 缺少相机时还要清理旧结果吗？哪些计算可以共用或缓存？ | [System 与接口](systems.md) · `SystemParam`、`Query`、Change Detection、辅助函数 |
| 如何创建层级、装配 UI、发布完整的建筑索引？ | [Scene 与 UI 装配](assembly.md) · BSN、Required Components、`Ready`、资产依赖 |
| 一次点击何时改变物理状态？怎样保证先写后读？ | [Schedule 与 Command](scheduling.md) · `SystemSet`、固定步、同步点、`bevy_state` |
| 请求可以延迟多久？何时要合并、排队或立即响应？ | [ECS 通信](communication.md) · `Message`、`Event`、`EntityEvent`、`Observer` |
| 如何排查框架内部行为或在测试中手动运行 `System`？ | [机制参考](reference.md) · 存储、派发、按需执行、反射、跨 `World` 访问 |

追踪一次破坏时，从[工具输入](../../src/interaction/input.rs)找到请求类型，按[通信方式](communication.md#按消费时机选择)定位接收方，再对照[固定步顺序](../architecture/physics.md#固定步)确定断言时点。修改接入方式时查[外部插件指南](../bevy_plugins/README.md)。

[开发规范](../development.md) · [Bevy App 与项目模块](../architecture/README.md) · [测试指南](../testing/README.md#选择验证入口)
