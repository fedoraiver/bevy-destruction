use super::geometry_cache::{SurfaceSource, prepare_surface_masks};
use super::*;
use crate::{asset::ChunkRecord, fracture_detail::RimEdge};
use bevy::{ecs::relationship::RelationshipTarget, mesh::VertexAttributeValues};

fn instantiation_app(mut app: App) -> App {
    use bevy::{gltf::GltfPlugin, scene::ScenePlugin, world_serialization::WorldAsset};

    app.add_plugins((
        MinimalPlugins,
        AssetPlugin {
            file_path: std::path::absolute(crate::test_fixtures::asset_root())
                .unwrap()
                .to_string_lossy()
                .into_owned(),
            ..default()
        },
        ScenePlugin,
        GltfPlugin::default(),
        crate::asset::DestructibleAssetPlugin,
    ))
    .init_asset::<WorldAsset>()
    .init_asset::<Mesh>()
    .init_asset::<Image>()
    .init_asset::<BuildingMaterial>()
    .init_asset::<ShaderBuffer>()
    .init_resource::<DemoSettings>()
    .init_resource::<RimMaterials>()
    .init_resource::<GeometryCache>()
    .init_resource::<SurfaceMeshCache>()
    .init_resource::<DetailStats>()
    .add_systems(Update, (instantiate_pending, update_hint).chain());
    app.finish();
    app.cleanup();
    app
}

fn wait_for_building(app: &mut App, root: Entity) {
    use std::time::{Duration, Instant};

    let start = Instant::now();
    loop {
        let building = app.world().get::<BuildingInstance>(root).unwrap();
        if building.bounds.is_some() || building.error.is_some() {
            return;
        }
        assert!(
            start.elapsed() < Duration::from_secs(30),
            "asset loading did not settle: {:?}",
            app.world()
                .resource::<AssetServer>()
                .get_load_states(building.asset.id())
        );
        app.update();
        std::thread::sleep(Duration::from_millis(1));
    }
}

#[test]
fn scene_publishes_loaded_building_indices_and_shares_geometry_with_reload_candidate() {
    use crate::{menu::PendingReload, physics::NeedsClusterRebuild};
    use bevy::core_pipeline::prepass::DepthPrepass;

    let mut app = instantiation_app(App::new());
    app.add_systems(Startup, setup);
    app.update();

    let root = app
        .world_mut()
        .query_filtered::<Entity, With<BuildingInstance>>()
        .single(app.world())
        .unwrap();
    wait_for_building(&mut app, root);

    let world = app.world_mut();
    let camera = world
        .query_filtered::<Entity, With<DemoCamera>>()
        .single(world)
        .unwrap();
    assert!(world.get::<DepthPrepass>(camera).is_some());
    let building = world.get::<BuildingInstance>(root).unwrap();
    assert_eq!(building.error, None);
    assert!(world.get::<NeedsClusterRebuild>(root).is_some());
    let bounds = building.bounds.unwrap();
    assert!(bounds.min.is_finite() && bounds.max.cmpgt(bounds.min).all());

    let assets = world.resource::<Assets<DestructibleAsset>>();
    let manifest = &assets.get(&building.asset).unwrap().manifest;
    assert_eq!(building.chunks.len(), manifest.chunks.len());
    for record in &manifest.chunks {
        let entity = building.chunks[&record.id];
        let chunk = world.get::<ChunkInstance>(entity).unwrap();
        assert!(chunk.alive);
        assert!(!chunk.triangles.is_empty());
        assert!(world.get::<Collider>(entity).is_some());
        assert_eq!(world.get::<ChunkIdentity>(entity).unwrap().building, root);
    }
    assert_eq!(building.bonds.len(), manifest.bonds.len());
    for record in &manifest.bonds {
        let entity = building.bonds[&record.id];
        let bond = world.get::<BondInstance>(entity).unwrap();
        assert!(bond.active);
        assert_eq!(
            bond.endpoints,
            [building.chunks[&record.a], building.chunks[&record.b]]
        );
        assert_eq!(world.get::<BondOfBuilding>(entity).unwrap().building, root);
    }

    let patch = world.get::<PatchInstance>(building.patches[0]).unwrap();
    let geometry = patch.geometry.clone();
    let chunk_id = patch.patch().a.clone();
    let source_chunk = building.chunks[&chunk_id];
    let asset = building.asset.clone();
    let parent = world.get::<ChildOf>(root).unwrap().parent();
    let mut candidate_settings = world.resource::<DemoSettings>().clone();
    candidate_settings.detail = false;
    let candidate = world
        .spawn((
            Name::new("Reload candidate"),
            Transform::IDENTITY,
            Visibility::Hidden,
            ChildOf(parent),
            BuildingInstance::pending(asset),
            PendingReload {
                settings: candidate_settings,
            },
        ))
        .id();

    app.update();

    let world = app.world();
    let candidate_instance = world.get::<BuildingInstance>(candidate).unwrap();
    assert!(candidate_instance.bounds.is_some());
    assert_eq!(candidate_instance.error, None);
    assert_eq!(
        world.get::<Visibility>(candidate),
        Some(&Visibility::Hidden)
    );
    let candidate_chunk = candidate_instance.chunks[&chunk_id];
    assert_ne!(source_chunk, candidate_chunk);
    assert_eq!(
        world
            .get::<ChunkIdentity>(candidate_chunk)
            .unwrap()
            .building,
        candidate
    );
    let candidate_patch = world
        .get::<PatchInstance>(candidate_instance.patches[0])
        .unwrap();
    assert!(Arc::ptr_eq(&geometry, &candidate_patch.geometry));

    let first_primitive = |chunk| {
        chunk_primitives(world.get::<Children>(chunk), |entity| {
            world.get::<ChunkPrimitive>(entity).is_some()
        })
        .next()
        .unwrap()
    };
    let source_mesh = &world
        .get::<Mesh3d>(first_primitive(source_chunk))
        .unwrap()
        .0;
    let candidate_mesh = &world
        .get::<Mesh3d>(first_primitive(candidate_chunk))
        .unwrap()
        .0;
    assert_eq!(source_mesh, candidate_mesh);
    assert!(world.resource::<Assets<Mesh>>().get(source_mesh).is_some());
}

