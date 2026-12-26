use super::*;
use crate::{
    asset::DestructibleAsset,
    camera::CameraControl,
    projectiles::{LaunchRequests, ProjectileShape},
    scene::DemoCamera,
    vfx::BreakBurst,
};
use avian3d::collider_tree::ColliderTrees;
use bevy::{
    camera::{CameraProjection, RenderTargetInfo},
    picking::Pickable,
    scene::ScenePlugin,
};

fn tool_app() -> App {
    let mut app = App::new();
    app.init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<ButtonInput<MouseButton>>()
        .init_resource::<CameraControl>()
        .init_resource::<LaunchRequests>()
        .init_resource::<Assets<DestructibleAsset>>()
        .init_resource::<ColliderTrees>()
        .add_message::<BreakBurst>()
        .add_plugins(InteractionPlugin);
    app
}

#[test]
fn toolbar_shortcuts_move_the_highlight_in_the_same_update() {
    let mut app = tool_app();
    app.add_plugins((MinimalPlugins, AssetPlugin::default(), ScenePlugin));
    let world = app.world_mut();
    world.spawn(Window {
        focused: true,
        ..default()
    });
    world.spawn((DemoCamera, Camera::default(), Transform::IDENTITY));
    app.update();

    let world = app.world_mut();
    let mut slots = world.query_filtered::<(Entity, &Name, &ChildOf), With<hud::ToolbarSlot>>();
    let mut labels = world.query::<(&Text, &ChildOf)>();
    assert_eq!(slots.iter(world).count(), 3);
    let slots = [
        ("Remove fragment", "1"),
        ("Launch steel ball", "2"),
        ("Launch rigid cube", "3"),
    ]
    .map(|(name, key)| {
        let (slot, _, parent) = slots
            .iter(world)
            .find(|(_, slot_name, _)| slot_name.as_str() == name)
            .unwrap();
        assert!(labels.iter(world).any(|(text, label_parent)| {
            text.0 == key && label_parent.parent() == parent.parent()
        }));
        slot
    });
    let mut pickable = world.query_filtered::<Option<&Pickable>, With<Node>>();
    assert!(pickable.iter(world).count() > slots.len());
    assert!(
        pickable
            .iter(world)
            .all(|value| value == Some(&Pickable::IGNORE))
    );

    let colors = |world: &World| {
        slots.map(|entity| {
            (
                *world.get::<BorderColor>(entity).unwrap(),
                world.get::<BackgroundColor>(entity).unwrap().0,
            )
        })
    };
    let [selected, idle, third] = colors(world);
    assert_ne!(selected.0, idle.0);
    assert_ne!(selected.1, idle.1);
    assert_eq!(third, idle);

    world
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::Digit2);
    world.run_schedule(Update);
    assert_eq!(colors(world), [idle, selected, idle]);
    world.resource_mut::<ButtonInput<KeyCode>>().reset_all();
    world
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::Digit3);
    world
        .resource_mut::<ButtonInput<MouseButton>>()
        .press(MouseButton::Left);
    world.run_schedule(Update);
    assert_eq!(colors(world), [idle, idle, selected]);
    let launches = &world.resource::<LaunchRequests>().queue;
    assert_eq!(launches.len(), 1);
    assert!(matches!(launches[0].shape, ProjectileShape::Cube));

    let last_changed = |world: &World| {
        slots.map(|entity| {
            let slot = world.entity(entity);
            (
                slot.get_ref::<BorderColor>().unwrap().last_changed(),
                slot.get_ref::<BackgroundColor>().unwrap().last_changed(),
            )
        })
    };
    let before = last_changed(world);
    world.resource_mut::<ButtonInput<KeyCode>>().reset_all();
    world
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::Digit3);
    world.resource_mut::<ButtonInput<MouseButton>>().clear();
    world.run_schedule(Update);
    assert_eq!(last_changed(world), before);
    assert_eq!(world.resource::<LaunchRequests>().queue.len(), 1);
}

