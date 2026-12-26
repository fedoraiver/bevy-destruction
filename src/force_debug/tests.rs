use super::*;

#[test]
fn dynamic_load_overlay_updates_heat_inspection_and_clears_when_disabled() {
    use crate::{
        force_samples::{ImpulseSample, record_force, record_impulse},
        scene::ChunkPrimitive,
        stress::BondStress,
        stress_runtime::StressSettings,
        test_fixtures::{BEAM, LEFT_BOND, LEFT_SUPPORT, RIGHT_BOND, RIGHT_SUPPORT, spawn_beam},
    };
    use avian3d::prelude::{Collider, Gravity};
    use bevy::{
        camera::{CameraProjection, RenderTargetInfo},
        gizmos::GizmoAsset,
        mesh::MeshTag,
    };

    let mut app = App::new();
    app.init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<CameraControl>()
        .init_resource::<Time<Fixed>>()
        .init_resource::<Gravity>()
        .init_resource::<StressSettings>()
        .init_resource::<Assets<DestructibleAsset>>()
        .init_resource::<Assets<GizmoAsset>>()
        .init_resource::<Assets<Mesh>>()
        .init_resource::<Assets<StandardMaterial>>()
        .add_message::<AssetEvent<DestructibleAsset>>()
        .add_plugins(ForceDebugPlugin);

    let world = app.world_mut();
    world.spawn((
        Window {
            focused: true,
            ..default()
        },
        PrimaryWindow,
    ));
    let projection = PerspectiveProjection::default();
    let mut camera = Camera::default();
    camera.computed.target_info = Some(RenderTargetInfo {
        physical_size: UVec2::splat(500),
        ..default()
    });
    camera.computed.clip_from_view = projection.get_clip_from_view();
    world.spawn((
        Name::new("Load inspection camera"),
        DemoCamera,
        camera,
        Projection::Perspective(projection),
        GlobalTransform::from_xyz(0.0, 1.1, 5.0),
    ));
    let building = spawn_beam(world, Vec3::ZERO);
    let chunk_ids = [LEFT_SUPPORT, BEAM, RIGHT_SUPPORT];
    let chunks = chunk_ids.map(|id| world.get::<BuildingInstance>(building).unwrap().chunks[id]);
    let body = world
        .spawn((
            Name::new("Dynamic inspection cluster"),
            ChildOf(building),
            RigidBody::Dynamic,
            GlobalTransform::IDENTITY,
            Cluster {
                chunks: chunk_ids.map(str::to_owned).to_vec(),
                anchored: false,
            },
        ))
        .id();
    let primitives = chunks.map(|chunk| {
        world.entity_mut(chunk).insert((
            ChildOf(body),
            ColliderOf { body },
            InheritedVisibility::VISIBLE,
        ));
        let primitive = world.get::<Children>(chunk).unwrap()[0];
        assert!(world.get::<ChunkPrimitive>(primitive).is_some());
        world.entity_mut(primitive).insert(MeshTag::new(0));
        primitive
    });
    world.get_mut::<ChunkInstance>(chunks[1]).unwrap().triangles = vec![[
        Vec3::new(-1.0, 1.0, 0.0),
        Vec3::new(1.0, 1.0, 0.0),
        Vec3::new(0.0, 1.25, 0.0),
    ]];
    for support in [chunks[0], chunks[2]] {
        let mut chunk = world.get_mut::<ChunkInstance>(support).unwrap();
        let center = chunk.transform.translation;
        chunk.triangles = vec![[
            center - Vec3::X * 0.1,
            center + Vec3::X * 0.1,
            center + Vec3::Y * 0.1,
        ]];
    }

    let load = |force_n, utilization| BondStress {
        force: [0.0, force_n, 0.0],
        moment: [0.0, 0.0, 2500.0],
        tension: force_n,
        compression: 0.0,
        shear: 0.0,
        utilization,
        strain_energy: 0.0,
        section_exact: true,
    };
    let mut samples = world.resource_mut::<ForceSamples>();
    record_force(
        &mut samples,
        DynamicForceSample {
            building,
            body,
            chunks: chunk_ids.map(str::to_owned).to_vec(),
            bonds: BTreeMap::from([
                (LEFT_BOND.into(), load(2000.0, 0.75)),
                (RIGHT_BOND.into(), load(1_500_000.0, 1.2)),
            ]),
            bond_signature: bond_signature([(LEFT_BOND, true), (RIGHT_BOND, true)]),
            captured_at: 0.0,
        },
    );
    for (chunk, impulse) in [
        (BEAM, Vec3::Y * 200.0),
        (BEAM, Vec3::Y * 1200.0),
        (BEAM, Vec3::ZERO),
        (BEAM, Vec3::splat(f32::NAN)),
        (LEFT_SUPPORT, Vec3::Y * 5000.0),
    ] {
        record_impulse(
            &mut samples,
            ImpulseSample {
                building,
                chunk: chunk.into(),
                impulse,
                captured_at: 0.0,
            },
        );
    }
    let mut keys = world.resource_mut::<ButtonInput<KeyCode>>();
    keys.press(KeyCode::Digit9);
    keys.press(KeyCode::AltLeft);
    app.update();

    let world = app.world_mut();
    let mut panels = world.query::<(Entity, &hud::ForceHud)>();
    let legend = panels
        .iter(world)
        .find_map(|(entity, panel)| matches!(panel, hud::ForceHud::Legend).then_some(entity))
        .unwrap();
    let inspector = panels
        .iter(world)
        .find_map(|(entity, panel)| matches!(panel, hud::ForceHud::Inspection).then_some(entity))
        .unwrap();
    let painted =
        |world: &World| primitives.map(|entity| world.get::<MeshTag>(entity).unwrap().value);
    let stats = world.resource::<ForceViewStats>();
    assert_eq!((stats.static_bonds, stats.dynamic_bonds), (0, 2));
    assert_eq!(stats.tinted_chunks, 3);
    assert_eq!(stats.force_arrows, 1);
    assert_eq!(stats.max_force_n, 1_500_000.0);
    let inspection = stats.inspected.as_ref().unwrap();
    assert_eq!(inspection.chunk, (building, BEAM.into()));
    assert_eq!(inspection.bonds[0].id, RIGHT_BOND);
    assert_eq!(inspection.impulse_ns, Some(1200.0));
    assert_eq!(painted(world), [HEAT_AMBER_TAG, HEAT_RED_TAG, HEAT_RED_TAG]);
    assert_eq!(world.get::<Node>(legend).unwrap().display, Display::Flex);
    assert_eq!(world.get::<Node>(inspector).unwrap().display, Display::Flex);
    let readout = &world.get::<Text>(inspector).unwrap().0;
    assert!(readout.contains("U 120.0%  Impact J/10 ms"));
    assert!(readout.contains("F 1.50 MN | M 2.50 kN*m"));
    assert!(readout.contains("Contact J 1.20 kN*s"));

    world
        .resource_mut::<ButtonInput<KeyCode>>()
        .clear_just_pressed(KeyCode::Digit9);
    let occluder = world
        .spawn((
            Name::new("Inspection occluder"),
            Collider::cuboid(1.0, 1.0, 1.0),
            Mesh3d(Handle::default()),
            GlobalTransform::from_xyz(0.0, 1.1, 2.0),
            InheritedVisibility::VISIBLE,
        ))
        .id();
    app.update();

    let world = app.world_mut();
    let stats = world.resource::<ForceViewStats>();
    assert_eq!(stats.pick_queries, 1);
    assert!(stats.inspected.is_none());
    assert_eq!(stats.force_arrows, 0);
    assert_eq!(world.get::<Node>(inspector).unwrap().display, Display::None);
    assert_eq!(painted(world), [HEAT_AMBER_TAG, HEAT_RED_TAG, HEAT_RED_TAG]);

    world.despawn(occluder);
    {
        let mut samples = world.resource_mut::<ForceSamples>();
        let bonds = &mut samples.dynamic[0].bonds;
        bonds.get_mut(LEFT_BOND).unwrap().moment[0] = f64::INFINITY;
        bonds.get_mut(RIGHT_BOND).unwrap().force[0] = f64::NAN;
    }
    app.update();

    let world = app.world_mut();
    let stats = world.resource::<ForceViewStats>();
    assert_eq!(stats.dynamic_bonds, 0);
    assert_eq!(stats.force_arrows, 0);
    let inspection = stats.inspected.as_ref().unwrap();
    assert_eq!(inspection.chunk, (building, BEAM.into()));
    assert!(inspection.bonds.is_empty());
    assert_eq!(inspection.impulse_ns, Some(1200.0));
    assert_eq!(painted(world), [0, 0, 0]);
    let readout = &world.get::<Text>(inspector).unwrap().0;
    assert!(readout.contains("No valid connection loads"));
    assert!(readout.contains("Contact J 1.20 kN*s"));

    let mut keys = world.resource_mut::<ButtonInput<KeyCode>>();
    keys.release(KeyCode::Digit9);
    keys.press(KeyCode::Digit9);
    app.update();
    let world = app.world();
    let samples = world.resource::<ForceSamples>();
    assert!(samples.dynamic.is_empty() && samples.impulses.is_empty());
    assert_eq!(painted(world), [0, 0, 0]);
    assert_eq!(world.get::<Node>(legend).unwrap().display, Display::None);
    assert_eq!(world.resource::<ForceViewStats>().dynamic_bonds, 0);
}

