# 离屏性能

按[无窗验收](app-acceptance.md#无窗验收)准备 Python 环境和 Release 可执行文件。在仓库根目录运行下列命令，分别测量矩形楼静止、矩形楼单次点击移除墙体、矩形楼失去支撑后倒塌和庭院楼静止。用 `--scene` 可选择[六个内置场景](../player-guide.md#内置场景)。`--damage` 与 `--collapse` 互斥，均使用矩形楼。常规验收矩阵不包含性能测量。

```powershell
$python = '.\tmp\acceptance-venv\Scripts\python.exe'
$acceptanceExe = 'target/release/bevy-destruction-acceptance.exe'
& $python scripts/acceptance/profile.py --exe $acceptanceExe
& $python scripts/acceptance/profile.py --exe $acceptanceExe --damage
& $python scripts/acceptance/profile.py --exe $acceptanceExe --collapse
& $python scripts/acceptance/profile.py --exe $acceptanceExe --scene courtyard
& $python -m unittest discover -s scripts/acceptance -p 'test_*.py'
```

性能用例以 1920×1080 连续离屏更新，场景就绪并预热至少 120 帧后采样约 3 秒。仅在无上限运行器中，`Last` 阶段的 `record_frame` 把每次更新的 `Time<Real>` 间隔写进 `FrameProfile` 的 4096 帧环形缓冲区。脚本按 [BRP 类型表](../../scripts/acceptance/runtime.py)中的 `frame_profile` 读取。脚本在窗口两端读取帧序号，保留其间的连续帧和长帧。若数据被覆盖或时间无效，用例失败。[采样实现](../../scripts/acceptance/profile.py) · [计时系统](../../apps/acceptance/src/main.rs) · [统计回归](../../scripts/acceptance/test_profile.py)

`--damage` 在采样开始后通过原生输入点击固定机位前的墙体。`--collapse` 在暂停固定步时按[倾倒用例](../../scripts/acceptance/collapse.py)的几何规则保留一条偏侧支撑路径，移除其余首层支撑。采样从恢复模拟前一刻开始，涵盖拓扑重建和受力断裂，排除布置支撑所用的 BRP 请求。两类报告均保存移除数、特效与边带统计，倒塌报告还记录保留路径、移除 ID、过载断键数和撞击统计。对照性能时同时核对场景负载，倾倒运动和质量守恒由独立的 `collapse` 验收检查。

每次运行的 `summary.json` 列出负载类型（`idle`、`damage` 或 `collapse`）、帧率、样本数、P95、P99、每帧 CPU 用时和移除块数。详细报告 `profile-acceptance.json` 的 `wall_frame` 另含帧间隔的平均值、中位数和最大值，单位为毫秒。分位数取升序样本中向上取整的对应名次。`offscreen_fps` 等于 1000 除以平均帧间隔。它衡量无显示同步限制的离屏吞吐量，桌面帧率还受显示器和窗口呈现方式影响。`cpu_ms_per_frame` 用 psutil 读取游戏进程所有线程累计的用户态和内核态 CPU 时间差并除以帧数，可能超过单帧墙钟时间。采样边界有 BRP 往返和操作系统计时粒度带来的误差。建议在同一适配器、场景、画质及构建配置下交替重复测量，比较各轮中位数，同时检查长帧和删除数。

单独测量六个资产的结构求解可运行 `cargo test --locked -p bevy-destruction --lib profile_bundled_graphs -- --ignored --nocapture`。用例预先读取清单并准备自重载荷，输出每个场景的节点数、迭代数、残差、最大承载率和首次求解耗时，再分别报告 21 次分簇和结构求解的耗时中位数。计时受机器负载影响，常规回归只断言数值和物理结果。[求解回归](../../src/stress/tests.rs)
