# 开发规范

本页说明工作区、应用入口、代码组织和验证流程。ECS 设计与实现约定见 [Bevy ECS 开发规范](bevy_ecs/README.md)。接入物理或无窗验收功能时，按[外部插件指南](bevy_plugins/README.md)核对 [Cargo.lock](../Cargo.lock) 锁定的版本和实际启用的特性。

## 开工与交付

按[领域文档读取约定](domain.md)找到任务涉及的契约。修改代码、依赖或构建配置前，先查[相关工单](issue-tracker.md#开发记录)，核对已有决定和验收条件。实现过程中把影响范围或验收的决定写回工单，包括值得追溯的功能移除原因。涉及长期架构选择时，按[ADR 规则](adr/README.md)记录取舍。

有对应 Issue 时，交付前将实际验证结果写回工单。无需独立跟踪时，在交付报告中说明结果。可重复使用的检查方法维护在[测试指南](testing.md)及相应主题文档。

## 工作区与应用入口

根 `Cargo.toml` 管理 workspace 与共用依赖。默认成员 `apps/game` 提供 `bevy-destruction` 桌面程序和游戏库，库通过 `#[path]` 引入仓库根 `src/` 的功能模块。`apps/acceptance` 依赖该库，使用 `acceptance-test` 特性构建 `bevy-destruction-acceptance`。[工作区清单](../Cargo.toml) · [游戏包](../apps/game/Cargo.toml) · [游戏库](../apps/game/src/lib.rs) · [验收包](../apps/acceptance/Cargo.toml)

[游戏库](../apps/game/src/lib.rs)在 `demo_engine_plugins(window)` 中配置引擎和资产根目录，在 `DemoPlugin` 中设置 60 Hz 固定步、背景色和共用业务插件。增加两个入口都需要的业务插件时，只改 `DemoPlugin` 的注册列表。

| 入口 | 装配顺序与设置来源 |
| --- | --- |
| [架构导出](#ecs-架构站点) | `build_app()` 装配桌面窗口和 `DemoPlugin`，使用内置默认值，不读取用户设置。 |
| [桌面启动](../apps/game/src/main.rs) | 在 `build_app()` 返回后安装 [DemoSettingsPlugin](../src/settings.rs)，读取用户设置并应用承载与特效开关。 |
| [无窗验收](../apps/acceptance/src/main.rs) | 先安装验收插件和运行器，再配置逻辑窗口、禁用 `WinitPlugin` 并注册相机所需组件。依次安装 `DemoSettingsPlugin` 和 `DemoPlugin`，让业务插件初始化时保留验收设置。 |

`DemoPlugin` 在装配业务插件后统一调用 `configure_demo_schedules`。演示中有大量短系统和显式顺序约束，`PreUpdate`、`Update`、`PostUpdate`、`FixedFirst` 到 `FixedLast` 的五个固定调度及渲染子应用的 `Render` 各自在所属线程顺序执行，减少线程唤醒和同步开销。Bevy 任务池、渲染流水线和系统内部的并行工作仍然启用。系统之间的先后关系仍需[显式声明](bevy_ecs/scheduling.md#声明依赖)。独立使用业务插件时由宿主选择执行器。加入能并行执行的重型系统后，用相同构建和场景复测调度选择。[执行器配置](../apps/game/src/lib.rs) · [离屏性能](testing.md#离屏性能)

`DemoPlugin` 仅在已安装 `WinitPlugin` 时向 `Last` 注册[暂停菜单刷新](demo.md#暂停菜单)。无窗入口自行选择运行器，只有[性能用例](testing.md#离屏性能)会注册帧间隔采样。

桌面和无窗程序都把启动工作目录下的 `assets/` 解析为绝对路径。Python 验收从仓库根目录启动子进程，Cargo 从 `apps/game` 运行游戏库测试。测试在运行时读取仓库资产时通过 `../../assets` 定位。`include_str!` 等编译期嵌入路径相对于声明所在的源码文件。移动读取资产的代码和夹具时，核对这两类路径。[Python 启动配置](../scripts/acceptance/run.py) · [测试资产入口](../src/test_fixtures.rs) · [编译期嵌入示例](../src/projectiles/tests.rs)

默认开发构建为 `bevy-destruction`、`avian3d` 和 `parry3d` 使用 `opt-level = 2`，以降低结构求解和碰撞开销，并保留开发构建的调试信息与断言。[开发构建配置](../Cargo.toml)

### 动态链接开发构建

从仓库根目录运行 `cargo bevy-run --locked`，等价于 `cargo run --locked --profile bevy-dev --features bevy/dynamic_linking`。仅构建时将展开命令中的 `run` 换成 `build`。[项目别名](../.cargo/config.toml) · [构建配置](../Cargo.toml)

在 Windows MSVC 上，直接用 `dev` 动态链接 Bevy 时，`bevy_dylib` 的导出项过多，导入库可能超过 [MSVC 的 65,535 个成员上限](https://learn.microsoft.com/en-us/cpp/error-messages/tool-errors/linker-tools-error-lnk1189?view=msvc-170)，触发 `LNK1189`。`bevy-dev` 继承 `dev`，对未单独指定优化级别的外部依赖使用 `opt-level = 3`，减少[为跨包共享而导出的泛型实例](https://doc.rust-lang.org/cargo/reference/profiles.html#overrides-and-generics)。

首次构建耗时较长，产物默认放在 `target/bevy-dev/`，后续可[复用缓存](#共享工作树构建缓存)。普通 `cargo run --locked` 和发布构建沿用原配置。

若仍出现链接错误，用 `cargo --list` 确认 `bevy-run` 包含 `--profile bevy-dev`。用户级 Cargo 配置中若有同名数组别名，可移除该条或改写为等价的字符串，让项目别名覆盖它。[Cargo 配置合并规则](https://doc.rust-lang.org/cargo/reference/config.html#hierarchical-structure)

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

## 模块与接口

- 按功能组织类型和 `System`，由功能 `Plugin` 初始化数据、注册行为并声明执行顺序。共享判定、换算和写入规则遵循[共用接口约定](bevy_ecs/systems.md#共用接口)，同样适用于普通 Rust 函数。
- 功能目录的 `mod.rs` 集中声明子模块、装配 `Plugin` 与导出接口。实现按职责平铺在同一目录，子模块默认私有。小而集中的功能可保留单文件。常规单元测试及其专用辅助函数放在同目录 `tests.rs`，由 `#[cfg(test)] mod tests;` 引入。[暂停菜单](../src/menu/mod.rs) · [撞击物](../src/projectiles/mod.rs) · [结构测试](../src/structure/tests.rs)
- 用直接重导出保留共享入口。移动 `System` 时保留函数身份和原有顺序依赖。对于 BRP、设置或资产使用的反射类型，还要保留类型路径，单纯重导出不会固定反射路径。[设置类型](../src/settings.rs) · [BRP 类型表](../scripts/acceptance/runtime.py)
- 有独立业务含义的常量放在负责该语义的模块，名称或注释注明单位与容差。注释解释顺序依赖、数值条件及生命周期等不易从代码读出的约束。调整缓存或存储策略前先测量。[撞击参数](../src/projectiles/mod.rs) · [应力缓存](../src/stress_runtime/overload.rs) · [离屏性能](testing.md#离屏性能)

## 检查与验证

- 面向 `master` 的 PR、推送到 `master` 和手动触发均运行 Rust CI。共享 Rust 工作流检查格式、编译、Clippy 和测试。编译器规则对 `apps/game` 运行 `entity-names` 和 `named-fields`，要求生产代码创建的实体有 `Name`，单字段结构体使用描述用途的具名字段。[Rust CI](../.github/workflows/rust.yml) · [共享工作流说明](https://github.com/fedoraiver/bevy-cicd/blob/main/docs/workflows.md#bevy-编译器规则)
- 图、数值和资产校验优先通过对应模块测试验证。涉及真实接触、输入、渲染或应用装配的改动按影响范围运行相关无窗验收。文档改动核对源码、相对链接和命令。临时脚本、缓存及中间文件使用仓库忽略的 `tmp/`，验收产物使用相应流程的输出目录。[撞击测试](../src/projectiles/tests.rs) · [测试指南](testing.md) · [验证入口](../README.md#验证) · [忽略规则](../.gitignore)

## ECS 架构站点

工作区的 `[workspace.metadata.bevy-architecture]` 选择 `bevy-destruction`，游戏包的 `[package.metadata.bevy-architecture]` 指定无参数的 `build_app`。bevy-cicd 的共享启动器从仓库根目录调用该函数，待插件完成 `finish` 后导出主应用与渲染子应用的调度。调度快照记录该时点的系统、集合及顺序依赖，导出在运行 `Startup` 和应用循环之前结束。[工作区元数据](../Cargo.toml) · [游戏包元数据](../apps/game/Cargo.toml) · [共享调度快照](https://github.com/fedoraiver/bevy-cicd/blob/main/docs/ecs-diagrams/README.md#调度快照)

推送到 `master` 会运行 Architecture Pages。它合并 rustc 编译事实与调度快照生成站点，在同一次运行中校验并发布产物，再核对线上提交证明和首页哈希。架构生成、发布与 Rust CI 均引用 `bevy-cicd@main`，排查结果变化时可在 Actions 运行记录中核对使用的上游提交。[发布工作流](../.github/workflows/architecture-pages.yml) · [共享工作流说明](https://github.com/fedoraiver/bevy-cicd/blob/main/docs/workflows.md#生成并发布-ecs-架构图) · [在线 ECS 架构图](https://fedoraiver.github.io/bevy-destruction/)

## 文档维护

同一项约定在所属主题完整说明，其他页面简述影响并链接过去。中文说明中保留 Bevy 类型、机制和 API 的英文名称。区分当前行为与新增代码约定，说明影响维护的时机、约束和失败条件。

| 变更内容 | 更新位置 |
| --- | --- |
| 启动、常用命令、文档入口 | [项目 README](../README.md) |
| 操作与设置、资产制作与格式 | [演示说明](demo.md) · [Blender 工具](../tools/blender/README.md) · [资产格式](../tools/blender/ASSET_FORMAT.md) |
| 建筑破坏的运行行为、参数与跨模块执行顺序 | [破坏插件说明](plugin.md) |
| 通用 ECS 约定、外部插件接入 | [ECS 专题](bevy_ecs/README.md) · [外部插件指南](bevy_plugins/README.md) |
| 构建与模块组织、验证入口和取证方法 | 本页 · [测试指南](testing.md) |
| 领域阅读路径、术语来源和上下文边界 | [领域文档读取约定](domain.md) |
| 长期架构提案、选择理由、备选方案与替代关系 | [架构决策记录](adr/README.md) |
| 任务范围、关键进展、本次验证结果及评审 | [任务 Issue](issue-tracker.md#开发记录) 和关联 PR，处理状态见[分诊标签](triage-labels.md) |