#[test]
fn force_directions_rotate_without_translation_and_obey_action_reaction() {
    let pose = GlobalTransform::from(
        Transform::from_xyz(17.0, -9.0, 3.0)
            .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2)),
    );
    let a = direction_on_chunk(&pose, [100.0, 0.0, 0.0], true).unwrap();
    let b = direction_on_chunk(&pose, [100.0, 0.0, 0.0], false).unwrap();
    assert!(a.distance(Vec3::Y) < 1e-6);
    assert!((a + b).length() < 1e-7);
    assert!(direction_on_chunk(&pose, [0.0; 3], true).is_none());
}

#[test]
fn heat_levels_use_inclusive_capacity_thresholds() {
    assert_eq!(heat_tag(0.499), 0);
    assert_eq!(heat_tag(0.5), HEAT_AMBER_TAG);
    assert_eq!(heat_tag(0.999), HEAT_AMBER_TAG);
    assert_eq!(heat_tag(1.0), HEAT_RED_TAG);
}

#[test]
fn building_load_changes_hide_only_its_stale_force_results_until_the_next_fixed_step() {
    use std::time::Duration;

    use crate::{
        physics::DestructionPhysicsPlugin,
        stress::NodeLoad,
        stress_runtime::StressRuntimePlugin,
        test_fixtures::{BEAM, RIGHT_BOND, spawn_beam},
    };
    use bevy::{gizmos::GizmoAsset, time::TimeUpdateStrategy};

    let mut app = App::new();
    let step = Duration::from_secs_f64(1.0 / 60.0);
    app.add_plugins((MinimalPlugins, TransformPlugin, PhysicsPlugins::default()))
        .init_resource::<Assets<DestructibleAsset>>()
        .init_resource::<Assets<GizmoAsset>>()
        .init_resource::<Assets<Mesh>>()
        .init_resource::<Assets<StandardMaterial>>()
        .init_resource::<Aim>()
        .init_resource::<ForceSamples>()
        .init_resource::<ForceViewStats>()
        .insert_resource(ForceCapture { enabled: true })
        .insert_resource(Time::<Fixed>::from_hz(60.0))
        .insert_resource(TimeUpdateStrategy::ManualDuration(step))
        .init_gizmo_group::<ForceGizmos>()
        .add_plugins((DestructionPhysicsPlugin, StressRuntimePlugin))
        .add_systems(
            PostUpdate,
            (prune_samples, draw)
                .chain()
                .after(TransformSystems::Propagate),
        );
    app.finish();
    app.cleanup();
    app.update();
    let building = spawn_beam(app.world_mut(), Vec3::ZERO);
    let other = spawn_beam(app.world_mut(), Vec3::X * 8.0);
    let asset = app
        .world()
        .get::<BuildingInstance>(building)
        .unwrap()
        .asset
        .clone();
    app.world_mut()
        .get_mut::<BuildingInstance>(other)
        .unwrap()
        .asset = asset;
    let [first_bond, other_bond] = [building, other]
        .map(|entity| app.world().get::<BuildingInstance>(entity).unwrap().bonds[RIGHT_BOND]);
    assert_ne!(first_bond, other_bond);
    app.world_mut()
        .get_mut::<BondInstance>(first_bond)
        .unwrap()
        .active = false;
    assert!(app.world().get::<BondInstance>(other_bond).unwrap().active);
    app.world_mut()
        .get_mut::<BondInstance>(first_bond)
        .unwrap()
        .active = true;
    for _ in 0..5 {
        app.update();
    }

    let view = |app: &App| {
        let stats = app.world().resource::<ForceViewStats>();
        (stats.static_bonds, stats.max_force_n)
    };
    let (visible_bonds, unloaded_force) = view(&app);
    assert_eq!(visible_bonds, 4);
    let force = |app: &App| {
        app.world().get::<StressState>(building).unwrap().bonds[RIGHT_BOND]
            .stress
            .force[1]
            .abs()
    };
    let draw_without_fixed_step = |app: &mut App| {
        let now = app.world().resource::<Time<Fixed>>().elapsed();
        app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::ZERO));
        app.update();
        assert_eq!(app.world().resource::<Time<Fixed>>().elapsed(), now);
        assert_eq!(view(app), (2, unloaded_force));
    };
    let resume_fixed_step = |app: &mut App| {
        app.insert_resource(TimeUpdateStrategy::ManualDuration(step));
        app.update();
        assert_eq!(view(app).0, 4);
    };
    let original_force = force(&app);
    let other_solves = app
        .world()
        .get::<StressState>(other)
        .unwrap()
        .numerical_solves;

    app.world_mut()
        .entity_mut(building)
        .insert(StructuralLoads {
            by_chunk: BTreeMap::from([(
                BEAM.into(),
                NodeLoad {
                    force: [0.0, -1000.0, 0.0],
                    moment: [0.0; 3],
                },
            )]),
        });
    draw_without_fixed_step(&mut app);
    resume_fixed_step(&mut app);
    let loaded_force = force(&app);
    assert!(loaded_force > original_force + 400.0);

    app.world_mut()
        .get_mut::<StructuralLoads>(building)
        .unwrap()
        .by_chunk
        .get_mut(BEAM)
        .unwrap()
        .force[1] *= 2.0;
    draw_without_fixed_step(&mut app);
    resume_fixed_step(&mut app);
    assert!(force(&app) > loaded_force + 400.0);

    app.world_mut()
        .entity_mut(building)
        .remove::<StructuralLoads>();
    draw_without_fixed_step(&mut app);
    resume_fixed_step(&mut app);
    assert_eq!(force(&app), original_force);
    assert_eq!(
        app.world()
            .get::<StressState>(other)
            .unwrap()
            .numerical_solves,
        other_solves
    );
}

