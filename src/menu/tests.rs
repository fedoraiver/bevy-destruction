use std::time::Duration;

use super::*;
use bevy::{
    camera::NormalizedRenderTarget,
    core_pipeline::prepass::DepthPrepass,
    picking::{
        backend::HitData,
        events::{Pointer, PointerClick},
        pointer::{Location, PointerButton, PointerId},
    },
    time::Virtual,
    winit::{UpdateMode, WinitSettings},
};

use crate::{
    DemoSettings, ProjectilePlugin, StressSettings, VfxSettings,
    camera::{CameraControl, FreeCamera},
    projectiles::{ImpactStats, LaunchRequest, LaunchRequests, ProjectileShape, RigidProjectile},
    scene::{BuildingBounds, BuildingInstance, DemoCamera, DemoRoot},
};

use super::view::{MenuRoot, Status};

fn click(entity: Entity, button: PointerButton) -> PointerClick {
    PointerClick {
        entity,
        button,
        pointer: Pointer::new(
            PointerId::Mouse,
            Location {
                target: NormalizedRenderTarget::None {
                    width: 1,
                    height: 1,
                },
                position: Vec2::ZERO,
            },
        ),
        hit: HitData::new(Entity::PLACEHOLDER, 0.0, None, None),
        duration: Duration::ZERO,
        count: 1,
    }
}

#[test]
fn named_menu_observers_handle_label_clicks_and_expire_with_their_buttons() {
    let mut app = App::new();
    app.add_plugins(PauseMenuPlugin);
    let world = app.world_mut();
    // 最小 App 没有 WindowPlugin，PointerTraversal 仍需注册可选的 Window 组件。
    world.register_component::<Window>();
    world.run_schedule(Startup);
    let mut labels = world.query::<(Entity, &Text, &ChildOf)>();
    let mut observers = world.query::<(Entity, &Name, &Observer)>();
    for (label, action) in [
        ("Resume", MenuAction::Resume),
        ("Reload", MenuAction::Reload),
        ("Quit", MenuAction::Quit),
    ] {
        let (text, _, parent) = labels
            .iter(world)
            .find(|(_, text, _)| text.0 == label)
            .unwrap();
        let button = parent.parent();
        let (observer, name, _) = observers
            .iter(world)
            .find(|(_, _, observer)| observer.descriptor().entities() == [button])
            .expect("Named observer bound to the button");
        assert_eq!(name.as_str(), format!("Handle {label} click"));

        world.trigger(click(text, PointerButton::Secondary));
        assert!(world.resource::<Messages<MenuAction>>().is_empty());
        world.trigger(click(text, PointerButton::Primary));
        let actions = world
            .resource_mut::<Messages<MenuAction>>()
            .drain()
            .collect::<Vec<_>>();
        assert_eq!(actions, [action]);

        world.despawn(button);
        world.flush();
        assert!(world.get_entity(observer).is_err());
    }
}

#[test]
fn idle_menu_wakes_on_window_input_and_restores_both_modes_for_reload_and_play() {
    let mut app = App::new();
    let original = WinitSettings {
        focused_mode: UpdateMode::Continuous,
        unfocused_mode: UpdateMode::reactive(Duration::from_millis(40)),
    };
    app.init_resource::<PauseMenu>()
        .insert_resource(original.clone())
        .add_systems(Last, update_pause_redraw);
    let modes = |app: &App| {
        let settings = app.world().resource::<WinitSettings>();
        (settings.focused_mode, settings.unfocused_mode)
    };
    let playing = (original.focused_mode, original.unfocused_mode);
    let idle = UpdateMode::reactive_low_power(Duration::from_millis(100));
    app.update();
    assert_eq!(modes(&app), playing);
    app.world_mut().resource_mut::<PauseMenu>().open = true;
    app.update();
    app.update();
    assert_eq!(modes(&app), (idle, idle));

    app.world_mut().resource_mut::<PauseMenu>().candidate = Some(Entity::PLACEHOLDER);
    app.update();
    assert_eq!(modes(&app), playing);
    app.world_mut().resource_mut::<PauseMenu>().candidate = None;
    app.update();
    assert_eq!(modes(&app), (idle, idle));
    app.world_mut().resource_mut::<PauseMenu>().open = false;
    app.update();
    assert_eq!(modes(&app), playing);
}

