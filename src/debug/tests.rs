use std::any::TypeId;

use super::*;
use bevy::{
    app::TaskPoolPlugin,
    asset::RenderAssetUsages,
    gizmos::{GizmoAsset, GizmoHandles},
    mesh::Indices,
};

fn triangle(vertices: [[f32; 3]; 3]) -> Mesh {
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::MAIN_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, vertices.to_vec())
}

#[test]
fn zero_toggles_on_press_edges_for_both_keyboard_locations() {
    let mut app = App::new();
    app.add_plugins((TaskPoolPlugin::default(), AssetPlugin::default()))
        .init_asset::<GizmoAsset>()
        .init_resource::<ButtonInput<KeyCode>>()
        .add_plugins(FractureDebugPlugin);
    let world = app.world_mut();
    for (offset, visibility) in [
        (Vec3::Y, InheritedVisibility::VISIBLE),
        (Vec3::Z, InheritedVisibility::HIDDEN),
    ] {
        world.spawn((
            Name::new("Chunk edge fixture"),
            FractureEdges {
                segments: vec![[Vec3::ZERO, Vec3::X]],
            },
            GlobalTransform::from_translation(offset),
            visibility,
        ));
    }
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::Digit0);
    app.update();
    let world = app.world();
    assert!(world.resource::<DebugOverlay>().enabled);
    let config = world
        .resource::<GizmoConfigStore>()
        .config::<FractureGizmos>()
        .0;
    assert!(config.depth_bias < 0.0);
    let group = TypeId::of::<FractureGizmos>();
    let handle = world.resource::<GizmoHandles>().handles()[&group]
        .as_ref()
        .unwrap();
    let buffer = world
        .resource::<Assets<GizmoAsset>>()
        .get(handle)
        .unwrap()
        .buffer();
    assert_eq!(buffer.list_positions, [Vec3::Y, Vec3::Y + Vec3::X]);
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .clear();
    app.update();
    assert!(app.world().resource::<DebugOverlay>().enabled);
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::Numpad0);
    app.update();
    assert!(!app.world().resource::<DebugOverlay>().enabled);
    assert!(app.world().resource::<GizmoHandles>().handles()[&group].is_none());
}

#[test]
fn welds_material_primitives_and_removes_the_square_diagonal() {
    let a = triangle([[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0]]);
    let b = triangle([[0.000003, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0]]);
    let edges = fracture_edges([&a, &b]).unwrap();
    assert_eq!(edges.segments.len(), 4);
}

#[test]
fn preserves_real_folds_and_open_boundaries() {
    let a = triangle([[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]]);
    let b = triangle([[1.0, 0.0, 0.0], [0.0, 0.0, 0.0], [0.0, 0.0, 1.0]]);
    assert_eq!(fracture_edges([&a, &b]).unwrap().segments.len(), 5);
}

#[test]
fn removes_coplanar_edges_at_material_t_junctions() {
    let a = triangle([[0.0, 0.0, 0.0], [2.0, 0.0, 0.0], [1.0, 1.0, 0.0]]);
    let b = triangle([[1.0, 0.0, 0.0], [0.0, 0.0, 0.0], [1.0, -1.0, 0.0]]);
    let c = triangle([[2.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, -1.0, 0.0]]);
    let edges = fracture_edges([&a, &b, &c]).unwrap();
    assert_eq!(edges.segments.len(), 4);
}

#[test]
fn wide_indices_keep_valid_edges_and_skip_degenerate_triangles() {
    let mut mesh = triangle([
        Vec3::ZERO.to_array(),
        Vec3::X.to_array(),
        Vec3::Y.to_array(),
    ]);
    let expected = fracture_edges([&mesh]).unwrap().segments;
    assert_eq!(expected.len(), 3);
    mesh.insert_indices(Indices::U32(vec![0, 1, 2, 0, 0, 1]));
    assert_eq!(fracture_edges([&mesh]).unwrap().segments, expected);
}

#[test]
fn malformed_meshes_report_the_invalid_input() {
    let lines = Mesh::new(PrimitiveTopology::LineList, RenderAssetUsages::MAIN_WORLD);
    assert_eq!(
        fracture_edges([&lines]).err().as_deref(),
        Some("fracture debug mesh must contain triangles")
    );
    let missing_positions = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::MAIN_WORLD,
    );
    assert_eq!(
        fracture_edges([&missing_positions]).err().as_deref(),
        Some("fracture debug mesh has no float3 positions")
    );

    let mut mesh = triangle([
        Vec3::ZERO.to_array(),
        Vec3::X.to_array(),
        Vec3::Y.to_array(),
    ]);
    for (indices, expected) in [
        (vec![0, 1], "fracture debug mesh has an incomplete triangle"),
        (
            vec![0, 1, 3],
            "fracture debug mesh has an invalid vertex index",
        ),
    ] {
        mesh.insert_indices(Indices::U32(indices));
        assert_eq!(fracture_edges([&mesh]).err().as_deref(), Some(expected));
    }
}