#[test]
fn inspector_prioritizes_utilization_over_force_and_shows_at_most_three_bonds() {
    let mut bonds = [
        ("c", 0.7, 60.0),
        ("b", 0.7, 100.0),
        ("a", 1.0, 20.0),
        ("d", 0.1, 300.0),
    ]
    .into_iter()
    .map(|(id, utilization, force_n)| InspectionBond {
        direction: Some(Vec3::Y),
        readout: ForceBondReadout {
            id: id.into(),
            force_n,
            moment_nm: 3.0,
            utilization,
            impact: id == "a",
        },
    })
    .collect::<Vec<_>>();
    order_inspection_bonds(&mut bonds);
    assert_eq!(
        bonds
            .iter()
            .map(|bond| bond.readout.id.as_str())
            .collect::<Vec<_>>(),
        ["a", "b", "c"],
    );
    let text = inspection_text(&ForceInspection {
        chunk: (Entity::PLACEHOLDER, "test".into()),
        bonds: bonds.into_iter().map(|bond| bond.readout).collect(),
        impulse_ns: Some(5.0),
    });
    assert!(text.contains("U 100.0%  Impact J/10 ms"));
    assert!(text.contains("F 20.00 N | M 3.00 N*m"));
    assert!(text.contains("Contact J 5.00 N*s"));
}

