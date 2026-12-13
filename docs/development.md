# 开发规范

适用于建筑破坏插件、桌面入口和无窗验收入口。ECS 与物理 API 以工作区锁定的 Bevy `0.20.1`、Avian `0.8.0` 为准。[工作区依赖](../Cargo.toml)

## 工作区与应用入口

根 `Cargo.toml` 管理 workspace 与共用依赖。默认成员 `apps/game` 提供 `bevy-destruction` 桌面程序和游戏库，库通过 `#[path]` 引入仓库根 `src/` 的功能模块。`apps/acceptance` 依赖该库，使用 `acceptance-test` 特性构建 `bevy-destruction-acceptance`。[工作区清单](../Cargo.toml) · [游戏包](../apps/game/Cargo.toml) · [游戏库](../apps/game/src/lib.rs) · [验收包](../apps/acceptance/Cargo.toml)

游戏库的 `build_app()` 用内置的 `DemoSettings` 默认值装配桌面窗口和业务插件。桌面入口在此基础上安装 Bevy `SettingsPlugin`，读取用户设置并应用承载与特效开关。无窗入口单独装配引擎、设置和业务插件，使用逻辑窗口与离屏渲染。增加两种入口都需要的业务插件时，同步更新两处装配。[桌面装配](../apps/game/src/lib.rs) · [桌面启动](../apps/game/src/main.rs) · [无窗入口](../apps/acceptance/src/main.rs)

