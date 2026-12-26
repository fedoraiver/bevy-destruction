# 无窗验收

需要 Python 3.11 或以上、Git 和支持 wgpu 离屏渲染的适配器。以下为 Windows PowerShell 命令。

```powershell
python -m venv tmp/acceptance-venv
.\tmp\acceptance-venv\Scripts\python.exe -m pip install -r scripts/acceptance/requirements.txt
cargo build --locked --release -p bevy-destruction-acceptance --features acceptance-test
$acceptanceExe = 'target/release/bevy-destruction-acceptance.exe'
.\tmp\acceptance-venv\Scripts\python.exe scripts/acceptance/run.py --exe $acceptanceExe
```

macOS 和 Linux 使用 `tmp/acceptance-venv/bin/python`，可执行文件省去 `.exe`。`run.py` 默认运行 `controls`、`gameplay` 和 17 个场景组合，结果位于 `output/acceptance/run-*/`。[用例与取证方式](#选择离屏用例)

```powershell
.\tmp\acceptance-venv\Scripts\python.exe scripts/acceptance/gameplay.py --exe $acceptanceExe
.\tmp\acceptance-venv\Scripts\python.exe scripts/acceptance/landing.py --exe $acceptanceExe
.\tmp\acceptance-venv\Scripts\python.exe scripts/acceptance/smoke.py --capture-replay --exe $acceptanceExe
```

`run.py baseline` 单独运行场景矩阵。单个套件使用脚本定义的场景配置，例如 `landing.py` 加载板式高楼，`smoke.py` 加载矩形楼。可在 `Scenario` 中设置单个用例的开关，例如 `Scenario("smoke", "rectangle", vfx=False)`。[用例定义](../../scripts/acceptance/run.py)

`--capture-replay` 额外保存冒烟用例的完整、破坏后和稳定后三个阶段截图。`--output` 指定输出目录，`--port` 指定 BRP 的本地端口。`--timeout` 以秒指定单次等待上限。各脚本的选项可通过 `--help` 查看。

## 选择离屏用例

| 独立脚本 | 主要覆盖 |
| --- | --- |
| [controls.py](../../scripts/acceptance/controls.py)、[gameplay.py](../../scripts/acceptance/gameplay.py) | 原生键鼠消息、飞行瞄准、点击破坏和发射撞击物。BRP 可用于布置初始相机，行为由实际输入触发。 |
| [smoke.py](../../scripts/acceptance/smoke.py) | 场景实例化、点击破坏、边带与粒子预算、烟尘回收及可选阶段回放。 |
| [physics.py](../../scripts/acceptance/physics.py)、[stress.py](../../scripts/acceptance/stress.py) | 失支撑、运动拆簇、质量与速度继承、休眠、自重和渐进断裂、刚球与方块。 |
| [landing.py](../../scripts/acceptance/landing.py)、[collapse.py](../../scripts/acceptance/collapse.py) | 大块落地后的内部断裂、成组残骸、质量守恒及力和力矩平衡，以及偏侧残余支撑引起的自然倾倒。 |
| [material.py](../../scripts/acceptance/material.py)、[contact.py](../../scripts/acceptance/contact.py)、[force.py](../../scripts/acceptance/force.py) | 材质随刚体运动、断面遮罩和深度遮挡，以及受力热力、详查和实际冲量。 |
| [profile.py](../../scripts/acceptance/profile.py) | 连续离屏运行中的帧耗时采样。 |

## 无窗装配与取证

`apps/acceptance` 启用 `acceptance-test` 后构建无窗可执行文件，并启用游戏库的同名特性以注册 BRP 所需的反射类型和观测统计。无窗入口复用生产插件和 `DemoSettings`，使用 1920×1080 的逻辑窗口、离屏渲染及 60 Hz 固定物理步。[无窗入口](../../apps/acceptance/src/main.rs) · [Cargo 特性](../../apps/acceptance/Cargo.toml) · [桌面设置](../player-guide.md#桌面设置)

Python 从仓库根目录启动子进程。每个用例先将场景和开关写入系统偏好目录的 `settings.toml`，再通过 BRP 核对实际加载值。子进程结束后恢复原文件的字节，原文件缺失时删除临时设置文件。失败及 `Ctrl+C` 中断的恢复流程由 Python 回归覆盖。汇总脚本依次执行各用例，同一用户的独立验收也共享设置文件。[汇总入口](../../scripts/acceptance/run.py) · [设置夹具](../../scripts/acceptance/settings_file.py) · [设置恢复回归](../../scripts/acceptance/test_settings_file.py)

脚本通过 BRP 查询生产 ECS、发送 Bevy 原生输入，并在观测到目标状态后截图。状态查询与截图分别处理，可能跨过应用更新。需要在同一道物理更新内取证时，使用 Rust 模块回归。每次运行的 `summary.json` 指向各用例的 `<suite>-acceptance.json`，后者记录场景设置、断言和证据，包括适用的日志与截图。`smoke --capture-replay` 将完整、破坏后和稳定后的三张截图另存为回放序列。[BRP 取证](../../scripts/acceptance/runtime.py) · [冒烟回放](../../scripts/acceptance/smoke.py)

调整离屏相机、运行方式或 Rust 与 Python 依赖时，按[验收插件接入与升级说明](../bevy_plugins/bevy-acceptance-test/README.md)核对两端兼容性。新增可观测字段时，参照[新增 BRP 观测与断言](../bevy_plugins/bevy-acceptance-test/usage.md)同步更新反射路径和脚本。

## 演示功能回归

无窗 `controls` 和 `gameplay` 覆盖相机、鼠标捕获、工具和菜单重载。`material` 和 `contact` 检查随体材质、断面遮罩和深度遮挡。`smoke` 检查破坏反馈、粒子预算和回收。`force` 检查真实载荷着色、拾取、接触冲量和关闭后的清理。另有 Rust 回归覆盖局部破坏顺序、边带刷新与结构变更隔离、受力样本失效与真实窗洞遮挡。[无窗用例](#选择离屏用例) · [交互回归](../../src/interaction/tests.rs) · [边带回归](../../src/scene/tests.rs) · [受力回归](../../src/force_debug/tests.rs) · [拾取回归](../../src/force_visibility/tests.rs)

场景专项见[落地断裂与失支撑](physics.md#落地断裂与失支撑)，耗时测量见[离屏性能](performance.md)。
