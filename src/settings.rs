use std::path::{Component, Path};

use bevy::{
    prelude::*,
    settings::{ReflectSettingsGroup, SettingsGroup, SettingsPlugin},
};

use crate::{stress_runtime::StressSettings, vfx::VfxSettings};

pub const SETTINGS_APP_NAME: &str = "io.github.fedoraiver.bevy-destruction";

/// 启动时读取用户设置。架构导出只装配默认场景，不访问用户目录。
pub struct DemoSettingsPlugin;

pub(crate) fn load_settings(app: &mut App, app_name: &str) {
    app.register_type::<DemoSettings>()
        .add_plugins(SettingsPlugin::new(app_name))
        .init_resource::<DemoSettings>();
}

impl Plugin for DemoSettingsPlugin {
    fn build(&self, app: &mut App) {
        load_settings(app, SETTINGS_APP_NAME);
        let world = app.world_mut();
        let settings = world.resource::<DemoSettings>();
        let (stress, vfx) = (settings.stress, settings.vfx);
        // 验收入口先读设置，桌面入口已有运行参数。两者都只覆盖开关。
        world.get_resource_or_init::<StressSettings>().enabled = stress;
        world.get_resource_or_init::<VfxSettings>().enabled = vfx;
    }
}

#[derive(Clone, Reflect, Resource, SettingsGroup)]
#[reflect(Resource, Default, SettingsGroup)]
// BRP clients use the public resource path.
#[type_path = "bevy_destruction"]
#[settings_group(group = "demo_settings")]
pub struct DemoSettings {
    scene: String,
    pub stress: bool,
    pub vfx: bool,
    pub(crate) detail: bool,
    pub(crate) soft_particles: bool,
}

impl Default for DemoSettings {
    fn default() -> Self {
        Self {
            scene: "buildings/rectangle.destruction.json".into(),
            stress: true,
            vfx: true,
            detail: true,
            soft_particles: true,
        }
    }
}

impl DemoSettings {
    pub(crate) fn scene_path(&self) -> Result<&str, &'static str> {
        if !self.scene.ends_with(".destruction.json")
            || self.scene.contains([':', '#'])
            || !Path::new(&self.scene)
                .components()
                .all(|component| matches!(component, Component::Normal(_)))
        {
            return Err("Scene must be a .destruction.json path relative to assets/.");
        }
        Ok(&self.scene)
    }
}