#[test]
fn remove_uses_the_viewport_center_after_recapture() {
    let mut app = tool_app();
    let world = app.world_mut();
    let size = UVec2::new(640, 400);
    let window = world
        .spawn(Window {
            focused: false,
            resolution: bevy::window::WindowResolution::new(size.x, size.y),
            ..default()
        })
        .id();
    let projection = PerspectiveProjection::default();
    let transform = Transform::from_xyz(3.0, 4.0, 5.0).looking_to(Vec3::X, Vec3::Y);
    let click = |world: &mut World| {
        let mut buttons = world.resource_mut::<ButtonInput<MouseButton>>();
        buttons.reset_all();
        buttons.press(MouseButton::Left);
        world.run_schedule(Update);
    };
    click(world);
    assert!(world.resource::<Messages<DamageRequest>>().is_empty());
    world.get_mut::<Window>(window).unwrap().focused = true;
    world.resource_mut::<CameraControl>().suppress_click = true;
    click(world);
    assert!(world.resource::<Messages<DamageRequest>>().is_empty());

    world.resource_mut::<CameraControl>().suppress_click = false;
    click(world);
    assert!(world.resource::<Messages<DamageRequest>>().is_empty());

    let camera = world.spawn((DemoCamera, Camera::default(), transform)).id();
    click(world);
    assert!(world.resource::<Messages<DamageRequest>>().is_empty());

    let mut camera = world.get_mut::<Camera>(camera).unwrap();
    camera.computed.clip_from_view = projection.get_clip_from_view();
    camera.computed.target_info = Some(RenderTargetInfo {
        physical_size: size,
        ..default()
    });
    click(world);
    let requests: Vec<_> = world
        .resource_mut::<Messages<DamageRequest>>()
        .drain()
        .collect();
    assert_eq!(requests.len(), 1);
    let ray = requests[0].ray;
    assert!((*ray.direction - Vec3::X).length() < 1e-5);
    assert!((ray.origin - transform.translation - Vec3::X * projection.near).length() < 1e-5);
    assert!(world.resource::<LaunchRequests>().queue.is_empty());
}

#[test]
fn damage_resumes_when_the_scene_asset_is_available_and_emits_once_per_hit_chunk() {
    use crate::{
        DestructionPhysicsPlugin, PhysicsPlugins,
        scene::{BondInstance, RemovedChunk},
        test_fixtures::{BEAM, LEFT_SUPPORT, RIGHT_SUPPORT, spawn_beam},
    };
    use avian3d::prelude::Gravity;
    use bevy::time::TimeUpdateStrategy;

    let mut app = App::new();
    app.add_plugins((MinimalPlugins, TransformPlugin, PhysicsPlugins::default()))
        .init_resource::<Assets<Mesh>>()
        .init_resource::<Assets<StandardMaterial>>()
        .init_resource::<Assets<DestructibleAsset>>()
        .insert_resource(Time::<Fixed>::from_hz(60.0))
        .insert_resource(TimeUpdateStrategy::ManualDuration(
            std::time::Duration::from_secs_f64(1.0 / 60.0),
        ))
        .insert_resource(Gravity(Vec3::ZERO))
        .add_plugins(DestructionPhysicsPlugin)
        .add_message::<DamageRequest>()
        .add_message::<BreakBurst>()
        .add_systems(Update, apply_damage);
    let building = spawn_beam(app.world_mut(), Vec3::ZERO);
    app.finish();
    app.cleanup();
    app.update();
    app.update();

    let world = app.world_mut();
    let mut instance = world.get_mut::<BuildingInstance>(building).unwrap();
    let beam = instance.chunks[BEAM];
    let asset = std::mem::take(&mut instance.asset);
    let ray = Ray3d::new(Vec3::new(-0.8, 1.1, 2.0), Dir3::NEG_Z);
    world.write_message(DamageRequest { ray });
    world.run_schedule(Update);
    assert!(world.get::<ChunkInstance>(beam).unwrap().alive);
    assert!(world.resource::<Messages<BreakBurst>>().is_empty());

    world.get_mut::<BuildingInstance>(building).unwrap().asset = asset;
    world.write_message(DamageRequest { ray });
    world.write_message(DamageRequest { ray });
    world.run_schedule(Update);

    assert!(!world.get::<ChunkInstance>(beam).unwrap().alive);
    assert!(world.get::<RemovedChunk>(beam).is_some());
    let instance = world.get::<BuildingInstance>(building).unwrap();
    for support in [LEFT_SUPPORT, RIGHT_SUPPORT] {
        assert!(
            world
                .get::<ChunkInstance>(instance.chunks[support])
                .unwrap()
                .alive
        );
    }
    assert!(
        instance
            .bonds
            .values()
            .all(|entity| !world.get::<BondInstance>(*entity).unwrap().active)
    );

    let mut bursts = world.resource_mut::<Messages<BreakBurst>>();
    let mut bursts = bursts.drain();
    let burst = bursts.next().unwrap();
    assert!(bursts.next().is_none());
    assert_eq!(burst.surfaces.len(), 4);
    let distance = |surface: &crate::vfx::EmissionSurface| {
        let [a, b, c] = surface.triangle;
        ((a + b + c) / 3.0).distance_squared(burst.point)
    };
    assert!(distance(&burst.surfaces[0]) < distance(&burst.surfaces[3]));
    assert!(
        burst
            .surfaces
            .windows(2)
            .all(|pair| distance(&pair[0]) <= distance(&pair[1]))
    );
}

