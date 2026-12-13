# 测试指南

按改动影响选择测试层级。仓库根目录的 Rust 检查和离屏验收命令见 [README](../README.md#验证)。

交付时按验收条件报告实际执行的检查、观察结果、失败与复测、未验证事项及证据。使用 Issue 跟踪的任务在交付前写回[开发记录](issue-tracker.md#推进与交付)。例如无窗验收应注明场景、套件和报告位置，单独说明未覆盖的桌面行为。

## 选择验证入口

| 改动范围 | 验证方法 |
| --- | --- |
| 清单校验、图连通性、应力计算等纯逻辑 | 用所属模块的测试验证边界和解析结果。保留数值夹具的输入几何与容差。[资产](../src/asset/tests.rs) · [结构图](../src/structure/tests.rs) · [弹性求解](../src/stress/tests.rs) |
| ECS 生命周期、执行顺序、接触或分簇行为 | 按[验证 ECS 行为](#验证-ecs-行为)选择 `World`、单次 `System`、`Schedule` 或最小 `App`，在消费方读取时断言结果。 |
| 玩家输入、相机、材质、特效或完整应用装配 | 运行匹配的离屏验收用例，读取验收报告、日志和必要的阶段截图。[无窗命令](../README.md#无窗验收) |
| Blender 导出、凸代理、GLB 或接触面格式 | 运行 Blender 测试，并用 Rust 资产测试验证运行时消费入口。[Blender 验证](../tools/blender/README.md) · [Rust 资产测试](../src/asset/tests.rs) |
| 文档 | 核对源码依据、参数和命令，检查相对链接、锚点与格式。迁移 [ADR](adr/README.md#迁移替代与归档) 时还要检查文件名、阶段目录、文件头、双向引用和归档永久链接。 |

## 验证 ECS 行为

| 要证明的行为 | 最小验证范围 | 本项目的断言 |
| --- | --- | --- |
| 归属与清理 | 在 `World` 中创建共享资产的两个实例，检查来源、反向集合与销毁结果 | [场景测试](../src/scene/tests.rs)确认连接与面片随所属建筑清理，另一建筑的几何仍可用。 |
| 目标订阅与事件传播 | 最小 `App` 需注册 `PointerTraversal` 查询的 `Window` 类型。运行 `Startup` 后对按钮子标签触发 `PointerClick` | [菜单测试](../src/menu/tests.rs)核对三个按钮各自的 `Observer` 名称和目标、主键与次键的区别，以及销毁按钮并应用命令后的清理结果。 |
| 变更检测、排序与缓存失效 | 对比连续更新中的变更版本和网格内容 | [相机测试](../src/camera/tests.rs)检查捕获状态稳定时的变更版本。[边带测试](../src/scene/tests.rs)反转建筑创建顺序验证预算分配，另让同一资产 ID 的新旧几何并存，关闭细节后检查最后一份缓存也会释放。 |
| 材质与特效参数 | 用纯计算核对分类、随机序列和着色参数，再运行离屏用例 | [材质分类](../src/material/tests.rs)覆盖别名和回退值，[烟尘参数](../src/dust_material/tests.rs)核对随时间更新的字段，[特效发射](../src/vfx/tests.rs)检查发射顺序、预算和禁用期间的消息消费。 |
| 单次操作的直接结果 | [单独运行 System](bevy_ecs/reference.md#手动查询与运行-system)，避免额外推进模拟 | [拆簇回归命令](bevy_plugins/avian3d/usage.md#用最小-app-验证一次拆簇)在重建结束时检查换属、质量与速度。 |
| 同一次更新中的顺序与可见性 | 在最小 `App` 中注册生产 `System` 与必要前序，运行目标 `Schedule` | [发射测试](../src/projectiles/tests.rs)先用 `app.update()` 建立旧位姿基线，再单独运行 `Update`，在下一次位姿传播前核对发射方向。另一个用例检查重置后同次更新的新请求仍在队列中。 |
| 跨步缓存、渐进断裂与接触 | 安装相关 `Plugin`，用 `TimeUpdateStrategy::ManualDuration` 控制 `App::update` | [承载回归](../src/stress_runtime/tests.rs)比较不同步长下的断裂时间，[接触回归](../src/projectiles/tests.rs)检查实际碰撞后的断键。 |

涉及逐帧与固定步交接时，按改动覆盖一帧内零次、一次或多次固定步。核对[数据保留方式](bevy_ecs/communication.md#按消费时机选择)和[同步点](bevy_ecs/scheduling.md#command-的生效时机)，避免补跑 `System` 或额外调用 `flush` 掩盖顺序问题。物理用例用模拟时间推进，性能测量使用墙钟时间。

Rust 模块测试共用双支点混凝土梁夹具，可在测试 `World` 中生成梁、拆除单侧支点并检查固定步内的受力和断裂。固定的 v2 窄支撑夹具保留独立的受损连接图，便于验证求解器而不受正式场景重新分块影响。[梁夹具](../src/test_fixtures.rs) · [窄支撑夹具](../src/stress/fixtures/README.md) · [应力测试](../src/stress_runtime/tests.rs)

## 选择离屏用例

| 独立脚本 | 主要覆盖 |
| --- | --- |
| [controls.py](../scripts/acceptance/controls.py)、[gameplay.py](../scripts/acceptance/gameplay.py) | 原生键鼠消息、飞行瞄准、点击破坏和发射撞击物。BRP 可用于布置初始相机，行为由实际输入触发。 |
| [smoke.py](../scripts/acceptance/smoke.py) | 场景实例化、点击破坏、边带与粒子预算、烟尘回收及可选阶段回放。 |
| [physics.py](../scripts/acceptance/physics.py)、[stress.py](../scripts/acceptance/stress.py) | 失支撑、运动拆簇、质量与速度继承、休眠、自重和渐进断裂、刚球与方块。 |
| [landing.py](../scripts/acceptance/landing.py)、[collapse.py](../scripts/acceptance/collapse.py) | 大块落地后的内部断裂、成组残骸、质量守恒及力和力矩平衡，以及偏侧残余支撑引起的自然倾倒。 |
| [material.py](../scripts/acceptance/material.py)、[contact.py](../scripts/acceptance/contact.py)、[force.py](../scripts/acceptance/force.py) | 材质随刚体运动、断面遮罩和深度遮挡，以及受力热力、详查和实际冲量。 |
| [profile.py](../scripts/acceptance/profile.py) | 连续离屏运行中的帧耗时采样。 |

### 无窗装配与取证

`apps/acceptance` 启用 `acceptance-test` 后构建无窗可执行文件，并启用游戏库的同名特性以注册 BRP 所需的反射类型和观测统计。无窗入口复用生产插件和 `DemoSettings`，使用 1920×1080 的逻辑窗口、离屏渲染及 60 Hz 固定物理步。[无窗入口](../apps/acceptance/src/main.rs) · [Cargo 特性](../apps/acceptance/Cargo.toml) · [桌面设置](demo.md#桌面设置)

Python 从仓库根目录启动子进程。每个用例先将场景和开关写入系统偏好目录的 `settings.toml`，再通过 BRP 核对实际加载值。子进程结束后恢复原文件的字节，原文件缺失时删除临时设置文件。失败及 `Ctrl+C` 中断的恢复流程由 Python 回归覆盖。汇总脚本依次执行各用例，同一用户的独立验收也共享设置文件。[汇总入口](../scripts/acceptance/run.py) · [设置夹具](../scripts/acceptance/settings_file.py) · [设置恢复回归](../scripts/acceptance/test_settings_file.py)

脚本通过 BRP 查询生产 ECS、发送 Bevy 原生输入，并在观测到目标状态后截图。状态查询与截图分别处理，可能跨过应用更新。需要在同一道物理更新内取证时，使用 Rust 模块回归。每次运行的 `summary.json` 指向各用例的 `<suite>-acceptance.json`，后者记录场景设置、断言和证据，包括适用的日志与截图。`smoke --capture-replay` 将完整、破坏后和稳定后的三张截图另存为回放序列。[BRP 取证](../scripts/acceptance/runtime.py) · [冒烟回放](../scripts/acceptance/smoke.py)

调整离屏相机、运行方式或 Rust 与 Python 依赖时，按[验收插件接入与升级说明](bevy_plugins/bevy-acceptance-test/README.md)核对两端兼容性。新增可观测字段时，参照[新增 BRP 观测与断言](bevy_plugins/bevy-acceptance-test/usage.md)同步更新反射路径和脚本。

### 落地断裂与失支撑

板式高楼的 `landing.py` 用例先移除下半部，确认上半部连成一个动态簇并完整下落，再检查接地、内部断键、成组残骸、质量守恒和动态载荷平衡。用例保存完整、自由落体、接地和断裂四个阶段的截图。[板式高楼清单](../assets/buildings/highrise_slab.destruction.json) · [离屏落地用例](../scripts/acceptance/landing.py)

对应的 Rust 回归额外检查分离出同时含有楼板和墙体的连通簇，以及接触层以上的内部断键。需要记录接触求解前速度、断键面片和事件状态时，可在 PowerShell 中运行以下命令。[落地回归](../src/projectiles/tests.rs)

```powershell
$env:DESTRUCTION_LANDING_TRACE = '1'
cargo test --locked -p bevy-destruction dropped_upper_tower_fractures_on_ground_contact -- --nocapture
Remove-Item Env:DESTRUCTION_LANDING_TRACE
```

矩形楼的 `collapse.py` 用例按当前几何及连接图选取一条偏侧支撑路径，移除其余首层支撑。验收检查载荷导致的断键、上部成组倾倒、残余支撑与接触、保留质量和剩余结构的自重平衡。`damage.json` 保存保留支撑路径、移除碎块 ID 和预期保留质量。[倾倒用例](../scripts/acceptance/collapse.py)

| 完整楼体 | 保留偏侧窄支撑 | 上部成组倾倒 |
| --- | --- | --- |
| ![首层支撑完整的矩形楼](images/rectangle-intact.webp) | ![移除大部分首层支撑后的矩形楼](images/rectangle-narrow-support.webp) | ![上部保持成组并开始倾转](images/rectangle-tipping.webp) |

### 离屏性能

`profile.py` 单独启动连续更新的离屏运行器。场景就绪后，脚本通过 BRP 读取 Bevy 虚拟时钟，收集 30 个不同更新的帧间隔，并单独记录采样经过的墙钟时间。报告记录平均值、中位数、最大值及按平均帧间隔换算的离屏帧率。比较结果时使用相同场景、构建配置、渲染设置和适配器。[性能用例](../scripts/acceptance/profile.py)