fn menu_app() -> (App, Entity) {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default(), PauseMenuPlugin))
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<ButtonInput<MouseButton>>()
        .init_resource::<CameraControl>()
        .init_resource::<DemoSettings>()
        .init_resource::<VfxSettings>()
        .init_resource::<StressSettings>();
    let world = app.world_mut();
    world.register_component::<Window>();
    let root = world.spawn((Name::new("Demo root"), DemoRoot)).id();
    world.run_schedule(Startup);
    (app, root)
}

fn queue_reload(world: &mut World, root: Entity, settings: DemoSettings) -> Entity {
    let candidate = world
        .spawn((
            Name::new("Reload candidate"),
            ChildOf(root),
            Visibility::Hidden,
            BuildingInstance::pending(Handle::default()),
            PendingReload { settings },
        ))
        .id();
    let mut menu = world.resource_mut::<PauseMenu>();
    menu.open = true;
    menu.resume_capture = true;
    menu.candidate = Some(candidate);
    menu.status = "Loading scene…".into();
    world.resource_mut::<Time<Virtual>>().pause();
    world.resource_mut::<CameraControl>().captured = false;
    candidate
}

#[test]
fn escape_pauses_then_resumes_and_consumes_the_mouse_press() {
    let (mut app, _) = menu_app();
    let world = app.world_mut();
    world.write_message(MenuAction::Quit);
    world.run_schedule(Update);
    assert!(world.resource::<Messages<AppExit>>().is_empty());

    let mut menu_visibility = world.query_filtered::<&Visibility, With<MenuRoot>>();
    world
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::Escape);
    world.run_schedule(Update);
    assert!(world.resource::<Time<Virtual>>().is_paused());
    assert_eq!(*menu_visibility.single(world).unwrap(), Visibility::Visible);

    world.resource_mut::<CameraControl>().captured = false;
    let mut keys = world.resource_mut::<ButtonInput<KeyCode>>();
    keys.release(KeyCode::Escape);
    keys.press(KeyCode::Escape);
    world
        .resource_mut::<ButtonInput<MouseButton>>()
        .press(MouseButton::Left);
    world.run_schedule(Update);
    assert!(!world.resource::<Time<Virtual>>().is_paused());
    assert!(world.resource::<CameraControl>().captured);
    let mouse = world.resource::<ButtonInput<MouseButton>>();
    assert!(mouse.pressed(MouseButton::Left));
    assert!(!mouse.just_pressed(MouseButton::Left));
    assert_eq!(*menu_visibility.single(world).unwrap(), Visibility::Hidden);
}

#[test]
fn loading_and_failed_reloads_keep_the_previous_scene_and_settings() {
    let (mut app, root) = menu_app();
    let world = app.world_mut();
    let previous = world
        .spawn((
            Name::new("Current building"),
            ChildOf(root),
            BuildingInstance::pending(Handle::default()),
        ))
        .id();
    let mut settings = world.resource::<DemoSettings>().clone();
    settings.stress = false;
    let candidate = queue_reload(world, root, settings);

    world.write_message(MenuAction::Resume);
    world.run_schedule(Update);
    assert_eq!(world.resource::<PauseMenu>().candidate, Some(candidate));
    assert_eq!(
        world.get::<Visibility>(candidate),
        Some(&Visibility::Hidden)
    );
    assert!(world.get_entity(previous).is_ok());
    assert!(world.resource::<DemoSettings>().stress);
    assert!(world.resource::<Time<Virtual>>().is_paused());

    world.write_message(MenuAction::Quit);
    world.run_schedule(Update);
    assert_eq!(
        world
            .resource_mut::<Messages<AppExit>>()
            .drain()
            .collect::<Vec<_>>(),
        [AppExit::Success]
    );
    assert_eq!(world.resource::<PauseMenu>().candidate, Some(candidate));

    world.get_mut::<BuildingInstance>(candidate).unwrap().error =
        Some("Building mesh unavailable".into());
    world.run_schedule(Update);
    assert!(world.get_entity(candidate).is_err());
    assert!(world.get_entity(previous).is_ok());
    assert!(world.resource::<DemoSettings>().stress);
    assert!(world.resource::<Time<Virtual>>().is_paused());
    let menu = world.resource::<PauseMenu>();
    assert!(menu.open && menu.candidate.is_none());
    let status = world
        .query_filtered::<&Text, With<Status>>()
        .single(world)
        .unwrap();
    assert_eq!(status.0, "Building mesh unavailable");
}

