# bevy-acceptance-test

无窗验收用 `AcceptancePlugin` 把游戏画面渲染到离屏 `Image`。Python 驱动通过 Bevy Remote Protocol（BRP）发送输入、读取主 `World` 并请求截图。桌面程序不安装该 `Plugin`。

[构建与运行](../../testing/app-acceptance.md#无窗验收) · [选择离屏用例](../../testing/app-acceptance.md#选择离屏用例) · [新增 BRP 观测与断言](usage.md) · [插件索引](../README.md)

## 接入无窗入口

[验收包](../../../apps/acceptance/Cargo.toml)的 `acceptance-test` 特性启用可执行文件、可选依赖和[游戏库](../../../apps/game/Cargo.toml)的同名特性。修改[无窗入口](../../../apps/acceptance/src/main.rs)时，按以下顺序核对装配。

1. `AcceptancePlugin::from_env()` 从 `BEVY_ACCEPTANCE_PORT` 读取驱动传入的端口，`with_size(DEFAULT_VIEWPORT)` 统一逻辑窗口和离屏图像尺寸。在创建 `RenderApp` 的 `DefaultPlugins` 之前安装 `AcceptancePlugin`，顺序颠倒会触发断言。
2. 将 `input_window_plugin()` 生成的窗口配置传给 [demo_engine_plugins](../../../apps/game/src/lib.rs)，禁用 `WinitPlugin`，保留隐藏且有焦点的 `PrimaryWindow`。常规用例用 `runner_plugin()` 驱动更新。[性能用例](../../../scripts/acceptance/profile.py)由[启动脚本](../../../scripts/acceptance/run.py)设置 `BEVY_DESTRUCTION_ACCEPTANCE_UNCAPPED=1`，取消应用更新间的等待并注册 [`FrameProfile` 采样](../../testing/performance.md#离屏性能)，物理仍按 `Time<Fixed>` 推进。
3. 在创建 [`DemoCamera`](../../../src/scene/setup.rs) 前为它注册两个 Required Components。`AcceptanceCamera` 让插件把指向窗口的 `RenderTarget` 改为共享离屏图像，`IsDefaultUiCamera` 指定默认 UI 相机。已有图像目标会保留。更换相机或调整分辨率时，同步核对[驱动的相机筛选](../../../scripts/acceptance/run.py)和 [`VIEWPORT`](../../../scripts/acceptance/runtime.py)。
4. 先安装 [DemoSettingsPlugin](../../../src/settings.rs) 读取验收设置，再用 `DemoPlugin` 注册共用业务插件。启动后通过 BRP 核对实际场景和开关，见[无窗装配与取证](../../testing/app-acceptance.md#无窗装配与取证)。

## 升级与排查

Rust 端以 [Cargo.lock](../../../Cargo.lock) 中的 Git 提交为准，Python 端在安装时解析 [requirements.txt](../../../scripts/acceptance/requirements.txt) 指定的分支。更新任一端后，用 [gameplay](../../../scripts/acceptance/gameplay.py) 核对启动、输入、状态读取和截图。连接成功但迟迟没有画面时，先检查 `DemoCamera` 的 `RenderTarget`，再检查建筑和相机是否已就绪。