#[test]
fn incompatible_fracture_material_stays_on_a_separate_shared_mesh() {
    use std::time::{Duration, Instant};

    use bevy::gltf::{Gltf, GltfMaterial, GltfMesh, GltfNode};

    let mut app = instantiation_app(App::new());
    let server = app.world().resource::<AssetServer>().clone();
    let handle = server.load::<DestructibleAsset>("buildings/rectangle.destruction.json");
    let deadline = Instant::now() + Duration::from_secs(30);
    while !server.is_loaded_with_dependencies(handle.id()) {
        assert!(
            Instant::now() < deadline,
            "rectangle dependencies did not load: {:?}",
            server.get_load_states(handle.id())
        );
        app.update();
        std::thread::sleep(Duration::from_millis(1));
    }

    let world = app.world_mut();
    let asset = world
        .resource::<Assets<DestructibleAsset>>()
        .get(&handle)
        .unwrap();
    let record = &asset.manifest.chunks[0];
    let chunk_id = record.id.clone();
    let rest = record.transform();
    let gltf = world.resource::<Assets<Gltf>>().get(&asset.gltf).unwrap();
    let node = world
        .resource::<Assets<GltfNode>>()
        .get(&gltf.named_nodes[record.node.as_str()])
        .unwrap();
    let mesh = world
        .resource::<Assets<GltfMesh>>()
        .get(node.mesh.as_ref().unwrap())
        .unwrap();
    let [exterior, fracture] = mesh.primitives.as_slice() else {
        panic!("rectangle fixture requires an exterior and a fracture primitive");
    };
    let exterior_source = exterior.mesh.clone();
    let fracture_source = fracture.mesh.clone();
    let fracture_material = fracture.material.as_ref().unwrap().clone();
    assert_ne!(exterior.material.as_ref(), Some(&fracture_material));
    world
        .resource_mut::<Assets<GltfMaterial>>()
        .get_mut(&fracture_material)
        .unwrap()
        .alpha_mode = AlphaMode::Blend;

    let roots = ["First transparent fracture", "Second transparent fracture"].map(|name| {
        world
            .spawn((
                Name::new(name),
                Transform::IDENTITY,
                BuildingInstance::pending(handle.clone()),
            ))
            .id()
    });
    app.update();

    let world = app.world();
    let render_meshes = roots.map(|root| {
        let building = world.get::<BuildingInstance>(root).unwrap();
        assert!(
            building.bounds.is_some(),
            "failed to instantiate: {:?}",
            building.error
        );
        let chunk = building.chunks[&chunk_id];
        let mut primitives = chunk_primitives(world.get::<Children>(chunk), |entity| {
            world.get::<ChunkPrimitive>(entity).is_some()
        });
        let exterior = primitives.next().unwrap();
        let fracture = primitives.next().unwrap();
        assert!(primitives.next().is_none());
        let materials = world.resource::<Assets<BuildingMaterial>>();
        let exterior_material = materials
            .get(
                &world
                    .get::<MeshMaterial3d<BuildingMaterial>>(exterior)
                    .unwrap()
                    .0,
            )
            .unwrap();
        let fracture_material = materials
            .get(
                &world
                    .get::<MeshMaterial3d<BuildingMaterial>>(fracture)
                    .unwrap()
                    .0,
            )
            .unwrap();
        assert_eq!(exterior_material.base.alpha_mode, AlphaMode::Opaque);
        assert_eq!(fracture_material.base.alpha_mode, AlphaMode::Blend);
        assert_eq!(exterior_material.extension.settings.fracture.x, 0.0);
        assert_eq!(fracture_material.extension.settings.fracture.x, 1.0);
        [exterior, fracture].map(|entity| world.get::<Mesh3d>(entity).unwrap().0.clone())
    });
    assert_eq!(render_meshes[0], render_meshes[1]);
    let [exterior, fracture] = &render_meshes[0];
    assert_ne!(exterior, fracture);
    assert_ne!(fracture, &fracture_source);
    let meshes = world.resource::<Assets<Mesh>>();
    let exterior_mesh = meshes.get(exterior).unwrap();
    let fracture_mesh = meshes.get(fracture).unwrap();
    assert_eq!(
        mesh_triangles(exterior_mesh).unwrap(),
        mesh_triangles(meshes.get(&exterior_source).unwrap()).unwrap()
    );
    let fracture_triangles = mesh_triangles(meshes.get(&fracture_source).unwrap()).unwrap();
    assert_eq!(mesh_triangles(fracture_mesh).unwrap(), fracture_triangles);
    let VertexAttributeValues::Float32x2(rest_xy) =
        fracture_mesh.attribute(Mesh::ATTRIBUTE_UV_0).unwrap()
    else {
        panic!("fracture mesh needs building-rest coordinates");
    };
    let VertexAttributeValues::Float32x3(positions) =
        fracture_mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap()
    else {
        panic!("fracture mesh needs source positions");
    };
    assert!(rest_xy.iter().zip(positions).all(|(&xy, &p)| {
        let point = rest.transform_point(Vec3::from_array(p));
        xy == [point.x, point.y]
    }));
}

