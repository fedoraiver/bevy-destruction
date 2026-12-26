#[path = "../../../src/asset/mod.rs"]
mod asset;
#[path = "../../../src/camera/mod.rs"]
mod camera;
#[cfg(test)]
#[path = "../../../src/catalog/mod.rs"]
mod catalog;
#[path = "../../../src/contact_mask/mod.rs"]
mod contact_mask;
#[path = "../../../src/debug/mod.rs"]
mod debug;
#[path = "../../../src/dust_material/mod.rs"]
mod dust_material;
#[path = "../../../src/force_debug/mod.rs"]
mod force_debug;
#[path = "../../../src/force_samples/mod.rs"]
mod force_samples;
#[path = "../../../src/force_visibility/mod.rs"]
mod force_visibility;
#[path = "../../../src/fracture_detail/mod.rs"]
mod fracture_detail;
#[path = "../../../src/interaction/mod.rs"]
mod interaction;
#[path = "../../../src/material/mod.rs"]
mod material;
#[path = "../../../src/menu/mod.rs"]
mod menu;
#[path = "../../../src/physics/mod.rs"]
mod physics;
#[path = "../../../src/projectiles/mod.rs"]
mod projectiles;
#[path = "../../../src/rim_profile/mod.rs"]
mod rim_profile;
#[path = "../../../src/scene/mod.rs"]
mod scene;
#[path = "../../../src/seed.rs"]
mod seed;
#[path = "../../../src/settings.rs"]
mod settings;
#[path = "../../../src/stress/mod.rs"]
mod stress;
#[path = "../../../src/stress_runtime/mod.rs"]
mod stress_runtime;
#[path = "../../../src/structure/mod.rs"]
mod structure;
#[path = "../../../src/vfx/mod.rs"]
mod vfx;

use bevy::{
    ecs::schedule::SingleThreadedExecutor,
    prelude::*,
    render::{Render, RenderApp},
};

#[cfg(test)]
#[path = "../../../src/test_fixtures.rs"]
mod test_fixtures;

#[cfg(test)]
mod tests;

pub use {
    asset::DestructibleAssetPlugin,
    avian3d::prelude::PhysicsPlugins,
    camera::FreeCameraPlugin,
    debug::FractureDebugPlugin,
    dust_material::DustMaterialPlugin,
    force_debug::ForceDebugPlugin,
    interaction::InteractionPlugin,
    material::BuildingMaterialPlugin,
    menu::PauseMenuPlugin,
    physics::DestructionPhysicsPlugin,
    projectiles::ProjectilePlugin,
    scene::{DemoCamera, DemoScenePlugin},
    settings::{DemoSettings, DemoSettingsPlugin, SETTINGS_APP_NAME},
    stress_runtime::{StressRuntimePlugin, StressSettings},
    vfx::{VfxPlugin, VfxSettings},
};

pub const DEFAULT_VIEWPORT: UVec2 = UVec2::new(1920, 1080);

/// 两个入口共用资产根目录，各自决定窗口和运行器。
pub fn demo_engine_plugins(window: WindowPlugin) -> bevy::app::PluginGroupBuilder {
    DefaultPlugins
        .set(AssetPlugin {
            file_path: std::path::absolute("assets")
                .expect("Could not resolve the assets directory")
                .to_string_lossy()
                .into_owned(),
            ..default()
        })
        .set(window)
}

/// 桌面和离屏验收使用相同的模拟时钟与业务插件。
pub struct DemoPlugin;

impl Plugin for DemoPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<DemoSettings>()
            .insert_resource(ClearColor(Color::srgb(0.075, 0.09, 0.12)))
            .insert_resource(Time::<Fixed>::from_hz(60.0))
            .add_plugins((
                PhysicsPlugins::default(),
                DestructibleAssetPlugin,
                BuildingMaterialPlugin,
                DustMaterialPlugin,
                FractureDebugPlugin,
                ForceDebugPlugin,
                DemoScenePlugin,
                DestructionPhysicsPlugin,
                FreeCameraPlugin,
                InteractionPlugin,
                VfxPlugin,
                StressRuntimePlugin,
                ProjectilePlugin,
                PauseMenuPlugin,
            ));
        configure_demo_schedules(app);
        if app.is_plugin_added::<bevy::winit::WinitPlugin>() {
            app.add_systems(Last, menu::update_pause_redraw);
        }
    }
}

/// The demo has many short systems and frequent ordering barriers. Run each schedule
/// on its owning thread, keeping pipelined rendering and parallel work inside systems.
fn configure_demo_schedules(app: &mut App) {
    let serial = |schedule: &mut Schedule| {
        schedule.set_executor(SingleThreadedExecutor::new());
    };
    app.edit_schedule(PreUpdate, serial)
        .edit_schedule(Update, serial)
        .edit_schedule(PostUpdate, serial)
        .edit_schedule(FixedFirst, serial)
        .edit_schedule(FixedPreUpdate, serial)
        .edit_schedule(FixedUpdate, serial)
        .edit_schedule(FixedPostUpdate, serial)
        .edit_schedule(FixedLast, serial);
    if let Some(render) = app.get_sub_app_mut(RenderApp) {
        render.edit_schedule(Render, serial);
    }
}

/// 按默认设置装配桌面应用，供桌面入口和架构导出器使用。
pub fn build_app() -> App {
    let mut app = App::new();
    let window = WindowPlugin {
        primary_window: Some(Window {
            title: "Bevy Destruction · Physical fracture".into(),
            resolution: (DEFAULT_VIEWPORT.x, DEFAULT_VIEWPORT.y).into(),
            ..default()
        }),
        ..default()
    };
    app.add_plugins(demo_engine_plugins(window))
        .add_plugins(DemoPlugin);
    app
}
