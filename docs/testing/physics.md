# 破坏物理验证

固定步和受力模型见[承载与断裂](../architecture/physics.md)。

Rust 模块测试共用双支点混凝土梁夹具，可在测试 `World` 中生成梁、拆除单侧支点并检查固定步内的受力和断裂。固定的 v2 窄支撑夹具保留独立的受损连接图，便于验证求解器而不受正式场景重新分块影响。[梁夹具](../../src/test_fixtures.rs) · [窄支撑夹具](../../src/stress/fixtures/README.md) · [应力测试](../../src/stress_runtime/tests.rs)

## 落地断裂与失支撑

板式高楼的 `landing.py` 用例先移除下半部，确认上半部连成一个动态簇并完整下落，再检查接地、内部断键、成组残骸、质量守恒和动态载荷平衡。用例保存完整、自由落体、接地和断裂四个阶段的截图。[板式高楼清单](../../assets/buildings/highrise_slab.destruction.json) · [离屏落地用例](../../scripts/acceptance/landing.py)

对应的 Rust 回归额外检查分离出同时含有楼板和墙体的连通簇，以及接触层以上的内部断键。需要记录接触求解前速度、断键面片和事件状态时，可在 PowerShell 中运行以下命令。[落地回归](../../src/projectiles/tests.rs)

```powershell
$env:DESTRUCTION_LANDING_TRACE = '1'
cargo test --locked -p bevy-destruction dropped_upper_tower_fractures_on_ground_contact -- --nocapture
Remove-Item Env:DESTRUCTION_LANDING_TRACE
```

矩形楼的 `collapse.py` 用例按当前几何及连接图选取一条偏侧支撑路径，移除其余首层支撑。验收检查载荷导致的断键、上部成组倾倒、残余支撑与接触、保留质量和剩余结构的自重平衡。`damage.json` 保存保留支撑路径、移除碎块 ID 和预期保留质量。[倾倒用例](../../scripts/acceptance/collapse.py)

| 完整楼体 | 保留偏侧窄支撑 | 上部成组倾倒 |
| --- | --- | --- |
| ![首层支撑完整的矩形楼](../images/rectangle-intact.webp) | ![移除大部分首层支撑后的矩形楼](../images/rectangle-narrow-support.webp) | ![上部保持成组并开始倾转](../images/rectangle-tipping.webp) |
