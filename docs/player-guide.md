# 桌面演示玩家指南

从仓库根目录运行 `cargo run --locked` 启动演示。默认打开两层矩形楼，桌面的默认逻辑尺寸为 1920×1080。

## 桌面设置

演示启动时由 Bevy 的 `SettingsPlugin` 读取系统偏好目录中的 `settings.toml`。可在运行中编辑此文件，按 `Esc` 打开暂停菜单并选择 **Reload** 应用设置及重置场景。

| 平台 | 设置文件 |
| --- | --- |
| Windows | `%LOCALAPPDATA%\io.github.fedoraiver.bevy-destruction\settings.toml` |
| Linux | `$XDG_CONFIG_HOME/io.github.fedoraiver.bevy-destruction/settings.toml`，默认 `~/.config/io.github.fedoraiver.bevy-destruction/settings.toml` |
| macOS | `~/Library/Preferences/io.github.fedoraiver.bevy-destruction/settings.toml` |

以下示例打开板式高楼并关闭烟尘交界处的深度淡出。

```toml
[demo_settings]
scene = "buildings/highrise_slab.destruction.json"
stress = true
vfx = true
detail = true
soft_particles = false
```

缺少文件或字段时使用默认值。`scene` 必须是相对 `assets/` 的 `.destruction.json` 路径，默认 `buildings/rectangle.destruction.json`。各布尔项默认均为 `true`，设为 `false` 可独立关闭相应功能。[设置定义与路径校验](../src/settings.rs)

| 设置项 | 控制功能 |
| --- | --- |
| `stress` | 锚定结构的自重与外载承载求解 |
| `vfx` | 破坏粒子与碎屑 |
| `detail` | 暴露断面的边带 |
| `soft_particles` | 相机深度预通道及烟尘与场景交界处的深度淡出 |

### 内置场景

| `scene` 路径 | 场景 |
| --- | --- |
| `buildings/rectangle.destruction.json` | 两层矩形楼，含内墙及带框门窗 |
| `buildings/highrise_slab.destruction.json` | 十层板式高楼，14×8 m 平面，32 m 标高 |
| `buildings/highrise_l.destruction.json` | 八层 L 形高楼，14×12 m 外包络，26.4 m 标高 |
| `buildings/bridge.destruction.json` | 28×6 m 桥面、双钢主梁、三组共六根独立混凝土桥墩 |
| `buildings/courtyard.destruction.json` | 两层庭院楼，含庭院门窗及内墙 |
| `buildings/l_shape.destruction.json` | 三层 L 形楼，含内墙门及多层窗 |

可在 `assets/buildings/` 中放入自己的 v2 清单与配套 GLB，再填写相应的 `scene` 路径。[场景目录](../src/catalog/mod.rs) · [Blender 导出方法](assets/blender.md)

## 操作

| 输入 | 动作 |
| --- | --- |
| `WASD`、鼠标 | 沿相机方向移动、转向 |
| `Space`、`Ctrl` | 沿世界竖直方向升降 |
| `1`、`2`、`3` | 分别选择删除碎块、发射钢球、发射刚性方块 |
| 左键 | 沿准星方向使用当前工具 |
| `0`、小键盘 `0` | 切换橙色预破碎边线 |
| `9`、小键盘 `9` | 切换承载率热力图。开启后按住 `Alt` 查看准星处的连接载荷和接触冲量 |
| `Tab` | 释放或锁定鼠标 |
| `Esc` | 打开暂停菜单或返回游戏 |

左下角工具栏高亮当前工具，默认选中删除碎块。窗口失焦会释放鼠标并停用相机与工具输入。重新点击窗口时，首次点击仅恢复控制。相机在加载后按建筑包围盒取景一次，此后可以无碰撞自由飞行。

删除工具能移除准星命中的碎块及附近的相连碎块，每次最多六块。钢球和方块通过碰撞造成破坏。

### 暂停菜单

**Resume** 恢复游戏及之前的鼠标捕获状态，**Quit** 退出。**Reload** 读取当前设置，重新加载建筑并重置场景。加载或设置出错时，菜单显示错误，当前建筑与设置保留。

## 查看受力

按 `9` 开启热力图。碎块按相邻有效连接中的最高承载率着色。低于 50% 或没有有效值时为原色，50% 至低于 100% 为琥珀色，100% 及以上为红色。窗口聚焦且鼠标已捕获时，按住 `Alt` 可详查准星命中的碎块。面板列出最多三条承载率最高的连接，并单列该碎块的最大有效接触冲量。[受力诊断数据与有效条件](architecture/presentation.md#受力诊断)

| 准星穿过窗洞拾取后方碎块 | 钢球撞击后的实际法向冲量 |
| --- | --- |
| ![准星穿过窗洞，面板显示后方碎块的连接载荷](images/window-load-inspection.webp) | ![钢球撞击后，面板单列所选碎块的接触冲量](images/contact-impulse.webp) |