#[test]
fn inspector_tracks_input_target_lifetime_and_asset_changes() {
    use bevy::camera::{CameraProjection, RenderTargetInfo};

    let mut app = App::new();
    app.init_resource::<CameraControl>()
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<Aim>()
        .add_message::<AssetEvent<DestructibleAsset>>()
        .insert_resource(ForceCapture { enabled: true })
        .add_systems(Update, (toggle, pick_target).chain());
    let world = app.world_mut();
    let window = world
        .spawn((
            Window {
                focused: true,
                ..default()
            },
            PrimaryWindow,
        ))
        .id();
    let projection = PerspectiveProjection {
        aspect_ratio: 1.0,
        ..default()
    };
    let mut camera = Camera::default();
    camera.computed.target_info = Some(RenderTargetInfo {
        physical_size: UVec2::splat(500),
        ..default()
    });
    camera.computed.clip_from_view = projection.get_clip_from_view();
    let camera = world
        .spawn((
            camera,
            Projection::Perspective(projection),
            GlobalTransform::from_xyz(0.0, 0.0, 5.0),
            DemoCamera,
        ))
        .id();
    let building = world.spawn_empty().id();
    let body = world
        .spawn((
            Name::new("Force inspection body"),
            GlobalTransform::IDENTITY,
            RigidBody::Static,
            ChildOf(building),
            Cluster {
                chunks: vec!["front".into()],
                anchored: true,
            },
        ))
        .id();
    let front = world
        .spawn((
            Name::new("Front force inspection target"),
            ChildOf(body),
            GlobalTransform::IDENTITY,
            InheritedVisibility::VISIBLE,
            ChunkInstance {
                alive: true,
                triangles: vec![[
                    Vec3::new(-1.0, -1.0, 0.0),
                    Vec3::new(1.0, -1.0, 0.0),
                    Vec3::Y,
                ]],
                transform: Transform::IDENTITY,
                mass_properties: avian3d::prelude::MassProperties3d::ZERO,
                material: "concrete".into(),
            },
        ))
        .id();
    world.entity_mut(front).insert(ColliderOf { body });
    let mut instance = BuildingInstance::pending(Handle::default());
    instance.chunks.insert("front".into(), front);
    world.entity_mut(building).insert(instance);

    app.update();
    assert!(!app.world().resource::<Aim>().queried);
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::AltLeft);
    app.update();
    assert_eq!(
        app.world().resource::<Aim>().hit.as_ref().unwrap().key,
        (building, "front".into())
    );

    let assert_pick_unavailable = |app: &mut App| {
        app.update();
        let aim = app.world().resource::<Aim>();
        assert!(!aim.queried);
        assert!(aim.hit.is_none());
    };
    app.world_mut().entity_mut(camera).remove::<DemoCamera>();
    assert_pick_unavailable(&mut app);
    app.world_mut().entity_mut(camera).insert(DemoCamera);

    app.world_mut().get_mut::<Camera>(camera).unwrap().is_active = false;
    assert_pick_unavailable(&mut app);
    let mut view = app.world_mut().get_mut::<Camera>(camera).unwrap();
    view.is_active = true;
    let target = view.computed.target_info.take().unwrap();
    assert_pick_unavailable(&mut app);
    app.world_mut()
        .get_mut::<Camera>(camera)
        .unwrap()
        .computed
        .target_info = Some(RenderTargetInfo {
        physical_size: UVec2::ZERO,
        ..target
    });
    assert_pick_unavailable(&mut app);
    app.world_mut()
        .get_mut::<Camera>(camera)
        .unwrap()
        .computed
        .target_info = Some(target);
    app.update();
    assert!(app.world().resource::<Aim>().hit.is_some());

    app.world_mut()
        .entity_mut(front)
        .insert(InheritedVisibility::HIDDEN);
    app.update();
    let aim = app.world().resource::<Aim>();
    assert!(aim.queried);
    assert!(aim.hit.is_none());
    app.world_mut()
        .entity_mut(front)
        .insert(InheritedVisibility::VISIBLE);

    let former_owner = app.world_mut().spawn_empty().id();
    app.world_mut()
        .entity_mut(body)
        .insert(ChildOf(former_owner));
    app.update();
    let aim = app.world().resource::<Aim>();
    assert!(aim.queried);
    assert!(aim.hit.is_none());
    app.world_mut().entity_mut(body).insert(ChildOf(building));
    app.update();
    assert!(app.world().resource::<Aim>().hit.is_some());

    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .release(KeyCode::AltLeft);
    app.update();
    assert!(app.world().resource::<Aim>().hit.is_none());

    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::AltRight);
    app.update();
    assert!(app.world().resource::<Aim>().hit.is_some());
    app.world_mut().get_mut::<Window>(window).unwrap().focused = false;
    app.update();
    assert!(!app.world().resource::<Aim>().queried);
    assert!(app.world().resource::<Aim>().hit.is_none());
    app.world_mut().get_mut::<Window>(window).unwrap().focused = true;
    app.update();
    assert!(app.world().resource::<Aim>().hit.is_some());

    app.world_mut().resource_mut::<ForceCapture>().enabled = false;
    for point in app
        .world_mut()
        .get_mut::<ChunkInstance>(front)
        .unwrap()
        .triangles
        .iter_mut()
        .flatten()
    {
        point.z = -1.0;
    }
    app.world_mut()
        .write_message(AssetEvent::<DestructibleAsset>::Modified {
            id: AssetId::default(),
        });
    // Stay disabled beyond the message's lifetime before inspecting the changed geometry.
    for _ in 0..3 {
        app.update();
    }
    app.world_mut().resource_mut::<ForceCapture>().enabled = true;
    app.update();
    let hit = app.world().resource::<Aim>().hit.as_ref().unwrap();
    assert!((hit.point.z + 1.0).abs() < 1e-5);

    app.world_mut().despawn(building);
    app.update();
    assert!(app.world().resource::<Aim>().hit.is_none());

    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::Numpad9);
    app.update();
    assert!(!app.world().resource::<ForceCapture>().enabled);
    assert!(!app.world().resource::<Aim>().queried);
}

