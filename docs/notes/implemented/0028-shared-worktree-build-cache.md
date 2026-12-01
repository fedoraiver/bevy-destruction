# ADR 0028：工作树之间共享 Cargo 构建缓存

## 状态与日期

2026-12-01 采用。本机已通过用户级 Cargo 配置启用。

## 背景

各 Git 工作树默认有独立的 `target/`，新建工作树时会重新编译 Bevy、Avian 等依赖。本机的 `D:/demo` 已通过用户级 Cargo 配置设定共享构建目录。

## 决策与实现

沿用本机的 `build.build-dir` 配置 `D:/build-cache/cargo-build`。Cargo 将中间产物放在共享目录，每个工作树各自以 `target/` 存放最终可执行文件。桌面和无窗入口继续按启动工作目录定位资源，编译期嵌入的测试资源按源码文件位置定位。[配置与验证命令](../../development.md#共享工作树构建缓存) · [应用资源定位](0019-workspace-app-entrypoints.md) · [测试资源示例](../../../src/projectiles/tests.rs)

## 备选方案与取舍

独立构建目录可隔离并行构建和清理操作，每个工作树都需维护自己的依赖产物。共享整个 `target/` 会让不同工作树的同名可执行文件指向同一输出位置。共享 `build-dir` 保留各工作树的运行入口，同时引入共享目录锁和清理影响。

## 验证要求

在主检出和生成的新工作树中核对 `cargo metadata` 的 `build_directory` 与 `target_directory`。主检出完成 `cargo build --locked --verbose` 后，从没有 `target/` 的工作树运行同一命令，确认依赖显示为 `Fresh`，且最终程序落在新工作树的 `target/` 下。

## 已完成验证

使用 Windows MSVC 的 Cargo 1.100.1 在 D 盘主检出和 C 盘新工作树验证。两者使用同一个 `build_directory`，各自解析出本地 `target_directory`，两次构建都通过。新工作树的 390 个外部依赖构建单元均命中缓存，仅编译 `bevy-destruction`，生成 `target/debug/bevy-destruction.exe`。

## 未决问题

无。

## 来源

本地 `D:/demo` 的 `afb9e9c`，参见 `docs/development.md` 的构建与调试章节。[Cargo 目录配置](https://doc.rust-lang.org/cargo/reference/config.html#buildbuild-dir) · [Cargo 构建缓存](https://doc.rust-lang.org/cargo/reference/build-cache.html)
