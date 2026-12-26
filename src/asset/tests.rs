use super::*;
use bevy::{
    app::TaskPoolPlugin,
    asset::{
        AssetLoadError, LoadState, RecursiveDependencyLoadState,
        io::{
            AssetSourceBuilder, AssetSourceId,
            memory::{Dir, MemoryAssetReader},
        },
    },
    gltf::{GltfMesh, GltfNode, GltfPlugin},
    mesh::MeshPlugin,
    world_serialization::WorldSerializationPlugin,
};
use std::{
    path::Path,
    time::{Duration, Instant},
};

fn fixture() -> Manifest {
    serde_json::from_value(fixture_json()).unwrap()
}

fn fixture_json() -> serde_json::Value {
    serde_json::json!({
            "schema": "bevy_destruction_asset", "schema_version": 2,
            "name": "test", "asset_id": "a".repeat(64),
            "coordinates": { "units": "meters", "up": "+Y", "handedness": "right" },
            "materials": { "concrete": { "density": 2400.0, "color": [0.5,0.5,0.5,1.0],
                "tension_strength": 3e6, "compression_strength": 30e6,
                "shear_strength": 4e6, "young_modulus": 30e9, "poisson_ratio": 0.2 } },
            "chunks": [{ "id": "a", "part_id": "wall", "kind": "wall", "material": "concrete", "node": "a",
                "position": [1.0,2.0,3.0], "rotation": [0.0,0.0,0.0,1.0], "volume": 1.0, "mass": 2400.0,
                "center_of_mass": [0.0,0.0,0.0], "inertia": [[1.0,0.0,0.0],[0.0,1.0,0.0],[0.0,0.0,1.0]],
                "colliders": [{ "type": "convex_hull", "vertices": [[0.0,0.0,0.0],[1.0,0.0,0.0],[0.0,1.0,0.0],[0.0,0.0,1.0]] }] }],
            "bonds": [], "anchors": [{ "chunk": "a", "kind": "fixed", "position": [1.0,0.0,3.0] }],
            "mesh_file": "test.glb", "mesh_sha256": "b".repeat(64)
    })
}

#[test]
fn validates_units_ids_references_and_geometry() {
    let mut asset = fixture();
    assert!(asset.validate().is_ok());
    asset.coordinates.up = "+Z".into();
    assert!(asset.validate().is_err());
    asset = fixture();
    asset.chunks.push(asset.chunks[0].clone());
    assert!(asset.validate().is_err());
    asset = fixture();
    asset.anchors[0].chunk = "missing".into();
    assert!(asset.validate().is_err());
    asset = fixture();
    asset.chunks[0].colliders[0].vertices[3] = [0.5, 0.5, 0.0];
    assert!(asset.validate().is_err());
}

#[test]
fn rejects_bad_mass_quaternions_paths_and_tensors() {
    for mutation in [
        |asset: &mut Manifest| asset.chunks[0].mass = 2.0,
        |asset: &mut Manifest| asset.chunks[0].rotation = [0.0; 4],
        |asset: &mut Manifest| asset.chunks[0].inertia[0][1] = 2.0,
        |asset: &mut Manifest| asset.mesh_file = "../escape.glb".into(),
        |asset: &mut Manifest| asset.chunks[0].position[0] = f32::NAN,
    ] {
        let mut asset = fixture();
        mutation(&mut asset);
        assert!(asset.validate().is_err());
    }
}

