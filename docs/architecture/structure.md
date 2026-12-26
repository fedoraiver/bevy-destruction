# 资产与结构实例

Blender 离线把建筑划分为碎块，为相邻碎块生成承载连接，并标出固定支撑。Bevy 运行时维护这张结构图。每个连通分量对应一个 Avian 刚体簇。结构求解决定哪些连接失效，Avian 决定刚体簇如何运动及碰撞。[Blender 制作工具](../assets/blender.md) · [桌面演示](../player-guide.md)

## 资产与结构图

资产入口是 `.destruction.json`。`DestructibleAsset` 保存解析后的 `Manifest` 和对应 GLB 的 `Handle<Gltf>`。加载器校验 v2 版本、米制右手 Y-up 坐标、结构引用和同目录 GLB 的 SHA-256。实例化时，插件通过 GLB 节点的碎块与源构件标识匹配几何，再读取材质的 `exterior` 或 `fracture` 角色。[资产格式](../assets/destruction-format.md) · [加载源码](../../src/asset/loader.rs) · [实例化源码](../../src/scene/instance.rs)

| 清单数据 | 用途 |
| --- | --- |
| `ChunkRecord` | 一个结构节点。保存稳定 ID、静止位姿、材料、烘焙质量属性和凸碰撞代理。一个碎块可有多个显示 primitive 或凸子体。 |
| `BondRecord` | 连接两个碎块的无向边。稳定 ID 标识整条连接，运行时以此记录是否断开。 |
| `BondPatchRecord` | 一条连接可有多个凸接触面片。每片保留顶点、法线、面积、中心和面积二阶矩，承载求解逐片计算。 |
| `AnchorRecord` | 将指定碎块标为 `fixed` 支撑。结构图通过存活碎块到锚点的可达性判定整簇是否受支撑。 |
| `PhysicalMaterial` | 提供密度、显示颜色、拉压剪强度、杨氏模量和泊松比。 |

每个碎块的凸代理组成一个复合碰撞体。直接构造凸包失败时，实例化流程在分轴归一化的坐标中寻找凸包面并检查有向体积，再用原坐标构建多面体，以保留细长代理的尺寸和位置。两条路径均失败时，实例化错误会报告碎块 ID 和代理序号。复合体按子形状累加质量属性，因此制作工具校验代理重叠和积分误差。[凸代理构造](../../src/scene/colliders.rs) · [生成与导出规则](../assets/blender.md#生成与导出规则)

碎块碰撞体用 `ColliderDensity` 设置材料密度。结构求解和 Avian 刚体使用同一套代理质量属性，包含质量、质心和惯性。清单中的烘焙质量属性用于校验和制作审计，烘焙质心还定义结构节点。自重施加在碰撞质心，撞击冲量矩也以该质心为参考。送入结构求解前，力矩按 `T节点 = T质心 + (c质心 − c节点) × F` 换算到结构节点。[碰撞代理与质量属性](../../src/scene/colliders.rs) · [自重载荷](../../src/stress_runtime/overload.rs) · [撞击载荷](../../src/projectiles/dynamic_impact.rs)

## 实例与刚体簇

同一清单可以实例化多栋建筑。`ChunkIdentity` 保存碎块所属建筑和清单 ID，`ChunkInstance` 保存存活状态、静止位姿和碰撞质量属性。`BondInstance` 保存连接的稳定 ID、两个端点实体和完好状态。建筑按稳定 ID 索引碎块和连接，并记录显示面片的遍历顺序。固定步按需从 ECS 生成有序快照，用于分簇、承载和撞击求解。[场景实例](../../src/scene/instance.rs) · [结构实体](../../src/scene/entities.rs)

连接通过 `BondOfBuilding` 归属建筑，面片通过 `PatchOfBond` 归属连接。`StructuralPatch` 按序号引用清单中的凸面片，`PatchInstance` 引用可共享的显示几何。共面合并后，承载面片和显示面片的数量可以不同。断键后保留实体及面片，供断裂反馈和边带显示使用。反向集合 `BuildingBonds` 和 `BondPatches` 启用 `linked_spawn`，建筑销毁时会级联清理连接及面片。[结构实体](../../src/scene/entities.rs) · [断裂反馈](../../src/interaction/feedback.rs)

刚体簇是带 `Cluster` 的建筑直属子实体。显示网格通过 `ChildOf` 随碎块运动，碎块碰撞体通过 Avian 的 `ColliderOf` 查询当前所属刚体。点击移除立即标记碎块失效，使同帧后续射线跳过该碎块，固定步重建时才解除碰撞和刚体归属。首次分簇前生成断裂反馈时使用建筑位姿。[刚体簇](../../src/physics/mod.rs) · [点击破坏](../../src/interaction/damage.rs)

场景实例化和拓扑变化通过 `NeedsClusterRebuild` 请求重建。若资产或包围盒暂缺，标记保留到后续固定步。插入标记和提交重建都会更新建筑的变更版本，供承载缓存和受力诊断检查结果是否仍有效。分簇时以并查集合并每条有效连接的存活端点，再按存活碎块 ID 的顺序收集分量及成员，结果与连接遍历顺序无关。含存活固定锚点的分量为静态簇，失去最后一个锚点后转为动态簇。成员及锚定状态相同的分量复用原刚体。普通接地和休眠由 Avian 管理，锚点始终来自资产。[连通分量](../../src/structure/mod.rs) · [分量回归](../../src/structure/tests.rs) · [重建标记](../../src/physics/mod.rs) · [刚体重建](../../src/physics/rebuild.rs)

重建先禁用受影响的碰撞体并清除旧接触，再通过 `ChildOf` 为存活碎块换属。Avian 更新派生的 `ColliderOf` 后，系统才销毁旧簇、恢复存活碎块碰撞并立即计算新簇的质量属性。首次生成的簇使用建筑的即时位姿，分裂后的子簇沿用父簇的物理位姿和角速度。子簇质心的线速度为 `v子 = v父 + ω父 × (c子 − c父)`，其中两个质心均取世界坐标。静态簇首次释放时速度为零，动态簇的显示变换使用插值。删除碎块会移除其质量，完整动量守恒用于检查保留全部成员质量的自由拆分。[速度继承](../../src/physics/rebuild.rs) · [分簇回归](../../src/physics/tests.rs)

演示地面为顶面位于 `Y = 0` 的 `400 m × 0.2 m × 400 m` 静态盒体。地面和建筑簇均设置摩擦系数 `0.7`、恢复系数 `0.0`。[地面](../../src/physics/ground.rs) · [刚体参数](../../src/physics/rebuild.rs)

结构实体的清理约定见 [ECS 数据与生命周期](../bevy_ecs/data.md)，拓扑变更的消费时机见[固定步](physics.md#固定步)。
