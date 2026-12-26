# 测试指南

交付时按验收条件报告实际执行的检查、观察结果、失败与复测、未验证事项及证据。使用 Issue 跟踪的任务在交付前写回[开发记录](../issue-tracker.md#推进与交付)。例如无窗验收应注明场景、套件和报告位置，单独说明未覆盖的桌面行为。

## 四个测试层级

测试层级取决于验证范围。

- **单元测试**：验证纯函数或局部行为。
- **集成测试**：验证组件、系统或插件之间的交互。
- **系统测试**：通过公开输入与输出验证完整业务或工具管线；也可以无窗口运行。
- **验收测试**：按需求和可观察结果确认行为，可驱动的客观条件通过应用验收构建检查，主观评价由用户执行。

## 选择验证入口

| 改动范围 | 验证方法 |
| --- | --- |
| 清单校验、图连通性、应力计算等纯逻辑 | 用所属模块的测试验证边界和解析结果。保留数值夹具的输入几何与容差。[资产](../../src/asset/tests.rs) · [结构图](../../src/structure/tests.rs) · [弹性求解](../../src/stress/tests.rs) |
| ECS 生命周期、执行顺序、接触或分簇行为 | 按[验证 ECS 行为](#验证-ecs-行为)选择 `World`、单次 `System`、`Schedule` 或最小 `App`，在消费方读取时断言结果。 |
| 玩家输入、相机、材质、特效或完整应用装配 | 运行匹配的离屏验收用例，读取验收报告、日志和必要的阶段截图。[无窗命令](app-acceptance.md#无窗验收) |
| [桌面动态链接构建](../development.md#动态链接开发构建) | 在 Windows MSVC 上运行 `cargo bevy-run --locked`，确认窗口创建且默认设置下日志出现 `Instantiated rectangle`。在 Visual Studio 开发者终端运行 `dumpbin /dependents target/bevy-dev/bevy-destruction.exe`，确认依赖列表包含 `bevy_dylib.dll`。 |
| Blender 导出、凸代理、GLB 或接触面格式 | 运行 Blender 测试，并用 Rust 资产测试验证运行时消费入口。[Blender 验证](../assets/blender.md) · [Rust 资产测试](../../src/asset/tests.rs) |
| 文档 | 核对源码依据、参数和命令，检查相对链接、锚点、格式及 Mermaid 语法。迁移 [ADR](../adr/README.md#迁移替代与归档) 时还要检查文件名、阶段目录、文件头、双向引用和归档永久链接。 |

## 验证 ECS 行为

| 要证明的行为 | 最小验证范围 | 本项目的断言 |
| --- | --- | --- |
| 归属与清理 | 在 `World` 中创建共享资产的两个实例，检查来源、反向集合与销毁结果 | [场景测试](../../src/scene/tests.rs)确认连接与面片随所属建筑清理，另一建筑的几何仍可用。 |
| 资产加载与建筑发布 | 在最小 `App` 中运行资产加载和实例化，读取加载状态与实体索引 | [资产测试](../../src/asset/tests.rs)验证清单、连接面片与 GLB 的校验结果。[场景测试](../../src/scene/tests.rs)检查建筑发布后的索引、失败时不发布实例，以及透明断面保留独立图元并复用变换后的网格。 |
| 目标订阅与事件传播 | 最小 `App` 需注册 `PointerTraversal` 查询的 `Window` 类型。运行 `Startup` 后对按钮子标签触发 `PointerClick` | [菜单测试](../../src/menu/tests.rs)核对三个按钮各自的 `Observer` 名称和目标、主键与次键的区别，以及销毁按钮并应用命令后的清理结果。 |
| 暂停与重载 | 读取临时配置，运行菜单的 `Update`，按候选建筑状态推进并读取更新结果 | [菜单测试](../../src/menu/tests.rs)验证坏配置时保留原场景、配置修正后暂存隐藏候选，以及发布场景后清理撞击物和待发射请求。用例也检查暂停、鼠标捕获和软粒子的深度预通道切换。 |
| 工具栏与操作输入 | 在带 `AssetPlugin` 和 `ScenePlugin` 的最小 `App` 中启动工具栏，再读取更新后的界面与操作请求 | [交互测试](../../src/interaction/tests.rs)核对快捷键高亮、同次切换并发射立方体，以及恢复捕获后沿视口中心发出的删除射线。 |
| 应用装配与首次分簇 | 安装 `DemoPlugin`，用逻辑窗口和固定的模拟步长推进，关闭渲染后端 | [游戏库测试](../../apps/game/src/tests.rs)在默认建筑发布时检查相机已取景，并在下一固定步核对刚体簇覆盖所有碎块。 |
| 变更检测、排序与缓存失效 | 对比连续更新中的变更版本、网格和可见性 | [相机测试](../../src/camera/tests.rs)检查捕获状态稳定和无输入时的变更版本。[边带测试](../../src/scene/tests.rs)验证预算分配、缓存退役及 24–28 m 之间维持原显隐状态。[表面网格回归](../../src/scene/tests.rs)用 `AssetEvent::Modified` 模拟版本更新，检查新旧实例的图元合并结果。 |
| 受力诊断与预破碎边线 | 在最小 `App` 运行诊断插件，读取网格标签、面板与 Gizmo 缓冲 | [受力测试](../../src/force_debug/tests.rs)核对高承载率优先、拾取失效时隐藏详查，以及无效内力与有效接触冲量同时出现时的显示。[边线测试](../../src/debug/tests.rs)覆盖可见边线的世界坐标、宽索引和错误网格诊断。 |
| 材质与特效参数 | 用纯计算与资产测试核对着色参数和资源绑定，再运行离屏用例 | [建筑材质](../../src/material/tests.rs)验证缓存释放、回退缓冲及着色器路径，[烟尘材质](../../src/dust_material/tests.rs)核对图集、实例数据和年龄更新。[特效回归](../../src/vfx/tests.rs)检查投影面积如何影响烟尘预算、退化表面的发射回退、延迟写入与碎屑扫掠轮转。 |
| 单次操作的直接结果 | [单独运行 System](../bevy_ecs/reference.md#手动查询与运行-system)，避免额外推进模拟 | [拆簇回归命令](../bevy_plugins/avian3d/usage.md#用最小-app-验证一次拆簇)在重建结束时检查换属、质量与速度。 |
| 同一次更新中的顺序与可见性 | 在最小 `App` 中注册生产 `System` 与必要前序，运行目标 `Schedule` | [发射测试](../../src/projectiles/tests.rs)先用 `app.update()` 建立旧位姿基线，再单独运行 `Update`，在下一次位姿传播前核对发射方向。另一个用例检查重置后同次更新的新请求仍在队列中。 |
| 跨步缓存、渐进断裂与接触 | 安装相关 `Plugin`，用 `TimeUpdateStrategy::ManualDuration` 控制 `App::update` | [承载回归](../../src/stress_runtime/tests.rs)比较不同步长下的断裂时间，并验证建筑资产恢复后能求解。[撞击回归](../../src/projectiles/tests.rs)核对落地采样、弹性求解失败后的局部断裂、过期载荷清理及请求跨步预算。 |

涉及逐帧与固定步交接时，按改动覆盖一帧内零次、一次或多次固定步。核对[数据保留方式](../bevy_ecs/communication.md#按消费时机选择)和[同步点](../bevy_ecs/scheduling.md#command-的生效时机)，避免补跑 `System` 或额外调用 `flush` 掩盖顺序问题。物理用例用模拟时间推进，性能测量使用墙钟时间。

## 常规 Rust 检查

从仓库根目录运行常规 Rust 检查。CI 还会对游戏包运行实体命名和具名字段规则。[Rust CI 配置](../../.github/workflows/rust.yml)

```powershell
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
```

## 本地 Rust 源码覆盖率

用 PowerShell 7 从仓库根目录运行。先为当前 Rust 工具链安装 LLVM 工具，切换工具链后也要安装对应版本。[Rust 插桩覆盖率](https://doc.rust-lang.org/rustc/instrument-coverage.html)

```powershell
rustup component add llvm-tools
pwsh -NoProfile -File scripts/coverage.ps1
```

脚本按默认的静态链接测试配置为 `bevy-destruction` 的库测试插桩，在 `apps/game/` 执行测试以便读取仓库资产。覆盖率构建产物可在 `tmp/coverage/target/` 复用，每次运行的计数和报告独立保存在 `tmp/coverage/run-*/`。`summary.txt` 汇总行、函数和区域覆盖率，`html/index.html` 可逐文件查看执行次数，`tests.log` 保存测试标准输出。

行覆盖率是已有执行计数的可执行行占已统计可执行行的比例。统计范围为库测试目标中有覆盖率映射的 `src/` 与 `apps/game/src/` 源码，排除 `tests.rs`、`*_tests.rs`、`test_fixtures.rs` 和测试场景目录 `src/catalog/`。生产文件内映射到测试辅助代码的行也会计入。比较结果时使用相同的工具链、平台、编译配置和过滤范围。[LLVM 覆盖率报告](https://llvm.org/docs/CommandGuide/llvm-cov.html)

桌面入口与离屏验收程序分别按[验证入口](#选择验证入口)执行。覆盖率用于本地诊断，测试结果仍按各自的断言和验收条件判定。

## 专项验证

- [无窗验收](app-acceptance.md)记录命令、用例选择和取证方式。
- [破坏物理](physics.md)记录拆簇、落地断裂与失支撑的回归。
- [离屏性能](performance.md)记录帧间隔、CPU 用时和结构求解的测量方法。
- [Blender 验证](../assets/blender.md#验证)覆盖制作、导出和安装。