#[cfg(any(target_os = "windows", target_os = "linux", target_os = "macos"))]
#[test]
fn reload_rejects_invalid_files_and_stages_corrected_settings() {
    use std::{
        fs,
        time::{SystemTime, UNIX_EPOCH},
    };

    use bevy::ecs::system::RunSystemOnce;

    use super::reload::{begin_reload, read_reload_settings};

    // An absolute settings namespace resolves inside the workspace on all desktop platforms.
    let suffix = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let directory = std::path::absolute(format!(
        "../../tmp/reload-settings-{}-{suffix}",
        std::process::id()
    ))
    .unwrap();
    fs::create_dir_all(&directory).unwrap();
    let app_name = directory.to_str().unwrap();
    let path = directory.join("settings.toml");

    let defaults = read_reload_settings(app_name).unwrap();
    assert_eq!(
        defaults.scene_path(),
        Ok("buildings/rectangle.destruction.json")
    );
    assert!(defaults.stress && defaults.vfx);

    let (mut app, root) = menu_app();
    app.add_plugins(crate::DestructibleAssetPlugin);
    let world = app.world_mut();
    let previous = world
        .spawn((
            Name::new("Current building"),
            ChildOf(root),
            BuildingInstance::pending(Handle::default()),
        ))
        .id();
    world.resource_mut::<PauseMenu>().open = true;
    world.resource_mut::<Time<Virtual>>().pause();
    let reload = |world: &mut World| {
        world
            .run_system_once_with(
                |In((root, app_name)): In<(Entity, String)>,
                 mut commands: Commands,
                 server: Res<AssetServer>,
                 mut menu: ResMut<PauseMenu>| {
                    begin_reload(&mut commands, &server, root, &mut menu, &app_name);
                },
                (root, app_name.to_owned()),
            )
            .unwrap();
        world.run_schedule(Update);
    };

    for (contents, error_prefix) in [
        (b"\xff".as_slice(), "Could not read settings.toml"),
        (b"[demo_settings".as_slice(), "Invalid settings.toml"),
        (
            b"[demo_settings]\nscene = '../bridge.destruction.json'\nstress = false".as_slice(),
            "Scene must be a .destruction.json path relative to assets/.",
        ),
    ] {
        fs::write(&path, contents).unwrap();
        reload(world);
        assert!(world.resource::<PauseMenu>().candidate.is_none());
        let status = world
            .query_filtered::<&Text, With<Status>>()
            .single(world)
            .unwrap();
        assert!(status.0.starts_with(error_prefix), "{}", status.0);
        assert!(world.get_entity(previous).is_ok());
        assert!(world.resource::<DemoSettings>().stress);
        assert!(world.resource::<Time<Virtual>>().is_paused());
    }

    let new_scene = "buildings/bridge.destruction.json";
    fs::write(
        &path,
        format!("[demo_settings]\nscene = '{new_scene}'\nstress = false\nsoft_particles = false"),
    )
    .unwrap();
    reload(world);
    let menu = world.resource::<PauseMenu>();
    let candidate = menu.candidate.unwrap();
    assert_eq!(menu.status, "Loading scene…");
    assert_eq!(world.get::<ChildOf>(candidate).unwrap().parent(), root);
    assert_eq!(
        world.get::<Visibility>(candidate),
        Some(&Visibility::Hidden)
    );
    let pending = world.get::<PendingReload>(candidate).unwrap();
    assert_eq!(pending.settings.scene_path(), Ok(new_scene));
    assert!(!pending.settings.stress && !pending.settings.soft_particles);
    let asset = &world.get::<BuildingInstance>(candidate).unwrap().asset;
    assert_eq!(
        asset.path().unwrap().path(),
        std::path::Path::new(new_scene)
    );
    assert!(world.resource::<DemoSettings>().stress);
    assert!(world.get_entity(previous).is_ok());
    assert!(world.resource::<Time<Virtual>>().is_paused());

    fs::remove_file(path).unwrap();
    fs::remove_dir(directory).unwrap();
}

