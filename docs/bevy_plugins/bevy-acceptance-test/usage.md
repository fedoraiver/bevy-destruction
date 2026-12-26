# 新增 BRP 观测与断言

以下以 [gameplay](../../../scripts/acceptance/gameplay.py) 判定钢球撞击为例。它记录发射前的计数，等待钢球接触数和断键数都增加。累计值让脚本在接触已经结束后仍可验证结果。

## 暴露 ECS 数据

1. 优先读取已有 `Component` 或 `Resource`。例如 [`ImpactStats`](../../../src/projectiles/mod.rs) 用 `#[cfg_attr(feature = "acceptance-test", derive(Reflect), reflect(Resource))]` 仅在验收构建中启用反射。`RigidProjectile` 对应使用 `reflect(Component)`，其形状字段的类型 `ProjectileShape` 也派生 `Reflect`。
2. 在实际发生行为的 `System` 中记录观测值。钢球和方块的接触计数由[撞击处理](../../../src/projectiles/contact.rs)按碰撞形状累加，字段和写入都受 `acceptance-test` 控制。[重载成功](../../../src/menu/reload.rs)会触发 `ResetProjectiles` [清空统计](../../../src/projectiles/launch.rs)，跨场景时须重新采样基线。
3. 在 [runtime.py](../../../scripts/acceptance/runtime.py) 的 `TYPES` 中填写完整反射路径。例如 `impact_stats` 对应 `bevy_destruction::projectiles::ImpactStats`。移动 Rust 类型时核对路径，显式声明的 `#[type_path]` 以声明为准，见 [`DemoSettings`](../../../src/settings.rs)。

## 写入验收用例

- 在套件的 `CASES` 声明检查项，在 `exercise` 中用同一标识进入 `game.case(...)`，将前后读数和必要截图写入 `evidence`。新套件要在 [run.py](../../../scripts/acceptance/run.py) 中选择运行入口，加入 `BASELINE_SCENES` 的套件也会进入默认场景矩阵。
- 用 `wait_for_building(game, scenario)` 等待场景就绪。用 `resource(game, "impact_stats")` 读取统计，或用 `rows(game, "projectile")` 查询匹配的 `Entity`。通过原生键鼠输入触发操作，再用 `wait_for_state` 等待与基线相比可观察的变化。
- `snapshot` 会发出多次 BRP 请求，期间可能推进多个固定步。上述计数增加只能说明观察期间发生过接触和断键。需要确认特定接触在哪一步断开了哪条连接时，用 [Rust 接触回归](../../../src/projectiles/tests.rs)。离屏运行后按[取证说明](../../testing/app-acceptance.md#无窗装配与取证)核对报告中的断言和证据。

[返回无窗接入说明](README.md)