#[test]
fn dead_or_split_members_cannot_reuse_a_dynamic_force_frame() {
    let mut world = World::new();
    let building = world.spawn_empty().id();
    let body = world
        .spawn((
            Name::new("Original force body"),
            GlobalTransform::IDENTITY,
            RigidBody::Dynamic,
        ))
        .id();
    let other = world
        .spawn((
            Name::new("Other force body"),
            GlobalTransform::IDENTITY,
            RigidBody::Dynamic,
        ))
        .id();
    let mut instance = BuildingInstance::pending(Handle::default());
    for id in ["a", "b"] {
        let entity = world
            .spawn((
                Name::new(format!("Force member {id}")),
                GlobalTransform::IDENTITY,
                ChunkInstance {
                    alive: true,
                    triangles: Vec::new(),
                    transform: Transform::IDENTITY,
                    mass_properties: MassProperties3d::ZERO,
                    material: "concrete".into(),
                },
            ))
            .id();
        world.entity_mut(entity).insert(ColliderOf { body });
        instance.chunks.insert(id.into(), entity);
    }
    let a = instance.chunks["a"];
    let b = instance.chunks["b"];
    let bond = world
        .spawn((
            Name::new("Force test bond"),
            crate::scene::BondOfBuilding { building },
            BondInstance {
                id: "a-b".into(),
                endpoints: [a, b],
                active: true,
            },
        ))
        .id();
    instance.bonds.insert("a-b".into(), bond);
    let sample = DynamicForceSample {
        building,
        body,
        chunks: vec!["a".into(), "b".into()],
        bonds: BTreeMap::new(),
        bond_signature: bond_signature([("a-b", true)]),
        captured_at: 0.0,
    };
    let mut cluster = Cluster {
        chunks: sample.chunks.clone(),
        anchored: false,
    };
    let parent = ChildOf(building);
    let current = |world: &World, cluster: &Cluster, parent: &ChildOf| {
        sample_members_current(
            &sample,
            &instance,
            cluster,
            parent,
            |entity| {
                world
                    .get::<ChunkInstance>(entity)
                    .map(|chunk| (chunk, world.get::<ColliderOf>(entity)))
            },
            || bond_signature([("a-b", world.get::<BondInstance>(bond).unwrap().active)]),
        )
    };
    assert!(current(&world, &cluster, &parent));
    assert!(!current(&world, &cluster, &ChildOf(other)));
    world.get_mut::<ChunkInstance>(b).unwrap().alive = false;
    assert!(!current(&world, &cluster, &parent));
    world.get_mut::<ChunkInstance>(b).unwrap().alive = true;
    world.entity_mut(b).insert(ColliderOf { body: other });
    assert!(!current(&world, &cluster, &parent));
    world.entity_mut(b).remove::<ColliderOf>();
    assert!(!current(&world, &cluster, &parent));
    world.entity_mut(b).insert(ColliderOf { body });
    cluster.chunks.pop();
    assert!(!current(&world, &cluster, &parent));
    cluster.chunks.push("b".into());
    assert!(current(&world, &cluster, &parent));
    world.get_mut::<BondInstance>(bond).unwrap().active = false;
    assert!(!current(&world, &cluster, &parent));
}