#[test]
fn startup_rejects_a_scene_path_outside_the_asset_root() {
    use bevy::reflect::{PartialReflect, ReflectMut};

    let mut app = instantiation_app(App::new());
    {
        let mut settings = app.world_mut().resource_mut::<DemoSettings>();
        let ReflectMut::Struct(settings) = settings.reflect_mut() else {
            panic!("DemoSettings must expose its named fields");
        };
        let scene = settings.field_mut("scene").unwrap();
        *scene.try_downcast_mut::<String>().unwrap() = "../rectangle.destruction.json".into();
    }
    app.add_systems(Startup, setup);
    app.update();

    let world = app.world_mut();
    let building = world.query::<&BuildingInstance>().single(world).unwrap();
    assert_eq!(building.asset, Handle::default());
    assert!(building.bounds.is_none() && building.chunks.is_empty());
    assert!(
        building
            .error
            .as_deref()
            .unwrap()
            .contains("relative to assets/")
    );
    let hint = world
        .query_filtered::<&Text, With<setup::Hint>>()
        .single(world)
        .unwrap();
    assert_eq!(
        hint.0,
        "Building error: Scene must be a .destruction.json path relative to assets/."
    );
}

#[test]
fn scene_reports_missing_manifest_without_publishing_geometry() {
    let mut app = instantiation_app(App::new());
    let missing = app
        .world()
        .resource::<AssetServer>()
        .load("buildings/missing-scene-test-fixture.destruction.json");
    let root = app
        .world_mut()
        .spawn(BuildingInstance::pending(missing))
        .id();
    let hint = app.world_mut().spawn((Text::default(), setup::Hint)).id();

    wait_for_building(&mut app, root);

    let world = app.world();
    let building = world.get::<BuildingInstance>(root).unwrap();
    let error = building.error.as_deref().unwrap();
    assert!(error.contains("Check the asset path"));
    assert_eq!(
        world.get::<Text>(hint).unwrap().0,
        format!("Building error: {error}")
    );
    assert!(building.bounds.is_none());
    assert!(building.chunks.is_empty() && building.bonds.is_empty() && building.patches.is_empty());
    assert!(
        world
            .get::<crate::physics::NeedsClusterRebuild>(root)
            .is_none()
    );
}

#[test]
fn scene_distinguishes_a_failed_glb_from_loaded_geometry_that_disagrees_with_the_manifest() {
    use std::path::Path;

    use bevy::asset::{
        LoadState, RecursiveDependencyLoadState,
        io::{
            AssetSourceBuilder, AssetSourceId,
            memory::{Dir, MemoryAssetReader},
        },
    };
    use sha2::{Digest, Sha256};

    use crate::{physics::NeedsClusterRebuild, test_fixtures::asset_root};

    let directory = asset_root().join("buildings");
    let manifest: serde_json::Value = serde_json::from_slice(
        &std::fs::read(directory.join("rectangle.destruction.json")).unwrap(),
    )
    .unwrap();
    let mesh_file = manifest["mesh_file"].as_str().unwrap();
    let files = Dir::default();
    files.insert_asset(
        Path::new(mesh_file),
        std::fs::read(directory.join(mesh_file)).unwrap(),
    );

    let mut broken_mesh = manifest.clone();
    let invalid_glb = b"invalid glTF payload";
    broken_mesh["mesh_file"] = "broken.glb".into();
    broken_mesh["mesh_sha256"] = format!("{:x}", Sha256::digest(invalid_glb)).into();
    files.insert_asset(Path::new("broken.glb"), invalid_glb.to_vec());
    files.insert_asset(
        Path::new("broken-mesh.destruction.json"),
        serde_json::to_vec(&broken_mesh).unwrap(),
    );

    let mut mismatched_geometry = manifest;
    mismatched_geometry["chunks"][0]["part_id"] = "different authored part".into();
    files.insert_asset(
        Path::new("mismatched-geometry.destruction.json"),
        serde_json::to_vec(&mismatched_geometry).unwrap(),
    );

    let mut app = App::new();
    app.register_asset_source(
        AssetSourceId::Default,
        AssetSourceBuilder::new(move || {
            Box::new(MemoryAssetReader {
                root: files.clone(),
            })
        }),
    );
    let mut app = instantiation_app(app);
    for (path, message) in [
        (
            "broken-mesh.destruction.json",
            "Building mesh could not load. Re-export the building.",
        ),
        (
            "mismatched-geometry.destruction.json",
            "Building data and mesh do not match. Re-export the building.",
        ),
    ] {
        let server = app.world().resource::<AssetServer>().clone();
        let asset = server.load(path);
        let asset_id = asset.id();
        let root = app
            .world_mut()
            .spawn((
                Name::new("Pending building"),
                BuildingInstance::pending(asset),
            ))
            .id();
        wait_for_building(&mut app, root);

        let states = server.get_load_states(asset_id).unwrap();
        assert!(matches!(states.0, LoadState::Loaded));
        if path == "broken-mesh.destruction.json" {
            assert!(matches!(states.2, RecursiveDependencyLoadState::Failed(_)));
        } else {
            assert!(matches!(states.2, RecursiveDependencyLoadState::Loaded));
        }
        let world = app.world();
        let building = world.get::<BuildingInstance>(root).unwrap();
        assert_eq!(building.error.as_deref(), Some(message));
        assert!(building.bounds.is_none());
        assert!(
            building.chunks.is_empty() && building.bonds.is_empty() && building.patches.is_empty()
        );
        assert!(world.get::<Children>(root).is_none());
        assert!(world.get::<NeedsClusterRebuild>(root).is_none());
    }
}

