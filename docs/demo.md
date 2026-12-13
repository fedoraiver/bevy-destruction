# 桌面演示

从仓库根目录运行 `cargo run --locked` 启动演示。默认打开两层矩形楼，桌面和无窗验收的默认逻辑尺寸均为 1920×1080。演示以 Bevy `bsn!` 组合相机、灯光和场景实体，建筑在 v2 清单和 GLB 校验就绪后按碎块 ID 实例化。同一资产可供多个建筑实例使用。[应用装配](../apps/game/src/lib.rs) · [场景装配](../src/scene/setup.rs) · [实例化](../src/scene/instance.rs)

## 桌面设置

演示启动时由 Bevy 的 `SettingsPlugin` 读取系统偏好目录中的 `settings.toml`。可在运行中编辑此文件，按 `Esc` 打开暂停菜单并选择 **Reload** 应用设置及重置场景。

| 平台 | 设置文件 |
| --- | --- |
| Windows | `%LOCALAPPDATA%\io.github.fedoraiver.bevy-destruction\settings.toml` |
| Linux | `$XDG_CONFIG_HOME/io.github.fedoraiver.bevy-destruction/settings.toml`，默认 `~/.config/io.github.fedoraiver.bevy-destruction/settings.toml` |
| macOS | `~/Library/Preferences/io.github.fedoraiver.bevy-destruction/settings.toml` |

以下示例打开板式高楼并关闭烟尘交界处的深度淡出。

```toml
[demo_settings]
scene = "buildings/highrise_slab.destruction.json"
stress = true
vfx = true
detail = true
soft_particles = false
```

缺少文件或字段时使用默认值。`scene` 必须是相对 `assets/` 的 `.destruction.json` 路径，默认 `buildings/rectangle.destruction.json`。各布尔项默认均为 `true`，设为 `false` 可独立关闭相应功能。[设置定义与路径校验](../src/settings.rs)

| 设置项 | 控制功能 |
| --- | --- |
| `stress` | 锚定结构的自重与外载承载求解 |
| `vfx` | 破坏粒子与碎屑 |
| `detail` | 暴露断面的边带 |
| `soft_particles` | 相机深度预通道及烟尘与场景交界处的深度淡出 |

### 内置场景

| `scene` 路径 | 场景 |
| --- | --- |
| `buildings/rectangle.destruction.json` | 两层矩形楼，含内墙及带框门窗 |
| `buildings/highrise_slab.destruction.json` | 十层板式高楼，14×8 m 平面，32 m 标高 |
| `buildings/highrise_l.destruction.json` | 八层 L 形高楼，14×12 m 外包络，26.4 m 标高 |
| `buildings/bridge.destruction.json` | 28×6 m 桥面、双钢主梁、三组共六根独立混凝土桥墩 |
| `buildings/courtyard.destruction.json` | 两层庭院楼，含庭院门窗及内墙 |
| `buildings/l_shape.destruction.json` | 三层 L 形楼，含内墙门及多层窗 |

可在 `assets/buildings/` 中放入自己的 v2 清单与配套 GLB，再填写相应的 `scene` 路径。[场景目录](../src/catalog/mod.rs) · [Blender 导出方法](../tools/blender/README.md)

## 操作

| 输入 | 动作 |
| --- | --- |
| `WASD`、鼠标 | 沿相机方向移动、转向 |
| `Space`、`Ctrl` | 沿世界竖直方向升降 |
| `1`、`2`、`3` | 分别选择删除碎块、发射钢球、发射刚性方块 |
| 左键 | 沿准星方向使用当前工具 |
| `0`、小键盘 `0` | 切换橙色预破碎边线 |
| `9`、小键盘 `9` | 切换承载率热力图。开启后按住 `Alt` 查看准星处的连接载荷和接触冲量 |
| `Tab` | 释放或锁定鼠标 |
| `Esc` | 打开暂停菜单或返回游戏 |

左下角工具栏高亮当前工具，默认选中删除碎块。窗口失焦会释放鼠标并停用相机与工具输入。重新点击窗口时，首次点击仅恢复控制。相机在加载后按建筑包围盒取景一次，此后可以无碰撞自由飞行。透视相机的竖直视场为 60°，裁剪距离为 0.05 至 500 m。合成移动方向归一化后以 6 m/s 移动，鼠标灵敏度为 0.002 rad/px，俯仰限制为 ±89°。没有移动或转向输入时，飞行系统保留相机位姿和变更版本。鼠标捕获模式和准星可见性仅在实际切换时写入。[自由飞行](../src/camera/flight.rs) · [初始取景](../src/camera/framing.rs) · [工具栏](../src/interaction/hud.rs) · [相机回归](../src/camera/tests.rs)

