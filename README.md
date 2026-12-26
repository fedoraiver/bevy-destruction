# Bevy Destruction

Bevy Destruction 是基于 Bevy 0.20.1 和 Avian 0.8.0 的建筑破坏插件。它使用 Blender 预破碎资产，在运行时模拟自重过载、撞击断裂和失去支撑后的刚体运动。内置六个演示场景，可交互破坏并查看连接受力。

![矩形楼失去部分首层支撑后倾倒](docs/images/rectangle-tipping.webp)

## 快速开始

在仓库根目录使用 Rust 1.97.1 或以上版本运行。桌面演示需要支持 Bevy 的图形环境。

```powershell
cargo run --locked
```

默认打开两层矩形楼。六个内置场景的清单都在 [assets/buildings/](assets/buildings/)。体验完整性能时用 `cargo run --locked --release`，测量帧率和每帧 CPU 用时见[离屏性能](docs/testing/performance.md#离屏性能)。

开发时可用 `cargo bevy-run --locked` 动态链接 Bevy。首次构建需要单独编译优化过的依赖，后续可复用缓存。[动态链接配置与 Windows 链接错误排查](docs/development.md#动态链接开发构建)

### 桌面设置

在系统偏好目录的 `settings.toml` 中选择场景和功能开关。编辑后按 `Esc`，选择 **Reload** 应用设置并重置场景。[设置路径、字段与示例](docs/player-guide.md#桌面设置)

### 操作

用 `WASD` 和鼠标移动与瞄准，按 `1`、`2`、`3` 选择移除碎块、钢球或刚性方块，左键使用当前工具。按 `9` 切换承载率热力图，开启后按住 `Alt` 查看准星处的受力。[完整操作与受力诊断](docs/player-guide.md#操作)

## 导入自己的建筑

使用 Blender 工具把建筑导出为 v2 清单及配套 GLB，将两者放在 `assets/buildings/`。在 `settings.toml` 的 `[demo_settings]` 中添加 `scene = "buildings/文件名.destruction.json"` 后启动。GLB 必须与清单中的文件名和内容哈希匹配。运行时从启动工作目录的 `assets/` 读取文件。直接运行可执行文件时，从包含 `assets/` 的目录启动。[Blender 工具](docs/assets/blender.md) · [v2 资产格式](docs/assets/destruction-format.md)

## 开发文档

- [玩家指南](docs/player-guide.md)记录操作、设置、场景和受力显示。
- [Bevy App 与项目模块](docs/architecture/README.md)说明应用装配、结构实例、承载与断裂、显示与诊断。
- [资产文档](docs/assets/README.md)汇总 Blender 制作和 v2 清单及 GLB 契约。
- [开发规范](docs/development.md)说明工作区、构建、模块组织和在线 ECS 架构图的发布方式。
- [Bevy ECS 开发规范](docs/bevy_ecs/README.md)和[外部插件指南](docs/bevy_plugins/README.md)记录 ECS 约定与插件接入。
- [领域文档读取约定](docs/domain.md)按问题索引实现与验证入口。
- [架构决策记录](docs/adr/README.md)和[任务跟踪约定](docs/issue-tracker.md)说明设计决定及工单的维护方式。

## 验证

[测试指南](docs/testing/README.md)汇总 Rust 检查、[本地源码覆盖率](docs/testing/README.md#本地-rust-源码覆盖率)和专项验证。构建离屏程序和运行场景矩阵见[无窗验收](docs/testing/app-acceptance.md#无窗验收)。