#[test]
fn catalog_convex_proxies_build_runtime_colliders() {
    let root = crate::test_fixtures::asset_root();
    for (name, path) in crate::catalog::SCENES {
        let manifest: crate::asset::Manifest =
            serde_json::from_slice(&std::fs::read(root.join(path)).unwrap()).unwrap();
        for record in &manifest.chunks {
            let collider = chunk_collider(record).unwrap_or_else(|error| panic!("{name}: {error}"));
            let density = manifest.materials[&record.material].density;
            chunk_mass_properties(&record.id, &collider, density)
                .unwrap_or_else(|error| panic!("{name}: {error}"));
            let shapes = collider.shape().as_compound().unwrap().shapes();
            assert_eq!(
                shapes.len(),
                record.colliders.len(),
                "{name}: {}",
                record.id
            );
            if record.id == "floor-02:natural:19:0007" && name == "l_shape" {
                let hull = shapes[15].1.as_convex_polyhedron().unwrap();
                let points = &record.colliders[15].vertices;
                assert_eq!(hull.points().len(), points.len());
                assert!(
                    points
                        .iter()
                        .all(|&v| hull.points().contains(&Vec3::from(v)))
                );
            }
        }
    }
}

#[test]
fn degenerate_proxy_is_rejected_with_its_chunk_and_proxy_number() {
    let mut record = crate::test_fixtures::beam_manifest().chunks.remove(0);
    record.colliders.push(crate::asset::ColliderRecord {
        kind: "convex_hull".into(),
        vertices: vec![
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [2.0, 0.0, 0.0],
            [3.0, 0.0, 0.0],
        ],
    });
    let error = chunk_collider(&record).unwrap_err();
    assert_eq!(
        error,
        format!("Invalid convex collider: {} (proxy 2)", record.id)
    );
}

#[test]
fn invalid_mass_properties_identify_the_chunk() {
    let collider = Collider::cuboid(1.0, 1.0, 1.0);
    let error = chunk_mass_properties("wall-brick-6", &collider, 0.0).unwrap_err();
    assert!(error.contains("wall-brick-6"));
}

fn mask_record() -> ChunkRecord {
    ChunkRecord {
        id: "a".into(),
        part_id: "wall".into(),
        kind: "wall".into(),
        material: "concrete".into(),
        node: "a".into(),
        position: [2.0, 3.0, -1.0],
        rotation: Quat::from_rotation_y(0.7).to_array(),
        volume: 1.0,
        mass: 1.0,
        center_of_mass: [0.0; 3],
        inertia: Mat3::IDENTITY.to_cols_array_2d(),
        colliders: Vec::new(),
    }
}

fn mask_asset(value: u128) -> AssetId<DestructibleAsset> {
    AssetId::Uuid {
        uuid: bevy::asset::uuid::Uuid::from_u128(value),
    }
}

#[test]
fn source_masks_share_asset_buffers_and_keep_exact_source_geometry() {
    let patches = shared_patches();
    let record = mask_record();
    let mut cache = GeometryCache::default();
    let mut meshes = Assets::<Mesh>::default();
    let mut buffers = Assets::<ShaderBuffer>::default();
    let local = Transform::from_matrix(record.transform().to_matrix().inverse());
    let source = meshes.add(
        crate::fracture_detail::contact_surface_mesh(&patches, "a")
            .unwrap()
            .transformed_by(local),
    );
    let original = mesh_triangles(meshes.get(&source).unwrap()).unwrap();
    let sources = || {
        [SurfaceSource {
            index: 0,
            chunk: &record.id,
            transform: record.transform(),
            exterior: source.id(),
            fracture: None,
        }]
    };
    let prepared = prepare_surface_masks(
        &mut cache,
        mask_asset(1),
        sources(),
        &patches,
        &mut meshes,
        &mut buffers,
    )
    .unwrap();
    let first = (
        prepared.meshes[&(0, source.id())].clone(),
        prepared.buffer.clone(),
    );
    let prepared = prepare_surface_masks(
        &mut cache,
        mask_asset(1),
        sources(),
        &patches,
        &mut meshes,
        &mut buffers,
    )
    .unwrap();
    assert_eq!(first.0, prepared.meshes[&(0, source.id())]);
    assert_eq!(first.1, prepared.buffer);
    let prepared = prepare_surface_masks(
        &mut cache,
        mask_asset(2),
        sources(),
        &patches,
        &mut meshes,
        &mut buffers,
    )
    .unwrap();
    assert_ne!(first.0, prepared.meshes[&(0, source.id())]);
    assert_ne!(first.1, prepared.buffer);
    assert_eq!((meshes.len(), buffers.len()), (3, 2));
    let mesh = meshes.get(&first.0).unwrap();
    assert_eq!(mesh_triangles(mesh).unwrap(), original);
    let VertexAttributeValues::Float32x2(z) = mesh.attribute(Mesh::ATTRIBUTE_UV_1).unwrap() else {
        panic!()
    };
    assert!(z.iter().all(|uv| uv[1] > 0.0));
    for triangle in z.as_chunks::<3>().0 {
        assert_eq!(triangle[0][1], triangle[1][1]);
        assert_eq!(triangle[0][1], triangle[2][1]);
    }
}

fn geometry_cache_app() -> App {
    let mut app = App::new();
    app.init_resource::<GeometryCache>()
        .add_message::<AssetEvent<DestructibleAsset>>()
        .add_systems(Update, release_geometry_cache);
    app
}

