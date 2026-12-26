# Bevy Destruction

Bevy Destruction 是基于 Bevy 0.20.1 和 Avian 0.8.0 的建筑破坏插件。它使用 Blender 预破碎资产，在运行时模拟自重过载、撞击断裂和失去支撑后的刚体运动。内置六个演示场景，可交互破坏并查看连接受力。

![矩形楼失去部分首层支撑后倾倒](docs/images/rectangle-tipping.webp)

## 快速开始

在仓库根目录使用 Rust 1.97.1 或以上版本运行。桌面演示需要支持 Bevy 的图形环境。

```powershell
cargo run --locked
```

默认打开两层矩形楼。六个内置场景的清单都在 [assets/buildings/](assets/buildings/)。体验完整性能时用 `cargo run --locked --release`，测量帧率和每帧 CPU 用时见[离屏性能](docs/testing.md#离屏性能)。

开发时可用 `cargo bevy-run --locked` 动态链接 Bevy。首次构建需要单独编译优化过的依赖，后续可复用缓存。[动态链接配置与 Windows 链接错误排查](docs/development.md#动态链接开发构建)

### 桌面设置

在系统偏好目录的 `settings.toml` 中选择场景和功能开关。编辑后按 `Esc`，选择 **Reload** 应用设置并重置场景。[设置路径、字段与示例](docs/demo.md#桌面设置)

### 操作

用 `WASD` 和鼠标移动与瞄准，按 `1`、`2`、`3` 选择移除碎块、钢球或刚性方块，左键使用当前工具。按 `9` 切换承载率热力图，开启后按住 `Alt` 查看准星处的受力。[完整操作与受力诊断](docs/demo.md#操作)

## 导入自己的建筑

使用 Blender 工具把建筑导出为 v2 清单及配套 GLB，将两者放在 `assets/buildings/`。在 `settings.toml` 的 `[demo_settings]` 中添加 `scene = "buildings/文件名.destruction.json"` 后启动。GLB 必须与清单中的文件名和内容哈希匹配。运行时从启动工作目录的 `assets/` 读取文件。直接运行可执行文件时，从包含 `assets/` 的目录启动。[Blender 工具](tools/blender/README.md) · [v2 资产格式](tools/blender/ASSET_FORMAT.md)

## 开发文档

- [领域文档读取约定](docs/domain.md)按问题列出资产、结构、物理与显示的查阅路径。
- [破坏插件说明](docs/plugin.md)介绍资产、ECS 数据、刚体簇、自重承载、撞击断裂和受力诊断。
- [演示说明](docs/demo.md)介绍内置场景、操作、设置、断面材质、破坏特效和受力诊断。
- [Blender 制作工具](tools/blender/README.md)介绍建筑生成、预破碎与导出，[资产格式](tools/blender/ASSET_FORMAT.md)记录 v2 清单与 GLB 契约。
- [开发规范](docs/development.md)介绍工作区、应用入口和模块组织。多个 Git 工作树可[共享 Cargo 构建缓存](docs/development.md#共享工作树构建缓存)。
- [Bevy ECS 开发规范](docs/bevy_ecs/README.md)说明本项目的 ECS 设计与实现约定。
- [Bevy 外部插件指南](docs/bevy_plugins/README.md)介绍 Avian 物理和无窗验收插件的接入与使用。
- [测试指南](docs/testing.md)介绍如何为代码、资产及运行表现选择验证入口。
- [架构决策记录](docs/adr/README.md)说明哪些长期取舍需要记录，以及如何评审、替代和归档。
- [任务跟踪约定](docs/issue-tracker.md)说明如何查找和复用 GitHub Issue、记录工作与验收结果。[分诊标签](docs/triage-labels.md)说明下一步由谁处理。
- bevy-cicd 根据桌面应用注册的调度和编译事实生成在线 ECS 架构图。[生成与发布流程](docs/development.md#ecs-架构站点) · [在线 ECS 架构图](https://fedoraiver.github.io/bevy-destruction/)

## 验证

从仓库根目录运行常规 Rust 检查。CI 还会对游戏包运行实体命名和具名字段规则。[Rust CI 配置](.github/workflows/rust.yml)

```powershell
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
```

### 无窗验收

需要 Python 3.11 或以上、Git 和支持 wgpu 离屏渲染的适配器。以下为 Windows PowerShell 命令。

```powershell
python -m venv tmp/acceptance-venv
.\tmp\acceptance-venv\Scripts\python.exe -m pip install -r scripts/acceptance/requirements.txt
cargo build --locked --release -p bevy-destruction-acceptance --features acceptance-test
$acceptanceExe = 'target/release/bevy-destruction-acceptance.exe'
.\tmp\acceptance-venv\Scripts\python.exe scripts/acceptance/run.py --exe $acceptanceExe
```

macOS 和 Linux 使用 `tmp/acceptance-venv/bin/python`，可执行文件省去 `.exe`。`run.py` 默认运行 `controls`、`gameplay` 和 17 个场景组合，结果位于 `output/acceptance/run-*/`。[用例与取证方式](docs/testing.md#选择离屏用例)

```powershell
.\tmp\acceptance-venv\Scripts\python.exe scripts/acceptance/gameplay.py --exe $acceptanceExe
.\tmp\acceptance-venv\Scripts\python.exe scripts/acceptance/landing.py --exe $acceptanceExe
.\tmp\acceptance-venv\Scripts\python.exe scripts/acceptance/smoke.py --capture-replay --exe $acceptanceExe
.\tmp\acceptance-venv\Scripts\python.exe scripts/acceptance/profile.py --exe $acceptanceExe
.\tmp\acceptance-venv\Scripts\python.exe scripts/acceptance/profile.py --exe $acceptanceExe --damage
.\tmp\acceptance-venv\Scripts\python.exe scripts/acceptance/profile.py --exe $acceptanceExe --collapse
.\tmp\acceptance-venv\Scripts\python.exe scripts/acceptance/profile.py --exe $acceptanceExe --scene courtyard
```

`run.py baseline` 单独运行场景矩阵。单个套件使用脚本定义的场景配置，例如 `landing.py` 加载板式高楼，`smoke.py` 加载矩形楼。可在 `Scenario` 中设置单个用例的开关，例如 `Scenario("smoke", "rectangle", vfx=False)`。[用例定义](scripts/acceptance/run.py)

`--capture-replay` 额外保存冒烟用例的完整、破坏后和稳定后三个阶段截图。`--output` 指定输出目录，`--port` 指定 BRP 的本地端口。`--timeout` 以秒指定单次等待上限。各脚本的选项可通过 `--help` 查看。