#[test]
fn invalid_manifest_reports_the_failed_asset_constraint() {
    type InvalidManifestCase = (fn(&mut Manifest), &'static str);
    let cases: [InvalidManifestCase; 9] = [
        (
            |asset| asset.mesh_sha256 = "g".repeat(64),
            "SHA256 标识无效",
        ),
        (|asset| asset.chunks.clear(), "碎块数量必须在 1..=2048 内"),
        (
            |asset| asset.materials.get_mut("concrete").unwrap().poisson_ratio = 0.5,
            "材料 concrete 的物理参数无效",
        ),
        (
            |asset| asset.bonds[0].b = "missing".into(),
            "连接 ab 的端点",
        ),
        (
            |asset| asset.chunks[0].inertia[0][0] = f32::INFINITY,
            "位姿或质量数据无效",
        ),
        (
            |asset| asset.chunks[0].inertia[0][0] = 0.0,
            "位姿或质量数据无效",
        ),
        (
            |asset| {
                asset.chunks[0].inertia[0][1] = 2.0;
                asset.chunks[0].inertia[1][0] = 2.0;
            },
            "位姿或质量数据无效",
        ),
        (
            |asset| asset.chunks[0].colliders[0].vertices.clear(),
            "凸碰撞代理无效",
        ),
        (
            |asset| asset.chunks[0].colliders[0].vertices = vec![[0.0; 3]; 4],
            "凸碰撞代理无效",
        ),
    ];
    for (mutate, expected) in cases {
        let mut asset = multipatch_fixture();
        mutate(&mut asset);
        let error = asset.validate().unwrap_err();
        assert!(error.contains(expected), "{error}");
    }
}

fn multipatch_fixture() -> Manifest {
    let mut asset = fixture();
    asset.schema_version = 2;
    let mut a = asset.chunks[0].clone();
    a.position = [0.0; 3];
    a.colliders[0].vertices = [-1.0, 0.0]
        .into_iter()
        .flat_map(|x| {
            [0.0, 1.0]
                .into_iter()
                .flat_map(move |y| [0.0, 1.0].into_iter().map(move |z| [x, y, z]))
        })
        .collect();
    let mut b = a.clone();
    b.id = "b".into();
    b.node = "b".into();
    for point in &mut b.colliders[0].vertices {
        point[0] += 1.0;
    }
    asset.chunks = vec![a, b];
    asset.bonds = vec![BondRecord {
        id: "ab".into(),
        a: "a".into(),
        b: "b".into(),
        area: 1.0,
        center: [0.0, 0.5, 0.5],
        normal: [1.0, 0.0, 0.0],
        area_covariance: [
            [0.0, 0.0, 0.0],
            [0.0, 1.0 / 12.0, 0.0],
            [0.0, 0.0, 1.0 / 12.0],
        ],
        patches: [0.0, 0.5]
            .into_iter()
            .map(|y| BondPatchRecord {
                area: 0.5,
                center: [0.0, y + 0.25, 0.5],
                normal: [1.0, 0.0, 0.0],
                area_covariance: [
                    [0.0, 0.0, 0.0],
                    [0.0, 1.0 / 96.0, 0.0],
                    [0.0, 0.0, 1.0 / 24.0],
                ],
                vertices: vec![
                    [0.0, y, 0.0],
                    [0.0, y + 0.5, 0.0],
                    [0.0, y + 0.5, 1.0],
                    [0.0, y, 1.0],
                ],
            })
            .collect(),
        state: "rigid".into(),
    }];
    asset
}

#[test]
fn v2_patch_metrics_and_parent_parallel_axis_aggregation_are_validated() {
    let asset = multipatch_fixture();
    asset.validate().unwrap();
    for mutate in [
        |asset: &mut Manifest| asset.bonds[0].patches.clear(),
        |asset: &mut Manifest| asset.bonds[0].patches[0].area *= 2.0,
        |asset: &mut Manifest| asset.bonds[0].patches[0].center[1] += 0.1,
        |asset: &mut Manifest| asset.bonds[0].patches[0].area_covariance[1][1] *= 2.0,
        |asset: &mut Manifest| asset.bonds[0].area *= 1.5,
        |asset: &mut Manifest| asset.bonds[0].center[1] += 0.1,
        |asset: &mut Manifest| asset.bonds[0].area_covariance[1][1] *= 2.0,
        |asset: &mut Manifest| asset.bonds[0].normal = [0.0, 1.0, 0.0],
    ] {
        let mut asset = asset.clone();
        mutate(&mut asset);
        assert!(asset.validate().is_err());
    }
    let mut unsupported = fixture();
    unsupported.schema_version = 1;
    assert!(unsupported.validate().is_err());
}

#[test]
fn bond_polygons_are_required_during_deserialization() {
    let missing = serde_json::json!({
        "id":"ab", "a":"a", "b":"b", "area":1.0,
        "center":[0.0,0.0,0.0], "normal":[1.0,0.0,0.0],
        "area_covariance":[[0.0,0.0,0.0],[0.0,1.0,0.0],[0.0,0.0,1.0]],
        "state":"rigid"
    });
    assert!(serde_json::from_value::<BondRecord>(missing).is_err());
}

#[test]
fn rejects_nonplanar_reversed_concave_duplicated_and_out_of_bounds_patches() {
    for mutate in [
        |asset: &mut Manifest| asset.bonds[0].patches[0].vertices[0][0] = 0.1,
        |asset: &mut Manifest| asset.bonds[0].patches[0].vertices.reverse(),
        |asset: &mut Manifest| asset.bonds[0].patches[0].vertices[1] = [0.0, 0.1, 0.5],
        |asset: &mut Manifest| {
            asset.bonds[0].patches[1] = asset.bonds[0].patches[0].clone();
        },
        |asset: &mut Manifest| {
            for patch in &mut asset.bonds[0].patches {
                patch.center[0] += 2.0;
                for vertex in &mut patch.vertices {
                    vertex[0] += 2.0;
                }
            }
            asset.bonds[0].center[0] += 2.0;
        },
    ] {
        let mut asset = multipatch_fixture();
        mutate(&mut asset);
        assert!(asset.validate().is_err());
    }
}

#[test]
fn invalid_patch_reports_the_failed_geometry_constraint() {
    type InvalidPatchCase = (fn(&mut BondPatchRecord), &'static str);
    let cases: [InvalidPatchCase; 3] = [
        (|patch| patch.vertices.truncate(2), "面片的顶点或物理量无效"),
        (|patch| patch.normal[0] = 2.0, "面片法线不是单位向量"),
        (|patch| patch.vertices[0][0] = 0.0002, "面片顶点不共面"),
    ];
    for (mutate, expected) in cases {
        let mut asset = multipatch_fixture();
        mutate(&mut asset.bonds[0].patches[0]);
        let error = asset.validate().unwrap_err();
        assert!(error.contains(expected), "{error}");
    }
}

#[test]
fn small_patch_cannot_hide_an_incorrect_normal_inside_position_tolerance() {
    let patch = BondPatchRecord {
        area: 1.6e-8,
        center: [0.0, 1e-5, 0.0005],
        normal: [0.8, 0.6, 0.0],
        area_covariance: [
            [0.0, 0.0, 0.0],
            [0.0, 1.6e-8 * 4e-10 / 12.0, 0.0],
            [0.0, 0.0, 1.6e-8 * 1e-6 / 12.0],
        ],
        vertices: vec![
            [0.0, 0.0, 0.0],
            [0.0, 2e-5, 0.0],
            [0.0, 2e-5, 0.001],
            [0.0, 0.0, 0.001],
        ],
    };
    assert!(patch_metrics(&patch).is_err());
}

#[test]
fn rejects_mesh_hash_mismatch() {
    let bytes = b"test GLB contents";
    let digest = format!("{:x}", Sha256::digest(bytes));
    assert!(validate_mesh_hash(bytes, &digest).is_ok());
    assert!(validate_mesh_hash(b"modified", &digest).is_err());
}

fn asset_app(files: Dir) -> App {
    let mut app = App::new();
    app.register_asset_source(
        AssetSourceId::Default,
        AssetSourceBuilder::new(move || {
            Box::new(MemoryAssetReader {
                root: files.clone(),
            })
        }),
    )
    .add_plugins((
        TaskPoolPlugin::default(),
        AssetPlugin {
            watch_for_changes_override: Some(false),
            ..default()
        },
        WorldSerializationPlugin,
        MeshPlugin,
        GltfPlugin::default(),
        DestructibleAssetPlugin,
    ));
    app.finish();
    app.cleanup();
    app
}

fn load_building_asset(
    app: &mut App,
    path: &'static str,
) -> Result<Handle<DestructibleAsset>, std::sync::Arc<AssetLoadError>> {
    let server = app.world().resource::<AssetServer>().clone();
    let handle = server.load::<DestructibleAsset>(path);
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        app.update();
        match server.get_load_states(handle.id()) {
            Some((LoadState::Loaded, _, RecursiveDependencyLoadState::Loaded)) => {
                return Ok(handle);
            }
            Some((LoadState::Failed(error), _, _))
            | Some((_, _, RecursiveDependencyLoadState::Failed(error))) => return Err(error),
            _ => {}
        }
        assert!(Instant::now() < deadline, "asset load timed out for {path}");
        std::thread::sleep(Duration::from_millis(1));
    }
}

const RECTANGLE_MANIFEST: &str = "buildings/rectangle.destruction.json";

fn rectangle_asset_source() -> (Dir, Manifest) {
    let asset_root = crate::test_fixtures::asset_root();
    let manifest_path = Path::new(RECTANGLE_MANIFEST);
    let manifest_bytes = std::fs::read(asset_root.join(manifest_path)).unwrap();
    let manifest: Manifest = serde_json::from_slice(&manifest_bytes).unwrap();
    let mesh_path = manifest_path.with_file_name(&manifest.mesh_file);
    let files = Dir::default();
    files.insert_asset(manifest_path, manifest_bytes);
    files.insert_asset(
        &mesh_path,
        std::fs::read(asset_root.join(&mesh_path)).unwrap(),
    );
    (files, manifest)
}

#[test]
fn asset_server_loads_bundled_geometry_and_resolves_stable_chunks() {
    let (files, manifest) = rectangle_asset_source();
    let mut app = asset_app(files);
    let handle = load_building_asset(&mut app, RECTANGLE_MANIFEST).unwrap();
    let world = app.world();
    let asset = world
        .resource::<Assets<DestructibleAsset>>()
        .get(&handle)
        .unwrap();
    assert_eq!(asset.manifest.asset_id, manifest.asset_id);
    assert_eq!(
        asset.gltf.path().unwrap().path(),
        Path::new(RECTANGLE_MANIFEST).with_file_name(&manifest.mesh_file)
    );

    let gltfs = world.resource::<Assets<Gltf>>();
    let nodes = world.resource::<Assets<GltfNode>>();
    let gltf_meshes = world.resource::<Assets<GltfMesh>>();
    let meshes = world.resource::<Assets<Mesh>>();
    let materials = world.resource::<Assets<bevy::gltf::GltfMaterial>>();
    let resolved = resolve_building(asset, gltfs, nodes, gltf_meshes, meshes, materials).unwrap();
    assert_eq!(resolved.chunks.len(), manifest.chunks.len());
    assert!(resolved.bounds_min.distance(Vec3::new(0.0, 0.0, -6.0)) < 2e-4);
    assert!(resolved.bounds_max.distance(Vec3::new(8.0, 6.6, 0.0)) < 2e-4);
    for (index, chunk) in resolved.chunks.iter().enumerate() {
        assert_eq!(chunk.record_index, index);
        assert!(!chunk.triangles.is_empty(), "{}", manifest.chunks[index].id);
    }
    for role in [SurfaceRole::Exterior, SurfaceRole::Fracture] {
        assert!(resolved.chunks.iter().any(|chunk| {
            chunk
                .primitives
                .iter()
                .any(|primitive| primitive.surface_role == role && primitive.material.is_some())
        }));
    }

    let mut invalid = DestructibleAsset {
        manifest,
        gltf: asset.gltf.clone(),
    };
    invalid.manifest.chunks[0].position[0] += 1.0;
    let error = resolve_building(&invalid, gltfs, nodes, gltf_meshes, meshes, materials)
        .err()
        .expect("mismatched chunk pose should be rejected");
    assert!(error.contains(&invalid.manifest.chunks[0].id));
    assert!(error.contains("位姿与清单不匹配"));

    invalid.manifest.chunks[0].node = "nonexistent node".into();
    let error = resolve_building(&invalid, gltfs, nodes, gltf_meshes, meshes, materials)
        .err()
        .expect("missing named node should be rejected");
    assert!(error.contains("缺少碎块 GLB 节点 nonexistent node"));
}

#[test]
fn resolver_rejects_missing_node_metadata_mesh_and_primitive_dependencies() {
    let (files, manifest) = rectangle_asset_source();
    let mut app = asset_app(files);
    let loaded = load_building_asset(&mut app, RECTANGLE_MANIFEST).unwrap();
    let world = app.world_mut();
    let gltf = world
        .resource::<Assets<DestructibleAsset>>()
        .get(&loaded)
        .unwrap()
        .gltf
        .clone();
    let asset = DestructibleAsset { manifest, gltf };
    let node_handle = world
        .resource::<Assets<Gltf>>()
        .get(&asset.gltf)
        .unwrap()
        .named_nodes[asset.manifest.chunks[0].node.as_str()]
    .clone();
    let node = world
        .resource::<Assets<GltfNode>>()
        .get(&node_handle)
        .unwrap()
        .clone();
    let mesh_handle = node.mesh.clone().unwrap();
    let expect_error = |world: &World, expected: &str| {
        let error = resolve_building(
            &asset,
            world.resource::<Assets<Gltf>>(),
            world.resource::<Assets<GltfNode>>(),
            world.resource::<Assets<GltfMesh>>(),
            world.resource::<Assets<Mesh>>(),
            world.resource::<Assets<bevy::gltf::GltfMaterial>>(),
        )
        .err()
        .expect("invalid GLB dependency must prevent building resolution");
        assert!(error.contains(expected), "{error}");
    };

    world
        .resource_mut::<Assets<GltfNode>>()
        .get_mut(&node_handle)
        .unwrap()
        .extras = None;
    expect_error(world, "缺少稳定 ID");
    world
        .resource_mut::<Assets<GltfNode>>()
        .get_mut(&node_handle)
        .unwrap()
        .extras = Some(bevy::gltf::GltfExtras { value: "{".into() });
    expect_error(world, "EOF");
    {
        let mut nodes = world.resource_mut::<Assets<GltfNode>>();
        let mut altered = nodes.get_mut(&node_handle).unwrap();
        altered.extras = node.extras;
        altered.mesh = None;
    }
    expect_error(world, "缺少显示网格");
    world
        .resource_mut::<Assets<GltfNode>>()
        .get_mut(&node_handle)
        .unwrap()
        .mesh = Some(mesh_handle.clone());
    let mut primitives = std::mem::take(
        &mut world
            .resource_mut::<Assets<GltfMesh>>()
            .get_mut(&mesh_handle)
            .unwrap()
            .primitives,
    );
    expect_error(world, "没有 primitive");
    primitives[0].material = Some(
        world
            .resource::<Assets<bevy::gltf::GltfMaterial>>()
            .reserve_handle(),
    );
    world
        .resource_mut::<Assets<GltfMesh>>()
        .get_mut(&mesh_handle)
        .unwrap()
        .primitives = primitives;
    expect_error(world, "GLB 材料依赖缺失");
}

#[test]
fn asset_server_rejects_invalid_manifest_and_glb_dependencies() {
    let files = Dir::default();
    files.insert_asset_text(Path::new("malformed.destruction.json"), "{");
    let mut manifest = fixture_json();
    manifest["schema_version"] = 1.into();
    files.insert_asset_text(Path::new("old.destruction.json"), &manifest.to_string());
    manifest["schema_version"] = 2.into();
    manifest["mesh_file"] = "missing.glb".into();
    files.insert_asset_text(Path::new("missing.destruction.json"), &manifest.to_string());
    manifest["mesh_file"] = "test.glb".into();
    files.insert_asset_text(
        Path::new("mismatch.destruction.json"),
        &manifest.to_string(),
    );
    files.insert_asset_text(Path::new("test.glb"), "replaced bytes");

    let mut app = asset_app(files);
    for (path, expected) in [
        ("old.destruction.json", "格式 v2"),
        ("missing.destruction.json", "missing.glb"),
        ("mismatch.destruction.json", "SHA256 与清单不匹配"),
    ] {
        let error = load_building_asset(&mut app, path).unwrap_err();
        let AssetLoadError::AssetLoaderError(error) = error.as_ref() else {
            panic!("{path}: {error}");
        };
        let Some(DestructibleAssetError::Invalid(message)) =
            error.error().downcast_ref::<DestructibleAssetError>()
        else {
            panic!("{path}: {error}");
        };
        assert!(message.contains(expected), "{path}: {message}");
    }

    let error = load_building_asset(&mut app, "malformed.destruction.json").unwrap_err();
    let AssetLoadError::AssetLoaderError(error) = error.as_ref() else {
        panic!("{error}");
    };
    assert!(matches!(
        error.error().downcast_ref::<DestructibleAssetError>(),
        Some(DestructibleAssetError::Json(_))
    ));
    assert!(
        app.world()
            .resource::<Assets<DestructibleAsset>>()
            .is_empty()
    );
}

#[test]
fn authored_manifest_and_mesh_hash_are_valid() {
    let path = std::env::var_os("DESTRUCTION_ASSET_CHECK")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| {
            crate::test_fixtures::asset_root().join("buildings/rectangle.destruction.json")
        });
    let manifest: Manifest = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    manifest.validate().unwrap();
    let mesh = std::fs::read(path.parent().unwrap().join(&manifest.mesh_file)).unwrap();
    validate_mesh_hash(&mesh, &manifest.mesh_sha256).unwrap();
}