#[test]
fn contact_geometry_cache_evicts_only_removed_or_modified_asset_domains() {
    let mut app = geometry_cache_app();
    {
        let mut cache = app.world_mut().resource_mut::<GeometryCache>();
        for asset in [mask_asset(1), mask_asset(2)] {
            cache.patches.insert(asset, shared_patches());
            cache.surface_masks.insert(
                asset,
                SurfaceMasks {
                    meshes: BTreeMap::new(),
                    combined_chunks: default(),
                    buffer: Handle::default(),
                },
            );
        }
    }
    app.world_mut()
        .write_message(AssetEvent::Removed { id: mask_asset(1) });
    app.update();
    let cache = app.world().resource::<GeometryCache>();
    assert!(!cache.patches.contains_key(&mask_asset(1)));
    assert!(!cache.surface_masks.contains_key(&mask_asset(1)));
    assert!(cache.surface_masks.contains_key(&mask_asset(2)));
    app.world_mut()
        .write_message(AssetEvent::Modified { id: mask_asset(2) });
    app.update();
    let cache = app.world().resource::<GeometryCache>();
    assert!(cache.patches.is_empty() && cache.surface_masks.is_empty());
}

#[test]
fn modified_asset_rechecks_surface_compatibility_without_changing_live_meshes() {
    let mut app = geometry_cache_app();
    let asset = mask_asset(1);
    let mut meshes = Assets::<Mesh>::default();
    let mut buffers = Assets::<ShaderBuffer>::default();
    let exterior = meshes.add(Cuboid::from_length(1.0));
    let fracture = meshes.add(Cuboid::from_length(0.5));
    let mut prepare = |app: &mut App, meshes: &mut Assets<Mesh>| {
        let mut cache = app.world_mut().resource_mut::<GeometryCache>();
        let masks = prepare_surface_masks(
            &mut cache,
            asset,
            [SurfaceSource {
                index: 0,
                chunk: "a",
                transform: Transform::IDENTITY,
                exterior: exterior.id(),
                fracture: Some(fracture.id()),
            }],
            &[],
            meshes,
            &mut buffers,
        )
        .unwrap();
        (
            masks.meshes[&(0, exterior.id())].clone(),
            masks.combined_chunks.contains(&0),
        )
    };
    let (old, combined) = prepare(&mut app, &mut meshes);
    assert!(combined);
    let original = mesh_triangles(meshes.get(&exterior).unwrap()).unwrap();
    let mut expected = original.clone();
    expected.extend(mesh_triangles(meshes.get(&fracture).unwrap()).unwrap());

    meshes
        .get_mut(&fracture)
        .unwrap()
        .remove_attribute(Mesh::ATTRIBUTE_NORMAL);
    app.world_mut()
        .write_message(AssetEvent::Modified { id: asset });
    app.update();
    let (new, combined) = prepare(&mut app, &mut meshes);
    assert!(!combined);
    assert_ne!(old, new);
    assert_eq!(mesh_triangles(meshes.get(&old).unwrap()).unwrap(), expected);
    assert_eq!(mesh_triangles(meshes.get(&new).unwrap()).unwrap(), original);
}

fn detail_app() -> App {
    let mut app = App::new();
    app.init_resource::<Assets<Mesh>>()
        .init_resource::<Assets<BuildingMaterial>>()
        .init_resource::<RimMaterials>()
        .init_resource::<DetailStats>()
        .insert_resource(DemoSettings::default())
        .add_systems(Update, update_details);
    app
}

fn shared_patches() -> Arc<Vec<ContactPatch>> {
    Arc::new(
        [("ab", "b", 0.0), ("ac", "c", -1.0)]
            .map(|(id, neighbor, x)| {
                let start = Vec3::new(x, 0.0, 0.0);
                ContactPatch {
                    id: id.into(),
                    bond_id: id.into(),
                    a: "a".into(),
                    b: neighbor.into(),
                    normal: Vec3::X,
                    triangles: vec![[start, start + Vec3::NEG_Z, start + Vec3::Y]],
                    area: 0.5,
                    rims: vec![RimEdge {
                        points: [start, start + Vec3::Y],
                        exterior_a: Some(Vec3::Z),
                        exterior_b: Some(Vec3::Z),
                        thickness_a: 0.2,
                        thickness_b: 0.2,
                    }],
                }
            })
            .into(),
    )
}

fn spawn_instance(world: &mut World, patches: Arc<Vec<ContactPatch>>) -> Entity {
    let root = world.spawn((Transform::IDENTITY, Visibility::Visible)).id();
    let mut instance = BuildingInstance::pending(Handle::default());
    instance.scene_slot = world.query::<&BuildingInstance>().iter(world).count();
    for id in ["a", "b", "c"] {
        let entity = world
            .spawn((
                Transform::IDENTITY,
                Visibility::Visible,
                ChildOf(root),
                ChunkInstance {
                    alive: true,
                    triangles: Vec::new(),
                    transform: Transform::IDENTITY,
                    mass_properties: MassProperties3d::ZERO,
                    material: "concrete".into(),
                },
            ))
            .id();
        instance.chunks.insert(id.into(), entity);
    }
    let template = crate::test_fixtures::beam_manifest().bonds.remove(0);
    let bonds = patches
        .iter()
        .map(|patch| BondRecord {
            id: patch.bond_id.clone(),
            a: patch.a.clone(),
            b: patch.b.clone(),
            ..template.clone()
        })
        .collect::<Vec<_>>();
    let mut commands = world.commands();
    spawn_bonds(&mut commands, root, &mut instance, &bonds);
    spawn_patches(&mut commands, root, &mut instance, patches);
    world.flush();
    world
        .entity_mut(root)
        .insert((instance, RefreshDamageDetails));
    root
}

fn remove_chunk(world: &mut World, root: Entity, id: &str) {
    let entity = world.get::<BuildingInstance>(root).unwrap().chunks[id];
    world.get_mut::<ChunkInstance>(entity).unwrap().alive = false;
    world.entity_mut(root).insert(RefreshDamageDetails);
}

