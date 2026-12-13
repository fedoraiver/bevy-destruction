# 测试指南

按改动影响选择测试层级。仓库根目录的 Rust 检查和离屏验收命令见 [README](../README.md#验证)。

## 选择验证入口

| 改动范围 | 验证方法 |
| --- | --- |
| 清单校验、图连通性、应力计算等纯逻辑 | 用所属模块的测试验证边界和解析结果。保留数值夹具的输入几何与容差。[资产](../src/asset/tests.rs) · [结构图](../src/structure/tests.rs) · [弹性求解](../src/stress/tests.rs) |
| 组件关系、调度、接触或分簇行为 | 在最小 Bevy `App` 中安装所需插件和生产系统，按真实顺序推进时钟。断言系统消费时的组件、速度、质量或连接状态。[刚体簇](../src/physics/tests.rs) · [承载运行时](../src/stress_runtime/tests.rs) · [真实接触](../src/projectiles/tests.rs) |
| 玩家输入、相机、材质、特效或完整应用装配 | 运行匹配的离屏验收用例，读取验收报告、日志和必要的阶段截图。[无窗命令](../README.md#无窗验收) |
| Blender 导出、凸代理、GLB 或接触面格式 | 运行 Blender 测试，并用 Rust 资产测试验证运行时消费入口。[Blender 验证](../tools/blender/README.md) · [Rust 资产测试](../src/asset/tests.rs) |
| 文档 | 核对源码依据、参数和命令，检查相对链接、锚点与格式。 |

涉及逐帧与固定步交接时，按改动覆盖一帧内零次、一次或多次固定步。在状态应当可见的时点断言，避免补跑系统掩盖顺序问题。物理用例用模拟时间推进，性能测量使用墙钟时间。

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

Rust 插件和 Python SDK 的依赖声明都跟踪 `bevy-acceptance-test` 的 `master` 分支。Cargo 依据 `Cargo.lock` 构建，Python 在安装时解析分支。更新其中一端后，运行相关离屏用例核对两端兼容性。[Rust 依赖](../apps/acceptance/Cargo.toml) · [Python 需求](../scripts/acceptance/requirements.txt)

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

按[无窗验收](../README.md#无窗验收)准备 Python 环境和 Release 可执行文件。在仓库根目录运行下列命令，分别测量矩形楼静止、矩形楼单次点击移除墙体、矩形楼失去支撑后倒塌和庭院楼静止。用 `--scene` 可选择[六个内置场景](demo.md#内置场景)。`--damage` 与 `--collapse` 互斥，均使用矩形楼。常规验收矩阵不包含性能测量。

```powershell
$python = '.\tmp\acceptance-venv\Scripts\python.exe'
$acceptanceExe = 'target/release/bevy-destruction-acceptance.exe'
& $python scripts/acceptance/profile.py --exe $acceptanceExe
& $python scripts/acceptance/profile.py --exe $acceptanceExe --damage
& $python scripts/acceptance/profile.py --exe $acceptanceExe --collapse
& $python scripts/acceptance/profile.py --exe $acceptanceExe --scene courtyard
& $python -m unittest discover -s scripts/acceptance -p 'test_*.py'
```

性能用例以 1920×1080 连续离屏更新，场景就绪并预热至少 120 帧后采样约 3 秒。仅在无上限运行器中，`Last` 系统把每次更新的 `Time<Real>` 间隔写进可容纳 4096 帧的环形缓冲区。脚本在窗口两端读取帧序号，保留其间的连续帧和长帧。若数据被覆盖或时间无效，用例失败。[采样实现](../scripts/acceptance/profile.py) · [计时系统](../apps/acceptance/src/main.rs) · [统计回归](../scripts/acceptance/test_profile.py)

`--damage` 在采样开始后通过原生输入点击固定机位前的墙体。`--collapse` 在暂停固定步时按[倾倒用例](../scripts/acceptance/collapse.py)的几何规则保留一条偏侧支撑路径，移除其余首层支撑。采样从恢复模拟前一刻开始，涵盖拓扑重建和受力断裂，排除布置支撑所用的 BRP 请求。两类报告均保存移除数、特效与边带统计，倒塌报告还记录保留路径、移除 ID、过载断键数和撞击统计。对照性能时同时核对场景负载，倾倒运动和质量守恒由独立的 `collapse` 验收检查。

每次运行的 `summary.json` 列出负载类型（`idle`、`damage` 或 `collapse`）、帧率、样本数、P95、P99、每帧 CPU 用时和移除块数。详细报告 `profile-acceptance.json` 的 `wall_frame` 另含帧间隔的平均值、中位数和最大值，单位为毫秒。分位数取升序样本中向上取整的对应名次。`offscreen_fps` 等于 1000 除以平均帧间隔。它衡量无显示同步限制的离屏吞吐量，桌面帧率还受显示器和窗口呈现方式影响。`cpu_ms_per_frame` 用 psutil 读取游戏进程所有线程累计的用户态和内核态 CPU 时间差并除以帧数，可能超过单帧墙钟时间。采样边界有 BRP 往返和操作系统计时粒度带来的误差。建议在同一适配器、场景、画质及构建配置下交替重复测量，比较各轮中位数，同时检查长帧和删除数。

单独测量六个资产的结构求解可运行 `cargo test --locked -p bevy-destruction --lib profile_bundled_graphs -- --ignored --nocapture`。用例预先读取清单并准备自重载荷，输出每个场景的节点数、迭代数、残差、最大承载率和首次求解耗时，再分别报告 21 次分簇和结构求解的耗时中位数。计时受机器负载影响，常规回归只断言数值和物理结果。[求解回归](../src/stress/tests.rs)