#[test]
fn surface_roles_require_explicit_material_metadata() {
    assert_eq!(
        surface_role(Some(r#"{"bd_surface_role":"fracture"}"#)).unwrap(),
        SurfaceRole::Fracture
    );
    assert_eq!(
        surface_role(Some(r#"{"bd_surface_role":"exterior"}"#)).unwrap(),
        SurfaceRole::Exterior
    );
    assert!(surface_role(None).is_err());
    assert!(surface_role(Some("{}")).is_err());
    assert!(surface_role(Some(r#"{"bd_surface_role":"unknown"}"#)).is_err());
}

#[test]
fn triangles_support_indexed_and_nonindexed_primitives() {
    use bevy::{asset::RenderAssetUsages, mesh::Indices};
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(
        Mesh::ATTRIBUTE_POSITION,
        vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
    );
    assert_eq!(mesh_triangles(&mesh).unwrap().len(), 1);
    mesh.insert_indices(Indices::U16(vec![2, 1, 0]));
    assert_eq!(mesh_triangles(&mesh).unwrap()[0][0], Vec3::Y);
    mesh.insert_indices(Indices::U16(vec![0, 1, 9]));
    assert!(mesh_triangles(&mesh).is_err());
}

#[test]
fn triangles_reject_unsupported_topology_and_invalid_positions() {
    use bevy::asset::RenderAssetUsages;

    let line = Mesh::new(PrimitiveTopology::LineList, RenderAssetUsages::default());
    assert!(mesh_triangles(&line).unwrap_err().contains("三角面列表"));

    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    assert!(mesh_triangles(&mesh).unwrap_err().contains("POSITION"));

    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, vec![[f32::NAN, 0.0, 0.0]; 3]);
    assert!(mesh_triangles(&mesh).unwrap_err().contains("非有限顶点"));

    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, vec![[0.0, 0.0, 0.0]; 2]);
    assert!(
        mesh_triangles(&mesh)
            .unwrap_err()
            .contains("三角面索引无效")
    );
}

#[test]
fn bundled_buildings_match_manifests_and_all_material_primitives() {
    let directory = crate::test_fixtures::asset_root().join("buildings");
    for name in [
        "rectangle",
        "l_shape",
        "courtyard",
        "highrise_slab",
        "highrise_l",
        "bridge",
    ] {
        let manifest: Manifest = serde_json::from_slice(
            &std::fs::read(directory.join(format!("{name}.destruction.json"))).unwrap(),
        )
        .unwrap();
        manifest
            .validate()
            .unwrap_or_else(|error| panic!("{name}: {error}"));
        let bytes = std::fs::read(directory.join(&manifest.mesh_file)).unwrap();
        validate_mesh_hash(&bytes, &manifest.mesh_sha256).unwrap();
        let word =
            |offset: usize| u32::from_le_bytes(bytes[offset..offset + 4].try_into().unwrap());
        assert_eq!(word(0), 0x46546c67);
        assert_eq!(word(4), 2);
        assert_eq!(word(8) as usize, bytes.len());
        assert_eq!(word(16), 0x4e4f534a);
        let document: serde_json::Value =
            serde_json::from_slice(&bytes[20..20 + word(12) as usize]).unwrap();
        let nodes = document["nodes"].as_array().unwrap();
        assert_eq!(nodes.len(), manifest.chunks.len());
        let nodes: BTreeMap<_, _> = nodes
            .iter()
            .map(|node| (node["name"].as_str().unwrap(), node))
            .collect();
        assert_eq!(nodes.len(), manifest.chunks.len());
        let mut primitive_count = 0;
        for chunk in &manifest.chunks {
            let node = nodes[chunk.node.as_str()];
            assert_eq!(node["extras"]["bd_chunk_id"], chunk.id);
            assert_eq!(node["extras"]["bd_part_id"], chunk.part_id);
            let position: [f32; 3] = serde_json::from_value(node["translation"].clone()).unwrap();
            assert!(Vec3::from_array(position).distance(Vec3::from_array(chunk.position)) < 2e-4);
            let mesh = &document["meshes"][node["mesh"].as_u64().unwrap() as usize];
            let primitives = mesh["primitives"].as_array().unwrap();
            assert!(!primitives.is_empty());
            primitive_count += primitives.len();
            for primitive in primitives {
                assert!(primitive["attributes"]["POSITION"].is_u64());
                assert!(primitive["attributes"]["NORMAL"].is_u64());
                let material =
                    &document["materials"][primitive["material"].as_u64().unwrap() as usize];
                let role = material["extras"]["bd_surface_role"].as_str().unwrap();
                assert!(matches!(role, "exterior" | "fracture"));
            }
        }
        assert!(primitive_count > manifest.chunks.len());
        assert!(!manifest.anchors.is_empty());
        assert!(!manifest.bonds.is_empty());
    }
}