#[test]
fn hint_refreshes_on_damage_stress_removal_and_reload() {
    use crate::{
        menu::PendingReload,
        physics::NeedsClusterRebuild,
        stress_runtime::{StressComponentReport, StressState},
    };

    let mut app = App::new();
    app.add_systems(Update, update_hint);
    let root = spawn_instance(app.world_mut(), shared_patches());
    app.world_mut()
        .get_mut::<BuildingInstance>(root)
        .unwrap()
        .bounds = Some(BuildingBounds {
        min: Vec3::ZERO,
        max: Vec3::ONE,
    });
    let mut stress = StressState::default();
    stress.reports.push(StressComponentReport {
        chunks: 3,
        valid: false,
        iterations: 0,
        relative_residual: 1.0,
        error: Some("solver did not converge".into()),
        force_balance_error: 0.0,
        moment_balance_error: 0.0,
        max_displacement: 0.0,
    });
    app.world_mut().entity_mut(root).insert(stress);
    let hint = app.world_mut().spawn((Text::default(), setup::Hint)).id();
    let mut next = BuildingInstance::pending(Handle::default());
    next.error = Some("test failure".into());
    let replacement = app
        .world_mut()
        .spawn((
            next,
            PendingReload {
                settings: DemoSettings::default(),
            },
        ))
        .id();
    app.update();
    let text = app.world().get::<Text>(hint).unwrap();
    assert!(text.0.contains("3/3 chunks"));
    assert!(text.0.contains("Stress: unavailable (retrying)"));
    assert!(text.0.contains("1 unsolved components"));

    remove_chunk(app.world_mut(), root, "b");
    app.world_mut().entity_mut(root).insert(NeedsClusterRebuild);
    let mut stress = app.world_mut().get_mut::<StressState>(root).unwrap();
    stress.reports[0].valid = true;
    stress.reports[0].max_displacement = 0.0025;
    app.update();
    let text = &app.world().get::<Text>(hint).unwrap().0;
    assert!(text.contains("2/3 chunks"));
    assert!(text.contains("0 unsolved components | 2.500 mm elastic estimate"));
    app.world_mut().entity_mut(root).remove::<StressState>();
    app.update();
    assert!(!app.world().get::<Text>(hint).unwrap().0.contains("Stress:"));

    app.world_mut().despawn(root);
    app.world_mut()
        .entity_mut(replacement)
        .remove::<PendingReload>();
    app.update();
    assert_eq!(
        app.world().get::<Text>(hint).unwrap().0,
        "Building error: test failure"
    );
}

fn detail_entity(world: &World, chunk: Entity) -> Option<Entity> {
    world
        .get::<Children>(chunk)?
        .iter()
        .find(|&entity| world.get::<DamageDetail>(entity).is_some())
}

fn detail_snapshot(world: &World, root: Entity) -> Vec<(String, Vec<String>, Vec<[f32; 3]>)> {
    let instance = world.get::<BuildingInstance>(root).unwrap();
    instance
        .chunks
        .iter()
        .filter_map(|(id, &chunk_entity)| {
            let entity = detail_entity(world, chunk_entity)?;
            assert_eq!(world.get::<ChildOf>(entity).unwrap().parent(), chunk_entity);
            let detail = world.get::<DamageDetail>(entity).unwrap();
            let mesh = world
                .resource::<Assets<Mesh>>()
                .get(&world.get::<Mesh3d>(entity).unwrap().0)
                .unwrap();
            let Some(VertexAttributeValues::Float32x3(positions)) =
                mesh.attribute(Mesh::ATTRIBUTE_POSITION)
            else {
                panic!("Rim mesh has no positions");
            };
            Some((id.clone(), detail.patch_ids.clone(), positions.clone()))
        })
        .collect()
}

#[test]
fn rim_budget_follows_scene_slots_even_when_buildings_spawn_in_reverse_order() {
    let mut app = detail_app();
    let mut patches = shared_patches();
    let patch = &mut Arc::get_mut(&mut patches).unwrap()[0];
    // 两栋各占超过全场 180,000 个三角形预算的一半，只有一栋能显示边带。
    let triangles = crate::fracture_detail::detail_mesh(patch, "a")
        .unwrap()
        .count_vertices()
        / 3;
    let rim = patch.rims[0].clone();
    patch.rims.resize(90_000 / triangles + 1, rim);
    let first = spawn_instance(app.world_mut(), patches.clone());
    let second = spawn_instance(app.world_mut(), patches);
    for (root, slot) in [(first, 1), (second, 0)] {
        let world = app.world_mut();
        world.get_mut::<BuildingInstance>(root).unwrap().scene_slot = slot;
        remove_chunk(world, root, "b");
    }
    app.update();
    let has_rim = |root| {
        let chunk = app.world().get::<BuildingInstance>(root).unwrap().chunks["a"];
        detail_entity(app.world(), chunk).is_some()
    };
    assert!(!has_rim(first));
    assert!(has_rim(second));
    assert_eq!(app.world().resource::<DetailStats>().active_meshes, 1);
}

