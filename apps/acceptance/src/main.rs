use std::time::Duration;

use bevy::{
    app::ScheduleRunnerPlugin, prelude::*, settings::SettingsPlugin, ui::IsDefaultUiCamera,
    winit::WinitPlugin,
};
use bevy_acceptance_test::{AcceptanceCamera, AcceptancePlugin};
use bevy_destruction::{
    BuildingMaterialPlugin, DEFAULT_VIEWPORT, DemoCamera, DemoScenePlugin, DemoSettings,
    DestructibleAssetPlugin, DestructionPhysicsPlugin, DustMaterialPlugin, ForceDebugPlugin,
    FractureDebugPlugin, FreeCameraPlugin, InteractionPlugin, PauseMenuPlugin, PhysicsPlugins,
    ProjectilePlugin, SETTINGS_APP_NAME, StressRuntimePlugin, StressSettings, VfxPlugin,
    VfxSettings, configure_demo_schedules,
};

// Keep BRP polling out of the measured frames. Only the uncapped runner needs this history.
#[derive(Default, Resource, Reflect)]
#[reflect(Resource)]
struct FrameProfile {
    frames: u64,
    recent_ms: Vec<f64>,
}

fn record_frame(time: Res<Time<Real>>, mut profile: ResMut<FrameProfile>) {
    const CAPACITY: usize = 4096;
    let ms = time.delta_secs_f64() * 1000.0;
    if profile.recent_ms.len() < CAPACITY {
        profile.recent_ms.push(ms);
    } else {
        let index = profile.frames as usize % CAPACITY;
        profile.recent_ms[index] = ms;
    }
    profile.frames += 1;
}

fn main() -> AppExit {
    let acceptance = match AcceptancePlugin::from_env() {
        Ok(acceptance) => acceptance.with_size(DEFAULT_VIEWPORT),
        Err(error) => {
            eprintln!("{error}");
            return AppExit::error();
        }
    };
    let window = acceptance.input_window_plugin();
    let mut app = App::new();
    let runner = if std::env::var("BEVY_DESTRUCTION_ACCEPTANCE_UNCAPPED").as_deref() == Ok("1") {
        app.init_resource::<FrameProfile>()
            .register_type::<FrameProfile>()
            .add_systems(Last, record_frame);
        ScheduleRunnerPlugin::run_loop(Duration::ZERO)
    } else {
        acceptance.runner_plugin()
    };

    app.add_plugins((acceptance, runner))
        .add_plugins(
            DefaultPlugins
                .build()
                .disable::<WinitPlugin>()
                .set(AssetPlugin {
                    file_path: std::path::absolute("assets")
                        .expect("Could not resolve the assets directory")
                        .to_string_lossy()
                        .into_owned(),
                    ..default()
                })
                .set(window),
        )
        .register_required_components_with::<DemoCamera, AcceptanceCamera>(|| AcceptanceCamera)
        .register_required_components::<DemoCamera, IsDefaultUiCamera>()
        .register_type::<DemoSettings>()
        .add_plugins(SettingsPlugin::new(SETTINGS_APP_NAME))
        .init_resource::<DemoSettings>();

    let settings = app.world().resource::<DemoSettings>();
    let stress = StressSettings {
        enabled: settings.stress,
        ..default()
    };
    let vfx = VfxSettings {
        enabled: settings.vfx,
        ..default()
    };
    app.insert_resource(stress)
        .insert_resource(vfx)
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
            configure_demo_schedules,
        ));
    app.run()
}