fn face(z: f32) -> [[Vec3; 3]; 1] {
    [[
        Vec3::new(0.0, 0.0, z),
        Vec3::new(10.0, 0.0, z),
        Vec3::new(0.0, 10.0, z),
    ]]
}
#[test]
fn selection_uses_surface_distance_and_rejects_back_wall() {
    let point = Vec3::new(0.05, 0.05, 0.0);
    assert!(surface_distance(&face(0.0), point, Vec3::Z).unwrap() < 0.001);
    assert!(surface_distance(&face(-0.2), point, Vec3::Z).is_none());
    assert!(surface_distance(&face(0.0), point, -Vec3::Z).is_none());
    assert!(
        surface_distance(&face(0.0), Vec3::new(-1.0, 0.0, 0.0), Vec3::Z).unwrap() > BREAK_RADIUS
    );
}

#[test]
fn triangle_projection_respects_finite_edges_and_the_face_tolerance() {
    let triangle = [Vec3::ZERO, Vec3::X, Vec3::Y];
    for (point, closest) in [
        (Vec3::new(0.25, -0.2, 0.03), Vec3::new(0.25, 0.0, 0.0)),
        (Vec3::new(1.4, -0.2, 0.03), Vec3::X),
        (Vec3::new(0.25, -5e-8, 0.03), Vec3::new(0.25, -5e-8, 0.0)),
    ] {
        assert_eq!(closest_on_triangle(triangle, point, Vec3::Z), closest);
    }
}

#[test]
fn tilted_surface_depth_is_measured_along_the_hit_normal() {
    let triangles = [[Vec3::ZERO, Vec3::X, Vec3::new(0.0, 0.8, 0.6)]];
    let center = Vec3::new(0.25, 0.2, 0.15);
    let geometric_normal = Vec3::new(0.0, -0.6, 0.8);
    let within = center + geometric_normal * 0.099;
    let beyond = center + geometric_normal * 0.101;
    let distance = surface_distance(&triangles, within, Vec3::Z).unwrap();
    assert!((distance - 0.099).abs() < 1e-6);
    assert!(surface_distance(&triangles, beyond, Vec3::Z).is_none());
}