#[test]
fn rim_cache_tracks_geometry_across_reload_and_releases_it_even_when_disabled() {
    let mut app = detail_app();
    let old = spawn_instance(app.world_mut(), shared_patches());
    remove_chunk(app.world_mut(), old, "b");
    app.update();
    let before = detail_snapshot(app.world(), old);
    assert_eq!(before.len(), 1);

    // 同一资产 ID、相同面片 ID 与索引，只有重载得到的几何发生变化。
    let mut changed = shared_patches();
    let patch = &mut Arc::get_mut(&mut changed).unwrap()[0];
    for point in &mut patch.rims[0].points {
        point.x += 3.0;
    }
    for point in &mut patch.triangles[0] {
        point.x += 3.0;
    }
    let new = spawn_instance(app.world_mut(), changed);
    remove_chunk(app.world_mut(), new, "b");
    app.update();
    let after = detail_snapshot(app.world(), new);
    assert_eq!(after.len(), 1);
    assert_eq!(before[0].1, after[0].1);
    assert_ne!(before[0].2, after[0].2);
    assert_eq!(detail_snapshot(app.world(), old), before);
    assert_eq!(app.world().resource::<DetailStats>().cached_meshes, 2);

    app.world_mut().despawn(old);
    app.update();
    assert_eq!(app.world().resource::<DetailStats>().cached_meshes, 1);
    assert_eq!(detail_snapshot(app.world(), new), after);
    app.world_mut().resource_mut::<DemoSettings>().detail = false;
    app.world_mut().despawn(new);
    app.update();
    let stats = app.world().resource::<DetailStats>();
    assert_eq!((stats.cached_meshes, stats.cached_triangles), (0, 0));
}

#[test]
fn damage_reuses_warmup_material_only_for_matching_rims() {
    let mut app = detail_app();
    app.add_systems(Startup, warm_rim_pipeline)
        .add_systems(Update, maintain_rim_warmup);
    let patches = shared_patches();
    let concrete = spawn_instance(app.world_mut(), patches.clone());
    let steel = spawn_instance(app.world_mut(), patches);
    let [concrete_chunk, steel_chunk] = [concrete, steel].map(|building| {
        remove_chunk(app.world_mut(), building, "b");
        app.world()
            .get::<BuildingInstance>(building)
            .unwrap()
            .chunks["a"]
    });
    app.world_mut()
        .get_mut::<ChunkInstance>(steel_chunk)
        .unwrap()
        .material = "steel".into();
    app.update();

    let world = app.world_mut();
    let (warmup, warmup_material) = world
        .query_filtered::<(Entity, &MeshMaterial3d<BuildingMaterial>), With<details::RimPipelineWarmup>>()
        .single(world)
        .unwrap();
    let warmup_material = warmup_material.0.id();
    let rim = |chunk| {
        let entity = detail_entity(world, chunk).unwrap();
        world
            .get::<MeshMaterial3d<BuildingMaterial>>(entity)
            .unwrap()
            .0
            .id()
    };
    assert_eq!(rim(concrete_chunk), warmup_material);
    assert_ne!(rim(steel_chunk), warmup_material);
    assert_eq!(world.resource::<Assets<BuildingMaterial>>().len(), 2);

    for _ in 1..89 {
        app.update();
    }
    assert!(app.world().get_entity(warmup).is_ok());
    app.update();
    let world = app.world();
    assert!(world.get_entity(warmup).is_err());
    let rim = detail_entity(world, concrete_chunk).unwrap();
    let material = &world
        .get::<MeshMaterial3d<BuildingMaterial>>(rim)
        .unwrap()
        .0;
    assert_eq!(material.id(), warmup_material);
    assert!(
        world
            .resource::<Assets<BuildingMaterial>>()
            .get(material)
            .is_some()
    );
}

#[test]
fn fracture_rim_visibility_retains_its_state_between_lod_thresholds() {
    let mut app = detail_app();
    // Provide the mesh visibility inserted by Bevy's VisibilityPlugin.
    app.world_mut()
        .register_required_components::<Mesh3d, Visibility>();
    app.add_systems(PostUpdate, detail_lod);
    let root = spawn_instance(app.world_mut(), shared_patches());
    remove_chunk(app.world_mut(), root, "b");
    app.update();

    let world = app.world_mut();
    let chunk = world.get::<BuildingInstance>(root).unwrap().chunks["a"];
    let rim = detail_entity(world, chunk).unwrap();
    let camera = world
        .spawn((
            Name::new("LOD camera"),
            DemoCamera,
            GlobalTransform::IDENTITY,
        ))
        .id();
    for (distance, expected) in [
        (28.0, Visibility::Inherited),
        (29.0, Visibility::Hidden),
        (26.0, Visibility::Hidden),
        (24.0, Visibility::Hidden),
        (23.0, Visibility::Inherited),
        (26.0, Visibility::Inherited),
    ] {
        *app.world_mut().get_mut::<GlobalTransform>(camera).unwrap() =
            GlobalTransform::from_translation(Vec3::X * distance);
        app.update();
        assert_eq!(
            app.world().get::<Visibility>(rim),
            Some(&expected),
            "at {distance} m"
        );
    }
    assert_eq!(app.world().resource::<DetailStats>().active_meshes, 1);
}

#[test]
fn shared_contact_cache_keeps_damage_local_and_reuses_unchanged_mesh() {
    let mut app = detail_app();
    let patches = shared_patches();
    let intact = spawn_instance(app.world_mut(), patches.clone());
    let damaged = spawn_instance(app.world_mut(), patches);
    app.update();
    assert!(detail_snapshot(app.world(), intact).is_empty());
    assert!(detail_snapshot(app.world(), damaged).is_empty());

    let building_tick = |world: &World, entity: Entity| {
        world
            .entity(entity)
            .get_ref::<BuildingInstance>()
            .unwrap()
            .last_changed()
    };
    let chunk = app.world().get::<BuildingInstance>(damaged).unwrap().chunks["a"];
    let chunk_tick = |world: &World| {
        world
            .entity(chunk)
            .get_ref::<ChunkInstance>()
            .unwrap()
            .last_changed()
    };
    let root_ticks = [intact, damaged].map(|entity| building_tick(app.world(), entity));
    let surviving_chunk_tick = chunk_tick(app.world());
    remove_chunk(app.world_mut(), damaged, "b");
    app.update();
    assert_eq!(
        [intact, damaged].map(|entity| building_tick(app.world(), entity)),
        root_ticks
    );
    assert_eq!(chunk_tick(app.world()), surviving_chunk_tick);
    assert!(detail_snapshot(app.world(), intact).is_empty());
    let snapshot = detail_snapshot(app.world(), damaged);
    assert_eq!(snapshot.len(), 1);
    assert_eq!(snapshot[0].0, "a");
    assert_eq!(snapshot[0].1, ["ab"]);
    assert!(!snapshot[0].2.is_empty());
    assert!(snapshot[0].2.iter().flatten().all(|p| p.is_finite()));
    let detail = detail_entity(app.world(), chunk).unwrap();
    let mesh = app.world().get::<Mesh3d>(detail).unwrap().0.clone();
    let mesh_count = app.world().resource::<Assets<Mesh>>().len();
    app.world_mut()
        .entity_mut(damaged)
        .insert(RefreshDamageDetails);
    app.update();
    assert_eq!(app.world().get::<Mesh3d>(detail).unwrap().0, mesh);
    assert_eq!(app.world().resource::<Assets<Mesh>>().len(), mesh_count);
    let stats = app.world().resource::<DetailStats>();
    assert_eq!(stats.active_meshes, 1);
    assert_eq!(stats.cached_meshes, 1);
    assert_eq!(stats.triangles, stats.cached_triangles);
}

