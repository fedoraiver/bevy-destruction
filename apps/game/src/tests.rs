use std::time::{Duration, Instant};

use bevy::{
    app::PanicHandlerPlugin,
    core_pipeline::prepass::DepthPrepass,
    log::LogPlugin,
    render::{RenderPlugin, settings::WgpuSettings},
    time::TimeUpdateStrategy,
    winit::WinitPlugin,
};

use super::*;
use crate::{
    physics::{Cluster, NeedsClusterRebuild},
    scene::BuildingInstance,
    test_fixtures::asset_root,
};

#[test]
fn demo_plugin_loads_and_frames_the_building_before_the_first_cluster_is_ready() {
    let window = WindowPlugin {
        primary_window: Some(Window {
            resolution: (DEFAULT_VIEWPORT.x, DEFAULT_VIEWPORT.y).into(),
            ..default()
        }),
        ..default()
    };
    let engine = demo_engine_plugins(window)
        .disable::<WinitPlugin>()
        .disable::<LogPlugin>()
        .disable::<PanicHandlerPlugin>()
        .set(RenderPlugin {
            render_creation: WgpuSettings {
                backends: None,
                ..default()
            }
            .into(),
            ..default()
        })
        .set(AssetPlugin {
            file_path: std::path::absolute(asset_root())
                .unwrap()
                .to_string_lossy()
                .into_owned(),
            watch_for_changes_override: Some(false),
            ..default()
        });
    #[cfg(any(all(unix, not(target_os = "horizon")), windows))]
    let engine = engine.disable::<bevy::app::TerminalCtrlCHandlerPlugin>();

    let step = Duration::from_secs_f64(1.0 / 60.0);
    let mut settings = DemoSettings::default();
    settings.soft_particles = false;
    let mut app = App::new();
    app.add_plugins(engine)
        .insert_resource(TimeUpdateStrategy::ManualDuration(step))
        .insert_resource(settings)
        .insert_resource(StressSettings {
            enabled: false,
            ..default()
        })
        .add_plugins(DemoPlugin);
    app.finish();
    app.cleanup();

    let mut buildings = app.world_mut().query::<(Entity, &BuildingInstance)>();
    let deadline = Instant::now() + Duration::from_secs(20);
    let (root, bounds) = loop {
        app.update();
        let (root, building) = buildings.single(app.world()).unwrap();
        assert_eq!(building.error, None);
        if let Some(bounds) = building.bounds {
            break (root, bounds);
        }
        assert!(Instant::now() < deadline, "default building did not load");
        std::thread::sleep(Duration::from_millis(1));
    };

    let world = app.world_mut();
    assert_eq!(world.resource::<Time<Fixed>>().timestep(), step);
    assert!(world.get::<NeedsClusterRebuild>(root).is_some());
    assert!(!world.resource::<StressSettings>().enabled);
    let mut cameras =
        world.query_filtered::<(&Transform, Option<&DepthPrepass>), With<DemoCamera>>();
    let (camera, depth_prepass) = cameras.single(world).unwrap();
    assert_eq!(camera.translation.xy(), bounds.center().xy());
    assert!(camera.translation.z > bounds.max.z);
    assert!(depth_prepass.is_none());

    app.update();
    let world = app.world_mut();
    assert!(world.get::<NeedsClusterRebuild>(root).is_none());
    let building = buildings.single(world).unwrap().1;
    let chunk_count = building.chunks.len();
    assert!(chunk_count > 0);
    let mut clusters = world.query::<&Cluster>();
    assert_eq!(
        clusters
            .iter(world)
            .map(|cluster| cluster.chunks.len())
            .sum::<usize>(),
        chunk_count
    );
}
