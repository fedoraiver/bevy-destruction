# Avian3D 接触与空间查询

## 从接触对定位受载碎块

[撞击判定](../../../src/projectiles/contact.rs)在[物理求解后](simulation.md#在哪个阶段读写)遍历 `ContactGraph::iter_active_touching()`。它只返回当前接触且未休眠的配对。`iter_active()` 还可能包含仅包围盒相交的候选。排查落地后已休眠的支撑接触时，也要检查 `iter_sleeping_touching()`。

1. 从 `collider1`、`collider2` 分别查 `ChunkIdentity` 和 `ChunkInstance.alive`，再通过 `ColliderOf.body` 查当前簇，并核对簇的 `ChildOf` 指向同一栋建筑。一个簇可有多个碎块参与撞击，只按刚体配对会丢失受载位置。
2. 各接触点的 `-normal_speed` 表示法向接近速度。生产逻辑用 `pair.total_normal_impulse()` 取法向冲量的矢量和，对第一侧取负，第二侧取正。`total_normal_impulse_magnitude()` 累加各冲量的大小，法线方向不同时，结果可能大于矢量和的长度。
3. Avian 已把冲量施加到刚体。结构求解仅用这些数据判断连接失效，重复施加会改变运动。有效撞击按无序碰撞体对记入 `ImpactState.touching`，连续出现在活跃接触中的同一对只消费一次。速度门槛、载荷换算和断裂预算见[接触撞击和动态簇](../../architecture/physics.md#接触撞击和动态簇)。

[高速撞击物](../../../src/projectiles/launch.rs)使用 `SweptCcd` 并显式设置 `CcdFilter::ALL`，让扫掠覆盖已脱落的动态簇。Avian 默认的扫掠过滤器只覆盖静态和运动学刚体。

## 根据命中目标选择查询

| 需要的结果 | 本项目的做法 |
| --- | --- |
| 准星射线上最近的存活碎块 | [移除工具](../../../src/interaction/damage.rs)用 `SpatialQuery::cast_ray_predicate`。过滤条件在选取最近命中前检查 `alive`。同一次 `Update` 连续处理请求时，已移除碎块的碰撞体可能仍在，后续射线仍能命中后方碎块。 |
| 飞行碎屑沿路径首次撞到的碎块 | [碎屑动画](../../../src/vfx/simulation.rs)用 `cast_shape_predicate` 扫掠球体，忽略起点穿入，按形状移动距离和 `normal1` 计算反弹。静止后还检查原支撑是否存活且仍属静态刚体。 |
| 画面上实际可见的受力表面 | [受力详查](../../../src/force_debug/picking.rs)按显示位姿查询[源网格三角形](../../../src/force_visibility/mod.rs)，并检查其他可见物体的遮挡。凸代理可能跨过窗洞，直接复用移除工具的命中结果会选错表面。 |

`SpatialQuery` 依赖 Avian 的碰撞树和碰撞体物理位姿。直接写入 `Transform` 或更改层级后，先确认相关命令已应用、物理位姿与空间索引已更新，再依赖新位置做查询。仅调用 `world.flush()` 不会推进物理模拟。

回归分别见[真实撞击与低速接触](../../../src/projectiles/tests.rs)、[移动碎块拾取](../../../src/physics/tests.rs)、[碎屑失去支撑](../../../src/vfx/tests.rs)和[窗洞与遮挡](../../../src/force_visibility/tests.rs)。

[返回 Avian3D 使用指南](README.md)