#[test]
fn severed_bond_exposes_both_live_sides_only_in_the_damaged_instance() {
    let mut app = detail_app();
    let patches = shared_patches();
    let intact = spawn_instance(app.world_mut(), patches.clone());
    let detached = spawn_instance(app.world_mut(), patches);
    let bond = app.world().get::<BuildingInstance>(detached).unwrap().bonds["ab"];
    app.world_mut()
        .get_mut::<BondInstance>(bond)
        .unwrap()
        .active = false;
    app.update();
    assert!(detail_snapshot(app.world(), intact).is_empty());
    let snapshot = detail_snapshot(app.world(), detached);
    assert_eq!(snapshot.len(), 2);
    assert_eq!(snapshot[0].0, "a");
    assert_eq!(snapshot[1].0, "b");
    for (_, patch_ids, positions) in snapshot {
        assert_eq!(patch_ids, ["ab"]);
        assert!(!positions.is_empty());
        assert!(positions.iter().flatten().all(|value| value.is_finite()));
    }
}

#[test]
fn removal_order_preserves_geometry_and_removing_survivor_cleans_detail() {
    let mut app = detail_app();
    let patches = shared_patches();
    let first = spawn_instance(app.world_mut(), patches.clone());
    let second = spawn_instance(app.world_mut(), patches);
    for (root, id) in [(first, "b"), (first, "c"), (second, "c"), (second, "b")] {
        remove_chunk(app.world_mut(), root, id);
        app.update();
    }
    let expected = detail_snapshot(app.world(), second);
    assert_eq!(expected.len(), 1);
    assert_eq!(expected[0].1, ["ab", "ac"]);
    assert_eq!(detail_snapshot(app.world(), first), expected);
    assert_eq!(app.world().resource::<DetailStats>().cached_meshes, 2);

    let chunk = app.world().get::<BuildingInstance>(first).unwrap().chunks["a"];
    let old_detail = detail_entity(app.world(), chunk).unwrap();
    remove_chunk(app.world_mut(), first, "a");
    app.update();
    assert!(detail_snapshot(app.world(), first).is_empty());
    assert!(app.world().get_entity(old_detail).is_err());
    assert_eq!(detail_snapshot(app.world(), second), expected);
    assert_eq!(app.world().resource::<DetailStats>().active_meshes, 1);
}

#[test]
fn despawning_one_building_releases_its_graph_entities_and_keeps_shared_geometry() {
    let mut world = World::new();
    let geometry = shared_patches();
    let removed = spawn_instance(&mut world, geometry.clone());
    let retained = spawn_instance(&mut world, geometry);
    let first = world.get::<BuildingInstance>(removed).unwrap();
    let other = world.get::<BuildingInstance>(retained).unwrap();
    let removed_entities = [first.chunks["a"], first.bonds["ab"], first.patches[0]];
    let retained_entities = [other.chunks["a"], other.bonds["ab"], other.patches[0]];
    let [chunk, bond, patch] = removed_entities;
    let bond_state = world.get::<BondInstance>(bond).unwrap();
    assert_eq!(bond_state.endpoints, [chunk, first.chunks["b"]]);
    assert_eq!(world.get::<BondOfBuilding>(bond).unwrap().building, removed);
    assert!(
        world
            .get::<BuildingBonds>(removed)
            .unwrap()
            .iter()
            .any(|entity| entity == bond)
    );
    assert!(world.get::<ChildOf>(bond).is_none());
    assert_eq!(world.get::<PatchOfBond>(patch).unwrap().bond, bond);
    assert!(world.get::<ChildOf>(patch).is_none());
    let related_patches = world.get::<BondPatches>(bond).unwrap();
    assert!(related_patches.iter().any(|entity| entity == patch));
    let facet = related_patches
        .iter()
        .find(|&entity| world.get::<StructuralPatch>(entity).is_some())
        .unwrap();
    assert_eq!(world.get::<StructuralPatch>(facet).unwrap().index, 0);
    assert_eq!(world.get::<PatchOfBond>(facet).unwrap().bond, bond);
    assert!(std::ptr::eq(
        world.get::<PatchInstance>(patch).unwrap().patch(),
        world
            .get::<PatchInstance>(retained_entities[2])
            .unwrap()
            .patch(),
    ));

    world.despawn(removed);
    for entity in removed_entities.into_iter().chain([facet]) {
        assert!(world.get_entity(entity).is_err());
    }
    for entity in retained_entities {
        assert!(world.get_entity(entity).is_ok());
    }
}