#[test]
fn fracture_feedback_uses_each_moving_cluster_pose() {
    use crate::fracture_detail::ContactPatch;
    use crate::scene::{spawn_bonds, spawn_patches};
    let mut world = World::new();
    let mut manifest = crate::test_fixtures::beam_manifest();
    let template = manifest.bonds[0].clone();
    manifest.bonds = [("ab", "a", "b"), ("cd", "c", "d")]
        .map(|(id, a, b)| crate::asset::BondRecord {
            id: id.into(),
            a: a.into(),
            b: b.into(),
            center: [0.0; 3],
            normal: Vec3::Y.to_array(),
            patches: vec![crate::asset::BondPatchRecord {
                center: [0.0; 3],
                vertices: vec![
                    [-0.05, 0.0, -0.05],
                    [-0.05, 0.0, 0.05],
                    [0.05, 0.0, 0.05],
                    [0.05, 0.0, -0.05],
                ],
                ..template.patches[0].clone()
            }],
            ..template.clone()
        })
        .into();
    let root = world.spawn(Transform::IDENTITY).id();
    let mut instance = BuildingInstance::pending(Handle::default());
    let poses = [
        Transform::from_xyz(4.0, 2.0, 1.0).with_rotation(Quat::from_rotation_z(0.3)),
        Transform::from_xyz(-8.0, 3.0, -2.0).with_rotation(Quat::from_rotation_y(0.7)),
    ];
    let triangle = [Vec3::ZERO, Vec3::X, Vec3::Z];
    let mut patches = Vec::new();
    for ((id, a, b), pose) in [("ab", "a", "b"), ("cd", "c", "d")].into_iter().zip(poses) {
        let body = world
            .spawn((
                ChildOf(root),
                pose,
                GlobalTransform::from(pose),
                RigidBody::Dynamic,
                crate::physics::Cluster {
                    chunks: vec![a.into(), b.into()],
                    anchored: false,
                },
                Position(pose.translation),
                Rotation(pose.rotation),
            ))
            .id();
        for chunk_id in [a, b] {
            let entity = world
                .spawn((
                    ChildOf(body),
                    Transform::IDENTITY,
                    GlobalTransform::from(pose),
                    ColliderOf { body },
                    ChunkInstance {
                        alive: true,
                        triangles: Vec::new(),
                        transform: Transform::IDENTITY,
                        mass_properties: MassProperties3d::ZERO,
                        material: "concrete".into(),
                    },
                ))
                .id();
            instance.chunks.insert(chunk_id.into(), entity);
        }
        patches.push(ContactPatch {
            id: id.into(),
            bond_id: id.into(),
            a: a.into(),
            b: b.into(),
            normal: Vec3::Y,
            triangles: vec![triangle],
            area: 0.5,
            rims: Vec::new(),
        });
    }
    let mut commands = world.commands();
    spawn_bonds(&mut commands, root, &mut instance, &manifest.bonds);
    spawn_patches(
        &mut commands,
        root,
        &mut instance,
        std::sync::Arc::new(patches),
    );
    world.flush();
    let burst = build_bond_feedback(
        &instance,
        &manifest,
        &["ab".into(), "cd".into()],
        |entity| {
            (
                world.get::<ChunkInstance>(entity).unwrap(),
                world.get::<ColliderOf>(entity).map(|owner| owner.body),
            )
        },
        instance
            .patches
            .iter()
            .map(|&entity| world.get::<PatchInstance>(entity).unwrap().patch()),
        |body| {
            let body = body.unwrap();
            Transform::from_translation(world.get::<Position>(body).unwrap().0)
                .with_rotation(world.get::<Rotation>(body).unwrap().0)
        },
    )
    .unwrap();
    // 保留原有的连接 ID 输入顺序和种子，以便重放相同的断裂特效。
    assert_eq!(burst.seed, 0xfc179f83ee0724dd);
    assert_eq!(burst.surfaces.len(), 2);
    for (surface, pose) in burst.surfaces.iter().zip(poses) {
        for (actual, local) in surface.triangle.iter().zip(triangle) {
            assert!(actual.distance(pose.transform_point(local)) < 1e-5);
        }
        assert!(surface.normal.distance(pose.rotation * Vec3::Y) < 1e-5);
    }
}
