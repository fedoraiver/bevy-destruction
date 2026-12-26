# Avian3D 接入与无窗测试

## 安装与配置

[工作区](../../../Cargo.toml)关闭 `avian3d` 的默认 features，显式启用 `3d`、`parry-f32` 和 `parallel`。`parry-f32` 带入 `default-collider`，提供本项目使用的 `Collider` 和空间查询。项目直接从清单生成凸碰撞代理，未启用 Avian 的 `collider-from-mesh`。[Avian feature 清单](https://docs.rs/avian3d/0.8.0/avian3d/#feature-flags)

[DemoPlugin](../../../apps/game/src/lib.rs) 设置 `Time::<Fixed>::from_hz(60.0)` 并安装一次 `PhysicsPlugins::default()`。[桌面与无窗验收](../../architecture/application.md#工作区与应用入口)共用这份配置。单独搭建测试 `App` 时，按用例需要安装物理插件和设置时钟。

| Plugin | 在应用中的职责 |
| --- | --- |
| [DestructionPhysicsPlugin](../../../src/physics/mod.rs) | 在 `Startup` 创建地面，在固定步内处理建筑的 `NeedsClusterRebuild`。 |
| [StressRuntimePlugin](../../../src/stress_runtime/mod.rs) | 在簇重建前处理锚定结构的自重和外载。 |
| [ProjectilePlugin](../../../src/projectiles/mod.rs) | 生成、回收撞击物，并在 Avian 求解后读取接触。建筑落地也经过这条撞击路径。 |

## 选择碰撞体的归属

- **单个刚体**可把 `RigidBody` 和 `Collider` 放在同一 `Entity` 上。[地面](../../../src/physics/ground.rs)使用 `RigidBody::Static`。`Collider::cuboid` 接收完整边长，高度为 `0.2 m` 的盒体中心放在 `Y = −0.1 m`，顶面就在 `Y = 0`。[撞击物](../../../src/projectiles/launch.rs)使用 `RigidBody::Dynamic`，以目标质量除以 `collider.mass(1.0)` 得到 `ColliderDensity`。
- **建筑簇**把 `RigidBody` 放在簇上，每个碎块保留自己的 `Collider`。一个碎块的多个凸代理通过 `Collider::compound` 合成一个形状，仍只对应一个碎块 `Entity`。实例化时把材料密度写入 `ColliderDensity`，用同一密度计算 `ChunkInstance` 的质量属性。这样，接触可以定位到具体碎块，拆簇时也能逐块换属。[形状与质量](../../../src/scene/colliders.rs) · [实例化](../../../src/scene/instance.rs) · [换属顺序](simulation.md#换属时保留哪些数据)

## 用最小 App 验证一次拆簇

在仓库根目录运行[运动拆簇回归](../../../src/physics/tests.rs)。

```powershell
cargo test --locked -p bevy-destruction --lib physics::tests::moving_split_uses_physics_pose_and_inherits_angular_velocity_field -- --exact
```

这个用例故意让父簇的 `Transform` 偏离物理位姿，再移除中间碎块。它调用 `rebuild_clusters_for_test` 单独执行重建，随即检查两个子簇的位姿、质量、速度和碎块的 `ColliderOf`。多跑一步物理会改变速度，掩盖错误发生的时间。

需要真实接触时，参照[撞击测试](../../../src/projectiles/tests.rs)的 `app()`。它安装 `MinimalPlugins`、`TransformPlugin` 和 `PhysicsPlugins`，初始化地面与撞击物所需的 `Assets<Mesh>`、`Assets<StandardMaterial>` 及建筑资产集合，再加入业务 Plugin。测试将 `TimeUpdateStrategy::ManualDuration` 设为一个固定步的时长，调用 `finish()`、`cleanup()` 和首次 `update()` 建立时钟基准。该夹具默认将 `Gravity` 置零，落地用例会显式恢复重力。

[返回 Avian3D 使用指南](README.md)
