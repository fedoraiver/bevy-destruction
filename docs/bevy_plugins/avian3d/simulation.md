# Avian3D 固定步与刚体换属

## 在哪个阶段读写

一帧可能执行零次、一次或多次固定步。`Update` 中的[工具输入](../../../src/interaction/input.rs)把发射请求写入 `LaunchRequests`，交给下一次 `FixedUpdate` 消费。[暂停菜单](../../../src/menu/input.rs)暂停 `Time<Virtual>`，使后续帧停止积累固定步时间。

| 执行位置 | 本项目在这个时点能看到什么 |
| --- | --- |
| `FixedUpdate` | [生成与回收](../../../src/projectiles/launch.rs)处理发射队列和存活时间。新刚体随 `Commands` 应用后进入本步模拟。 |
| `FixedPostUpdate`，在 `rebuild_clusters` 前 | [update_stress](../../../src/stress_runtime/mod.rs)可先断键。第一次求解时可能还没有簇。 |
| `FixedPostUpdate`，在 `PhysicsSystems::First` 前 | [rebuild_clusters](../../../src/physics/mod.rs)把已提交的结构变化转为刚体和碰撞体归属。 |
| `FixedPostUpdate`，在 `PhysicsSystems::Last` 后 | [impact_damage](../../../src/projectiles/mod.rs)读取本步接触冲量并提交断键。此时本步重建已经结束，新拓扑在下一固定步应用，可能仍在同一帧。 |

Avian 的 `PhysicsSystems::StepSimulation` 在 `FixedPostUpdate` 内运行独立的 `PhysicsSchedule`，进入时将通用 `Time` 切换为 `Time<Physics>`，求解器子步中再切换为 `Time<Substeps>`。外层的[过载损伤](../../../src/stress_runtime/overload.rs)和撞击物寿命按 `Time<Fixed>` 累计。单独调节 Avian 的时间倍率会让这两项计时与物理运动脱节。

要观察求解前的接触速度，参照[落地追踪](../../../src/projectiles/tests.rs)中的 `trace_landing_contact_speeds`，在 `PhysicsSchedule` 中排到 `PhysicsStepSystems::NarrowPhase` 之后、`PhysicsStepSystems::Solver` 之前。跨 `Schedule` 的 `.after()` 不能建立这个顺序。[Avian 调度入口](https://docs.rs/avian3d/0.8.0/avian3d/#scheduling) · [开启落地追踪](../../testing/physics.md#落地断裂与失支撑)

## 选择位姿来源

| 场景 | 读取方式 |
| --- | --- |
| 第一次分簇 | 用 `TransformHelper::compute_global_transform` 读取建筑当前层级位姿。此时 `GlobalTransform` 可能尚未传播。 |
| 运动中的簇分裂 | 取父簇的世界空间 `Position`、`Rotation`、`LinearVelocity` 和 `AngularVelocity`。把局部 `ComputedCenterOfMass` 旋转后加到 `Position` 上，得到世界质心。 |
| 按画面拾取 | 动态簇启用 `TransformInterpolation`。显示位姿可能落后于模拟，受力详查在 `PostUpdate` 使用传播后的 `GlobalTransform`。[拾取实现](../../../src/force_debug/picking.rs) |

## 换属时保留哪些数据

[重建 System](../../../src/physics/rebuild.rs) 独占 `&mut World`，需要在一次执行中读取换属后的质量和质心。成员及锚定状态都未改变的簇复用原刚体。其余簇按以下顺序处理。

1. 保存父簇运动状态。对离开旧刚体的碎块插入 `ColliderDisabled` 并调用 `world.flush()`，清除旧接触。失效碎块移除 `Collider` 和 `ColliderOf`，挂回建筑。
2. 创建新簇，保持存活碎块的局部位姿并改写 `ChildOf`。Avian 自动将 `ColliderOf.body` 指向层级中最近的刚体。等 `world.flush()` 应用相关命令后再销毁旧刚体，避免级联删除仍指向旧簇的碎块。
3. 恢复存活碎块的碰撞并刷新命令。用 `MassPropertyHelper::update_mass_properties` 立即计算新簇质量和质心，再按[速度继承公式](../../architecture/structure.md#实例与刚体簇)写入 `LinearVelocity`。仅复制父簇线速度会漏掉旋转造成的质心速度差。

用[拆簇回归](../../../src/physics/tests.rs)分别检查重建结束时的 `ColliderOf.body`、自由拆分后首步的动量，以及持续接触中旧刚体是否从活跃和休眠接触对中消失。

[返回 Avian3D 使用指南](README.md)