两个入口都在插件装配末尾调用 `configure_demo_schedules`。演示中有大量短系统和显式顺序约束，`PreUpdate`、`Update`、`PostUpdate`、`FixedFirst` 到 `FixedLast` 的五个固定调度及渲染子应用的 `Render` 各自在所属线程顺序执行，减少线程唤醒和同步开销。Bevy 任务池、渲染流水线和系统内部的并行工作仍然启用。独立使用业务插件时由宿主选择执行器。加入能并行执行的重型系统后，用相同构建和场景复测调度选择。[执行器配置](../apps/game/src/lib.rs) · [离屏性能](testing.md#离屏性能)

桌面和无窗程序都把启动工作目录下的 `assets/` 解析为绝对路径。Python 验收从仓库根目录启动子进程，Cargo 从 `apps/game` 运行游戏库测试。测试在运行时读取仓库资产时通过 `../../assets` 定位。`include_str!` 等编译期嵌入路径相对于声明所在的源码文件。移动读取资产的代码和夹具时，核对这两类路径。[Python 启动配置](../scripts/acceptance/run.py) · [测试资产入口](../src/test_fixtures.rs) · [编译期嵌入示例](../src/projectiles/tests.rs)

默认开发构建为 `bevy-destruction`、`avian3d` 和 `parry3d` 使用 `opt-level = 2`，以降低结构求解和碰撞开销，并保留开发构建的调试信息与断言。[开发构建配置](../Cargo.toml)

## 共享工作树构建缓存

在用户级 Cargo 配置 `$CARGO_HOME/config.toml` 的 `[build]` 下设置 `build-dir`，让主检出和所有新工作树共用同一个中间产物目录。Windows 默认配置文件为 `%USERPROFILE%\.cargo\config.toml`。以下示例使用 D 盘的缓存路径。已有共享目录配置时，可直接从新工作树运行常规 Cargo 命令。

```toml
[build]
build-dir = "D:/build-cache/cargo-build"
```

在各工作树根目录运行 `cargo metadata --locked --no-deps --format-version 1`。输出中的 `build_directory` 应为同一个路径，`target_directory` 应指向当前工作树的 `target/`，桌面与无窗验收的可执行文件构建后都保存在这里。工具链、目标平台、构建模式、特性和编译参数一致时，Cargo 会复用匹配的依赖产物。并行构建可能等待共享目录锁，直接运行 `cargo clean` 会清除共享缓存。[Cargo 目录配置](https://doc.rust-lang.org/cargo/reference/config.html#buildbuild-dir) · [Cargo 清理实现](https://doc.rust-lang.org/stable/nightly-rustc/src/cargo/ops/cargo_clean.rs.html)

如需确认缓存命中，在主检出构建后，从新工作树用相同参数执行 `cargo build --locked --verbose`。Cargo 会把命中的依赖标为 `Fresh`。[Cargo 构建缓存](https://doc.rust-lang.org/cargo/reference/build-cache.html)

对比不同源码版本的性能时，检查 `target/release/bevy-destruction-acceptance.d` 中本项目源码的路径，确认产物对应当前工作树。多份检出同时构建同名包时，可在各自的 PowerShell 会话中设置 `$env:CARGO_BUILD_BUILD_DIR = Join-Path $PWD 'target/cache'` 来隔离中间产物，再运行相同的 Release 构建命令。[离屏性能](testing.md#离屏性能)

## VS Code

工作区配置给 Rust Analyzer 的保存检查传入 `--jobs 2`，限制 Cargo 并行编译的内存峰值。VFS 包含仓库根目录，支持跳转到游戏库通过 `#[path]` 引入的共享源码。Rust Analyzer 文件扫描和 VS Code 文件监听都排除 `tmp/`、`target/` 和 `output/`。[工作区设置](../.vscode/settings.json)

## ECS 数据与实体关系

- 用 `Entity` 标识运行时实体，以组件组合表达状态和能力。无数据的角色可以用标记组件表示，例如 `RemovedChunk`。项目代码创建的运行时实体及子实体在创建时提供可辨认的 `Name`，系统通过组件、关系和查询过滤条件选择实体。[场景与碎块组件](../src/scene/mod.rs)
- 按数据职责、访问方式和生命周期组织组件。组件可提供构造、校验和本地计算方法。由系统读取其他实体、执行交互和写回结果。同一业务状态保留明确的数据来源，区分建筑初始位姿、Avian 当前物理位姿和用于显示的变换。[建筑实例](../src/scene/mod.rs) · [刚体簇重建](../src/physics/rebuild.rs)
- 运行时状态优先使用 Bevy 原生类型，按归属和生命周期选择。每个实体独立的状态用 `Component`，同一 `World` 中供多个系统共享的唯一状态用 `Resource`，单个系统私有的跨次运行状态用 `Local<T>`。由资产系统管理并按句柄共享的资产用 `Asset`。资产记录、求解快照、数值中间量等可以使用普通 Rust 类型。[建筑应力状态](../src/stress_runtime/mod.rs) · [受力样本资源](../src/force_samples/mod.rs) · [受力显示缓存](../src/force_debug/picking.rs) · [破坏资产](../src/asset/mod.rs)
- 优先复用工作区锁定版本中 Bevy 和 Avian 提供的组件、关系、查询、系统参数和几何类型。核对 API 的输入语义、执行阶段和结果可见时点。例如，传播前用 `TransformHelper` 读取当前层级位姿，通过 `ChildOf` 换属后由 Avian 更新 `ColliderOf`。[工具瞄准](../src/interaction/input.rs) · [刚体簇重建](../src/physics/rebuild.rs) · [拾取包围盒](../src/force_visibility/geometry.rs)
- 用 `ChildOf` 表达变换和显示层级，用 `ColliderOf` 表达 Avian 碰撞体的刚体归属。结构所有权用专用 `Relationship` 表达，建筑与连接使用 `BondOfBuilding`，连接与面片使用 `PatchOfBond`。Bevy 自动维护反向集合 `BuildingBonds` 和 `BondPatches`，两者都启用 `linked_spawn`。按清单查找或保持稳定遍历顺序时，业务索引应区分清单 ID 和当前 `World` 内的 `Entity`。显式维护索引的代码需要一并处理端点移除、重新归属和场景切换。[结构实体](../src/scene/mod.rs) · [碰撞体换属](../src/physics/rebuild.rs) · [场景切换](../src/menu/reload.rs)

## 调度、通信与命令

- 每帧或固定步执行的运行逻辑、跨实体交互及共享状态更新，优先用 Bevy `System` 表达，并注册到相应调度。系统用 `Query`、`Res`、`Commands` 等参数声明依赖，只对需要更新的数据请求可变访问。可用互斥过滤条件、拆分系统或 `ParamSet` 管理查询冲突。纯图算法和数值计算可以由系统调用普通函数完成。[承载系统](../src/stress_runtime/overload.rs) · [连通分量](../src/structure/mod.rs)
- 启动装配放在 `Startup`，逐次应用更新的输入和表现逻辑放在 `Update` 或 `PostUpdate`，固定步模拟使用 `FixedUpdate` 或 `FixedPostUpdate` 并读取 `Time<Fixed>`。每次应用更新可运行零次或多次固定步，物理逻辑使用固定步的实际经过时间。[插件装配](../apps/game/src/lib.rs) · [过载更新](../src/stress_runtime/overload.rs)
- 同一调度内的依赖通过 `.before()`、`.after()`、`.chain()` 或已配置相对顺序的 `SystemSet` 表达。`.in_set()` 只确定成员归属，插件安装和元组注册顺序不建立系统依赖。跨调度的数据交接按实际调度阶段安排。例如，过载求解先于刚体簇重建，Avian 物理完成后才读取接触冲量并更新断键状态。[过载调度](../src/stress_runtime/mod.rs) · [簇调度](../src/physics/mod.rs) · [撞击调度](../src/projectiles/mod.rs)
- 常规实体增删及组件结构变更使用 `Commands`，后续系统在延迟命令应用后才能读到它们。Bevy 默认会为有序系统的相关延迟操作安排同步点，自定义调度或同步配置需要单独核对。即刻换属、清理旧接触并重算质量的流程可以使用独占 `&mut World`，在读取后续状态前明确刷新相关变更。[簇重建与质量更新](../src/physics/rebuild.rs)
- 用注册的 `Message` 进行缓冲通信，例如破坏逻辑发布 `BreakBurst`，特效系统用 `MessageReader` 读取。需要触发式响应时使用 `Event` 或 `EntityEvent` 与 Observer。`World::trigger` 立即触发，`Commands::trigger` 随命令一起应用。必须跨系统停用期保留的请求使用组件、资源或明确管理的队列。[点击破坏](../src/interaction/damage.rs) · [破坏特效](../src/vfx/emission.rs)

## 场景装配与模块

- 用 `bsn!` 和 `spawn_scene` 声明适合组合的场景、UI、初始组件及子实体。运行时交互和逐帧更新放在系统或 Observer 中，动态计算的实体可用 `Commands` 或在必要时用 `World` 创建。[演示场景](../src/scene/setup.rs) · [撞击物生成](../src/projectiles/launch.rs)
- 按功能模块保持类型和系统的归属，需要初始化 ECS 数据或注册系统的功能通过 Plugin 封装装配。[桌面装配](../apps/game/src/lib.rs) · [无窗入口](../apps/acceptance/src/main.rs)
- 功能目录的 `mod.rs` 集中声明子模块、装配插件与导出接口。实现按职责平铺在同一目录，子模块默认私有。用直接重导出保留共享入口，移动系统时保留同一个函数和调度关系。受 BRP 或资产系统使用的反射类型保留原来的类型路径。小而集中的功能可保留单文件。常规单元测试和仅供测试使用的局部辅助函数放在同目录 `tests.rs`，由 `#[cfg(test)] mod tests;` 引入。[暂停菜单入口](../src/menu/mod.rs) · [撞击物入口](../src/projectiles/mod.rs) · [结构测试](../src/structure/tests.rs)
- 有独立业务含义的常量保留在负责该语义的模块，名称或注释注明单位与容差。注释解释调度、数值条件及生命周期等不易从代码读出的约束。优化缓存或存储前先测量，使用变更检测或条件运行时保留对连续模拟的覆盖。[撞击参数](../src/projectiles/mod.rs) · [应力缓存](../src/stress_runtime/overload.rs)

## 检查与验证

- 面向 `master` 的 PR、推送到 `master` 和手动触发均运行 Rust CI。共享 Rust 工作流检查格式、编译、Clippy 和测试。编译器规则对 `apps/game` 运行 `entity-names` 和 `named-fields`，要求生产代码创建的实体有 `Name`，单字段结构体使用描述用途的具名字段。[Rust CI](../.github/workflows/rust.yml) · [共享工作流说明](https://github.com/fedoraiver/bevy-cicd/blob/main/docs/workflows.md#bevy-编译器规则)
- 图、数值和资产校验优先通过对应模块测试验证。涉及真实接触、输入、渲染或应用装配的改动按影响范围运行相关无窗验收。文档改动核对源码、相对链接和命令。临时脚本、缓存及中间文件使用仓库忽略的 `tmp/`，验收产物使用相应流程的输出目录。[撞击测试](../src/projectiles/tests.rs) · [测试指南](testing.md) · [验证入口](../README.md#验证) · [忽略规则](../.gitignore)

## ECS 架构站点

工作区的 `[workspace.metadata.bevy-architecture]` 选择 `bevy-destruction`，游戏包的 `[package.metadata.bevy-architecture]` 指定无参数的 `build_app`。bevy-cicd 的共享启动器从仓库根目录调用该函数，待插件完成 `finish` 后导出主应用与渲染子应用的调度。调度快照记录该时点的系统、集合及顺序依赖，导出在运行 `Startup` 和应用循环之前结束。[工作区元数据](../Cargo.toml) · [游戏包元数据](../apps/game/Cargo.toml) · [共享调度快照](https://github.com/fedoraiver/bevy-cicd/blob/main/docs/ecs-diagrams/README.md#调度快照)

推送到 `master` 会运行 Architecture Pages。它合并 rustc 编译事实与调度快照生成站点，在同一次运行中校验并发布产物，再核对线上提交证明和首页哈希。架构生成、发布与 Rust CI 均引用 `bevy-cicd@main`，排查结果变化时可在 Actions 运行记录中核对使用的上游提交。[发布工作流](../.github/workflows/architecture-pages.yml) · [共享工作流说明](https://github.com/fedoraiver/bevy-cicd/blob/main/docs/workflows.md#生成并发布-ecs-架构图) · [在线 ECS 架构图](https://fedoraiver.github.io/bevy-destruction/)

## 文档维护

- 根 README 维护项目入口、运行和验证命令。按主题更新演示说明、资产制作和格式说明、插件说明、开发规范或测试指南。跨文档只保留理解当前主题所需的背景。[文档入口](../README.md#开发文档)
- 用当前行为解释接口、约束、调度和失败条件。更新或移动内容时一并检查入链、段落锚点和命令示例。