删除工具在最近的存活建筑碰撞体处命中。它会删除命中块，并从通过有效连接直接相邻的碎块中选择距离命中点不超过 0.4 m、沿命中法线的深度差不超过 0.08 m 且面法线点积至少为 0.7 的表面。按距离及碎块 ID 排序后，每次最多删除六块。删除射线以 `DamageRequest` 消息交给同次 `Update` 的 `apply_damage`，更新可见性、存活状态和相邻连接，碰撞体归属由随后的固定步重建。发射工具在相机移动后用 `TransformHelper` 读取当前层级位姿，将请求排队供固定步消费。[工具输入](../src/interaction/input.rs) · [命中与删除](../src/interaction/damage.rs) · [表面距离](../src/interaction/selection.rs) · [插件固定步](plugin.md#固定步)

预破碎边线来自合并重合顶点后的源网格折边与边界，省略共面的三角化对角线。开关启用时在变换传播后绘制，保留场景的深度遮挡。[边线提取](../src/debug/edges.rs) · [边线调度](../src/debug/mod.rs)

### 暂停菜单

菜单开启时暂停 Bevy 虚拟时钟并释放鼠标。**Resume** 恢复游戏和先前的鼠标捕获状态，**Quit** 退出。**Reload** 用独立的 Bevy 类型注册表读取新设置，先在隐藏状态加载候选建筑。候选就绪后替换当前建筑，清理旧撞击物和粒子，重置相机并应用各开关，然后恢复游戏。切换时触发 `ResetProjectiles`，由 Observer 清空待发射请求、接触工况和计数。读取或解析设置出错、场景路径无效或建筑加载失败时，菜单显示错误，保留当前建筑及设置。[菜单输入](../src/menu/input.rs) · [场景重载](../src/menu/reload.rs) · [撞击状态重置](../src/projectiles/launch.rs)

桌面暂停菜单空闲时使用 Winit 低功耗模式，等待窗口事件或约 100 ms 的刷新间隔。窗口交互可提前唤醒，移动鼠标经过其他窗口不会触发原始设备事件更新。开始加载候选场景和恢复游戏时还原原有的前台、后台更新模式。无窗验收使用独立的运行器。[窗口刷新](../src/menu/view.rs) · [暂停与重载回归](../src/menu/tests.rs)

## 断面材质

GLB 保留源碎块网格。制作时，完整覆盖于规范接触面内的源面使用 `fracture` 角色，局部覆盖的面保留 `exterior` 角色。运行时为后者计算每个源三角形实际相交的有限接触多边形，并在同一片元着色中让接触区使用相应材料的断面颜色、微法线、粗糙度和金属度，其余区域绘制外表面网格。原有表面的深度、阴影、预通道和剔除路径适用于整个三角形。[GLB 材质契约](../tools/blender/ASSET_FORMAT.md) · [接触遮罩](../src/contact_mask/mod.rs) · [表面着色器](../assets/shaders/building_surface.wesl)

材质在建筑初始姿态的米制坐标采样。`UV0.xy`、`UV1.x` 保存初始位置，使相邻块上的网格相位连续，并随碎块平移和旋转。外表面网格的细线和粗线间距分别为 0.2 与 1 m，目标线宽分别为 0.8 与 1.8 px。片元着色器在材质分支前计算导数，用于抗锯齿、远处淡出，以及将断面微法线映射到当前姿态。[表面材质](../src/material/mod.rs) · [着色器](../assets/shaders/building_surface.wesl)

接触遮罩按 40 µm 平面容差筛选有实际重叠的凸多边形，片元用相对多边形原点的半空间测试判断接触，边判定余量为 0.5 µm。`UV1.y` 的 `-1` 标记完整断面，`0` 表示无候选的外表面，正整数是小于 `2^20` 的候选列表索引。带候选的网格展开索引顶点，保留源三角形位置及法线。多边形和候选集合去重后放入资产共享的只读 GPU 缓冲，收到破坏资产的修改或移除事件时，派生遮罩网格、图元合并记录和缓冲一起失效。下次实例化会按新几何重新判断是否可合并，已有实例继续持有自己的网格。[遮罩多边形](../src/contact_mask/polygons.rs) · [遮罩资源缓存](../src/scene/geometry_cache.rs)

碎块只有依次排列的外表面和断面两个图元、两者都是兼容的不透明材质且顶点布局相同时，实例化将两组原始三角形放入同一个显示网格，共用实体、材质和热力图标签。每块仍能独立移动和隐藏。拾取、碰撞和断裂边缘继续使用原始几何。多材质、混合透明或布局不兼容的资产保留独立图元，此时完整断面的派生网格以源网格和初始变换为缓存键，源网格移除时释放其缓存。[图元装配](../src/scene/instance.rs) · [初始坐标与网格合并](../src/material/surface_mesh.rs) · [合并回归](../src/material/tests.rs)

![矩形楼破口的浅色粗糙断面与周围灰色外墙网格](images/fracture-closeup.webp)

## 破坏特效与边带

`BreakBurst` 记录命中位置、材料、删除体积和实际暴露面积。每次最多保留 256 个发射三角形，[点击破坏](../src/interaction/damage.rs)优先保留离命中点近的三角形，[断键反馈](../src/interaction/feedback.rs)保留面片遍历顺序。即时粉爆与主碎屑从命中位置发射，扩散烟尘与边缘落灰按保留的三角形面积取样并使用其法线。发射使用[确定性种子](../src/seed.rs)，密度随距离及投影面积变化。新冲击在容量不足时可淘汰已有粒子，同层同龄时优先淘汰后发射的粒子。[特效发射](../src/vfx/emission.rs)

| 层级 | 单次近景基础数量 | 该层上限 |
| --- | ---: | ---: |
| 即时粉爆 | 8 | 96 |
| 主碎屑 | 8 | 96 |
| 扩散烟尘 | 24 | 320 |
| 边缘落灰 | 24 | 128 |

总粒子预算为 640。只有启用特效并收到新的 `BreakBurst` 时才统计现有粒子用于分配预算。关闭特效时仍消费并计数，重新开启后不会重放。

主碎屑复用八种不规则网格，属于表现效果。动画系统复用候选列表，每帧最多执行 48 次 Avian 球体扫掠。尚未发射、已过期或已静止的碎屑不占用查询预算。超出预算时按发射序号轮转，下一帧从上次未获预算的首个序号继续，跳过期间退役的碎屑。[碎屑动画](../src/vfx/simulation.rs) · [轮转回归](../src/vfx/tests.rs)

烟尘共用一个材质、一张含四套八帧动画的程序图集和一个 GPU 缓冲。544 个活动槽位用 `MeshTag` 定位每粒子 64 字节的数据，另有一行用于预热。发射时写入完整参数，动画仅在有活动烟尘时更新缓冲，退役后回收槽位。烟尘着色包含主光响应、近相机淡出以及可通过 `soft_particles` 独立关闭的深度交界淡出。[粒子预算](../src/vfx/mod.rs) · [特效发射](../src/vfx/emission.rs) · [特效资源](../src/vfx/assets.rs) · [烟尘着色器](../assets/shaders/dust.wesl)

规范接触区域在邻块删除时给存活侧生成边带，在两端仍存活的连接断开时给两侧生成。边带是附在碎块上的闭合显示几何。接触补丁和规范端点决定崩口轮廓的种子，使轮廓与端点遍历和删除顺序无关。安全凸出深度取 20 mm 与局部厚度的 8% 中较小者。全场共享 180,000 三角形的预算。与相机距离大于 28 m 时隐藏，小于 24 m 时恢复。边带的生成和隐藏只影响显示。[边带构造](../src/fracture_detail/rims.rs) · [崩口轮廓](../src/rim_profile/mod.rs) · [边带预算与距离](../src/scene/details.rs)

资产实例共享接触与边带源数据，每栋建筑根据自身碎块的存活与断键状态显示边带。`RefreshDamageDetails` 标记在点击后的同一次 `Update` 或分簇后的下一次 `Update` 消费。系统从碎块子实体中寻找 `DamageDetail`，按 `BuildingInstance.scene_slot` 顺序分配全场预算，重载候选排在当前建筑之后。多栋建筑同时参与分配时，为每栋指定独立且稳定的场景序号。边带缓存按[共享面片几何](bevy_ecs/data.md#数据归属)区分版本，刷新过程中只读取结构状态。[刷新调度](../src/scene/mod.rs) · [刷新回归](../src/scene/tests.rs)

## 受力诊断

![静态和撞击等效连接内力供热力图与局部详查使用，真实接触冲量单独进入详查面板](images/force-diagnostics.svg)

按 `9` 开启热力图后，源网格使用相邻有效连接的最高承载率着色。没有有效值或低于 50% 时为原色，50% 至低于 100% 为琥珀色，100% 及以上为红色。档位变化时更新网格的 `MeshTag`，由源材质混色并保留深度遮挡。视图默认关闭，关闭时清空样本和着色。采样共用正常结构求解的输出，开启采样时按同一规则判定断裂。[受力绘制](../src/force_debug/drawing.rs) · [撞击采样](../src/projectiles/dynamic_impact.rs)

| 数据 | 来源和单位 | 有效条件 |
| --- | --- | --- |
| 静态 $F$、$M$ | 当前自重和外载的连接合力与关于父连接中心的合矩，单位 N、N·m | 实例、外载、设置和局部重力与缓存输入相符，连接有效，两端存活且同属一个静态簇 |
| 撞击等效 $F$、$M$ | 通过数值平衡及约束反力检查的动态簇解，标签 `Impact J/10 ms`，单位 N、N·m | 最长 0.7 个模拟秒，仍为同一未锚定动态簇，成员及建筑实例的连接状态签名一致 |
| 实际接触冲量 $J$ | Avian 合格碰撞流形中接触点的正法向冲量，单位 N·s | 最长 1 个模拟秒，受载碎块仍存活 |
| 承载率 $U$ | 对应连接的各面片应力与材料强度比值的最大值，无量纲 | 使用对应内力的有效条件 |

`ForceSamples` 至多保存八个刚体各自最新的动态求解帧与 128 个接触点样本。簇分离、成员死亡或连接状态变化会令旧的动态内力失效。接触冲量可在内力失效后继续显示，直到自身到期或碎块被删除。[样本容量与有效期](../src/force_samples/mod.rs) · [接触冲量采样](../src/projectiles/contact.rs) · [承载与断裂](plugin.md#承载与断裂)

热力图打开、窗口聚焦且鼠标已捕获时，按住 `Alt` 可沿从近裁剪面出发的准星射线拾取最近的源表面。系统按当前渲染位姿查找三角形，射线能穿过实际窗洞，并受其他建筑表面和地面、刚性撞击物等可见碰撞体遮挡。不同碎块在相同深度命中时取消选择。拾取按资产和碎块 ID 按需缓存三角网格 BVH，用 Avian 的 `ColliderAabb` 做射线初筛。构建时过滤零面积三角形，归一化带符号的零并合并完全重复的顶点。缓存归拾取系统本地持有，资产修改或移除在同帧应用，详查关闭时也会处理事件。[拾取调度](../src/force_debug/mod.rs) · [射线与资产事件](../src/force_debug/picking.rs) · [拾取几何](../src/force_visibility/geometry.rs)

右上角面板按 $U$ 降序列出最多三条连接，同承载率按连接 ID 排序。面板显示力与力矩的大小及工况，单列当前碎块最大有效 $J$。首条连接的力非零时，从命中点画一支指向该端受力方向的箭头，长度取 0.35 m 与距射线原点距离的 12% 中较小者。松开 `Alt`、失焦或未命中时清除选择。[详查面板](../src/force_debug/hud.rs) · [箭头与样本选择](../src/force_debug/drawing.rs)

| 准星穿过窗洞拾取后方碎块 | 钢球撞击后的实际法向冲量 |
| --- | --- |
| ![准星穿过窗洞，面板显示后方碎块的连接载荷](images/window-load-inspection.webp) | ![钢球撞击后，面板单列所选碎块的接触冲量](images/contact-impulse.webp) |

## 验证入口

无窗 `controls` 和 `gameplay` 覆盖相机、鼠标捕获、工具和菜单重载。`material` 和 `contact` 检查随体材质、断面遮罩和深度遮挡。`smoke` 检查破坏反馈、粒子预算和回收。`force` 检查真实载荷着色、拾取、接触冲量和关闭后的清理。另有 Rust 回归覆盖局部破坏顺序、边带刷新与结构变更隔离、受力样本失效与真实窗洞遮挡。[无窗用例](testing.md#选择离屏用例) · [交互回归](../src/interaction/tests.rs) · [边带回归](../src/scene/tests.rs) · [受力回归](../src/force_debug/tests.rs) · [拾取回归](../src/force_visibility/tests.rs)