#[test]
fn ready_reload_publishes_the_candidate_and_resets_projectiles() {
    let (mut app, root) = menu_app();
    app.add_plugins(ProjectilePlugin)
        .init_resource::<Assets<Mesh>>()
        .init_resource::<Assets<StandardMaterial>>();
    let world = app.world_mut();
    let previous = world
        .spawn((
            Name::new("Current building"),
            ChildOf(root),
            BuildingInstance::pending(Handle::default()),
        ))
        .id();
    let camera = world
        .spawn((
            Name::new("Demo camera"),
            DemoCamera,
            FreeCamera::default(),
            DepthPrepass,
        ))
        .id();
    let launch = || LaunchRequest {
        origin: Vec3::Y,
        direction: Dir3::X,
        shape: ProjectileShape::Sphere,
    };
    world
        .resource_mut::<LaunchRequests>()
        .queue
        .push_back(launch());
    world.run_schedule(FixedUpdate);
    let projectile = world
        .query_filtered::<Entity, With<RigidProjectile>>()
        .single(world)
        .unwrap();
    assert_eq!(world.resource::<ImpactStats>().launched, 1);
    world
        .resource_mut::<LaunchRequests>()
        .queue
        .push_back(launch());

    let mut settings = world.resource::<DemoSettings>().clone();
    settings.vfx = false;
    settings.stress = false;
    settings.soft_particles = false;
    let publish = |world: &mut World, settings| {
        let candidate = queue_reload(world, root, settings);
        world.get_mut::<BuildingInstance>(candidate).unwrap().bounds = Some(BuildingBounds {
            min: Vec3::ZERO,
            max: Vec3::ONE,
        });
        world.run_schedule(Update);
        candidate
    };
    let candidate = publish(world, settings);

    assert!(world.get_entity(previous).is_err());
    assert!(world.get_entity(projectile).is_err());
    assert_eq!(
        world.get::<Visibility>(candidate),
        Some(&Visibility::Visible)
    );
    assert!(world.get::<PendingReload>(candidate).is_none());
    assert!(world.get::<DepthPrepass>(camera).is_none());
    assert!(world.resource::<LaunchRequests>().queue.is_empty());
    assert_eq!(world.resource::<ImpactStats>().launched, 0);
    assert!(!world.resource::<DemoSettings>().vfx);
    assert!(!world.resource::<DemoSettings>().stress);
    assert!(!world.resource::<VfxSettings>().enabled);
    assert!(!world.resource::<StressSettings>().enabled);
    assert!(!world.resource::<Time<Virtual>>().is_paused());
    assert!(world.resource::<CameraControl>().captured);
    let menu = world.resource::<PauseMenu>();
    assert!(!menu.open && menu.candidate.is_none() && menu.status.is_empty());

    let mut settings = world.resource::<DemoSettings>().clone();
    settings.soft_particles = true;
    let replacement = publish(world, settings);
    assert!(world.get_entity(candidate).is_err());
    assert_eq!(
        world.get::<Visibility>(replacement),
        Some(&Visibility::Visible)
    );
    assert!(world.get::<DepthPrepass>(camera).is_some());
}
