use super::*;

#[test]
fn shared_material_kinds_preserve_aliases_and_fallback() {
    for (id, kind) in [
        ("steel", MaterialKind::Steel),
        ("wood", MaterialKind::Wood),
        ("timber", MaterialKind::Wood),
        ("brick", MaterialKind::Brick),
        ("masonry", MaterialKind::Brick),
        ("concrete", MaterialKind::Other),
        ("custom", MaterialKind::Other),
    ] {
        assert_eq!(material_kind(id), kind);
    }
}

#[test]
fn material_keeps_gltf_double_sided_and_uses_material_class_for_fracture() {
    let source = GltfMaterial {
        double_sided: true,
        cull_mode: None,
        ..default()
    };
    for fracture in [false, true] {
        let material = building_material(Some(&source), fracture, "concrete");
        assert!(material.base.double_sided);
        assert!(material.base.cull_mode.is_none());
    }
    let steel = building_material(Some(&source), true, "steel");
    let concrete = building_material(Some(&source), true, "concrete");
    assert!(steel.base.double_sided);
    assert!(steel.base.metallic > concrete.base.metallic);
    assert!(concrete.extension.settings.fracture.y > 0.0);
    assert_ne!(
        steel.extension.settings.fracture_color,
        concrete.extension.settings.fracture_color
    );
}

#[test]
fn masked_grid_uses_the_same_physical_material_as_a_full_fracture_face() {
    for id in ["steel", "wood", "brick", "concrete"] {
        let grid = building_material(None, false, id);
        let fracture = building_material(None, true, id);
        assert_eq!(grid.base.depth_bias, 0.0);
        assert_eq!(fracture.base.depth_bias, 0.0);
        assert_eq!(grid.extension.contacts, EMPTY_CONTACT_MASK);
        assert_eq!(grid.extension.settings.fracture.x, 0.0);
        assert_eq!(fracture.extension.settings.fracture.x, 1.0);
        assert_eq!(
            grid.extension.settings.fracture.y,
            fracture.extension.settings.fracture.y
        );
        assert_eq!(
            grid.extension.settings.fracture_color,
            fracture.extension.settings.fracture_color
        );
        assert_eq!(
            grid.extension.settings.fracture_surface.x,
            fracture.base.perceptual_roughness
        );
        assert_eq!(
            grid.extension.settings.fracture_surface.y,
            fracture.base.metallic
        );
        assert_eq!(grid.base.perceptual_roughness, 0.88);
        assert_eq!(grid.base.metallic, 0.0);
    }
}

fn positions(mesh: &Mesh) -> &Vec<[f32; 3]> {
    let Some(VertexAttributeValues::Float32x3(values)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION)
    else {
        panic!("float3 positions");
    };
    values
}

#[test]
fn combined_surfaces_keep_both_triangle_streams_and_distinguish_contact_headers() {
    use crate::asset::mesh_triangles;

    let transform = Transform::from_xyz(1.0, -3.0, 4.0).with_rotation(Quat::from_rotation_y(0.75));
    for (outer_indexed, inner_indexed) in
        [(true, true), (false, true), (true, false), (false, false)]
    {
        let mut outer = surface_coordinates(Mesh::from(Cuboid::from_length(1.0)), transform);
        let mut inner = Mesh::from(Cuboid::from_length(0.5));
        if !outer_indexed {
            outer.duplicate_vertices();
        }
        if !inner_indexed {
            inner.duplicate_vertices();
        }
        let Some(VertexAttributeValues::Float32x2(headers)) =
            outer.attribute_mut(Mesh::ATTRIBUTE_UV_1)
        else {
            panic!()
        };
        for uv in headers {
            uv[1] = 33.0;
        }
        let outer_count = outer.count_vertices();
        let mut expected = mesh_triangles(&outer).unwrap();
        expected.extend(mesh_triangles(&inner).unwrap());
        assert!(append_fracture(&mut outer, &inner, transform));
        assert_eq!(mesh_triangles(&outer).unwrap(), expected);
        assert!(inner.attribute(Mesh::ATTRIBUTE_UV_1).is_none());
        let Some(VertexAttributeValues::Float32x2(z)) = outer.attribute(Mesh::ATTRIBUTE_UV_1)
        else {
            panic!()
        };
        assert!(z[..outer_count].iter().all(|uv| uv[1] == 33.0));
        assert!(z[outer_count..].iter().all(|uv| uv[1] == -1.0));
        for (&position, rest) in positions(&outer).iter().zip(coordinates(&outer)) {
            assert_eq!(transform.transform_point(position.into()), rest);
        }
    }
}

#[test]
fn incompatible_layout_or_raster_state_keeps_separate_primitives() {
    let mut outer = surface_coordinates(Mesh::from(Cuboid::from_length(1.0)), Transform::IDENTITY);
    let mut inner = Mesh::from(Cuboid::from_length(0.5));
    inner.remove_attribute(Mesh::ATTRIBUTE_NORMAL);
    let original = positions(&outer).clone();
    assert!(!append_fracture(&mut outer, &inner, Transform::IDENTITY));
    assert_eq!(positions(&outer), &original);
    let base = GltfMaterial::default();
    let mut other = GltfMaterial {
        base_color: Color::BLACK,
        metallic: 0.8,
        ..default()
    };
    assert!(compatible_surfaces(&base, &other));
    other.alpha_mode = AlphaMode::Blend;
    assert!(!compatible_surfaces(&base, &other));
    other.alpha_mode = AlphaMode::Opaque;
    other.cull_mode = None;
    assert!(!compatible_surfaces(&base, &other));
}

fn coordinates(mesh: &Mesh) -> Vec<Vec3> {
    let Some(VertexAttributeValues::Float32x2(xy)) = mesh.attribute(Mesh::ATTRIBUTE_UV_0) else {
        panic!("surface xy coordinates");
    };
    let Some(VertexAttributeValues::Float32x2(z)) = mesh.attribute(Mesh::ATTRIBUTE_UV_1) else {
        panic!("surface z coordinates");
    };
    xy.iter()
        .zip(z)
        .map(|(xy, z)| Vec3::new(xy[0], xy[1], z[0]))
        .collect()
}

#[test]
fn attached_coordinates_share_phase_across_chunks_and_cache_without_mutating_source() {
    let mut meshes = Assets::<Mesh>::default();
    let mut cache = SurfaceMeshCache::default();
    let source = meshes.add(Cuboid::from_length(1.0));
    let original_uv = meshes
        .get(&source)
        .unwrap()
        .attribute(Mesh::ATTRIBUTE_UV_0)
        .cloned();
    let rest_a = Transform::from_xyz(0.5, 0.0, 0.0);
    let rest_b = Transform::from_xyz(1.5, 0.0, 0.0);
    let a = cached_surface_mesh(&mut cache, &mut meshes, &source, rest_a);
    let b = cached_surface_mesh(&mut cache, &mut meshes, &source, rest_b);
    assert_eq!(
        a,
        cached_surface_mesh(&mut cache, &mut meshes, &source, rest_a)
    );
    assert_ne!(a, b);
    assert_eq!(meshes.len(), 3);
    assert_eq!(
        meshes.get(&source).unwrap().attribute(Mesh::ATTRIBUTE_UV_0),
        original_uv.as_ref()
    );
    let on_seam = |mesh: &Mesh| {
        coordinates(mesh)
            .into_iter()
            .filter(|point| (point.x - 1.0).abs() < 1e-6)
            .collect::<Vec<_>>()
    };
    let a = on_seam(meshes.get(&a).unwrap());
    let b = on_seam(meshes.get(&b).unwrap());
    assert!(!a.is_empty());
    assert!(a.iter().all(|point| b.contains(point)));
}

#[test]
fn rim_rest_coordinates_survive_local_conversion_and_independent_rigid_motion() {
    let rest = Mesh::from(Cuboid::from_length(1.0));
    let expected = positions(&rest)
        .iter()
        .copied()
        .map(Vec3::from_array)
        .collect::<Vec<_>>();
    let chunk = Transform::from_xyz(4.13, 2.71, -1.37).with_rotation(Quat::from_euler(
        EulerRot::XYZ,
        0.2,
        0.6,
        -0.3,
    ));
    let local = Transform::from_matrix(chunk.to_matrix().inverse());
    let mesh = surface_coordinates(rest, Transform::IDENTITY).transformed_by(local);
    assert_eq!(coordinates(&mesh), expected);
    for motion in [
        Transform::IDENTITY,
        Transform::from_xyz(7.4, -1.3, 2.6).with_rotation(Quat::from_euler(
            EulerRot::XYZ,
            0.8,
            -0.4,
            0.9,
        )),
    ] {
        for ((vertex, coordinate), expected) in positions(&mesh)
            .iter()
            .zip(coordinates(&mesh))
            .zip(&expected)
        {
            let world = motion.transform_point(chunk.transform_point(Vec3::from_array(*vertex)));
            assert!(world.distance(motion.transform_point(*expected)) < 1e-5);
            assert_eq!(coordinate, *expected);
        }
        if motion != Transform::IDENTITY {
            let world = Transform::from_matrix(motion.to_matrix() * chunk.to_matrix());
            let world_locked = surface_coordinates(mesh.clone(), world);
            assert!(
                coordinates(&world_locked)
                    .iter()
                    .zip(&expected)
                    .all(|(world_phase, rest_phase)| world_phase.distance(*rest_phase) > 1.0)
            );
        }
    }
}

#[test]
fn unloaded_source_releases_cached_copies_without_removing_live_meshes() {
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        AssetPlugin::default(),
        BuildingMaterialPlugin,
    ))
    .init_asset::<Mesh>();
    app.finish();
    app.cleanup();
    let source = app
        .world_mut()
        .resource_mut::<Assets<Mesh>>()
        .add(Cuboid::from_length(1.0));
    let (live, cached_id) =
        app.world_mut()
            .resource_scope(|world, mut cache: Mut<SurfaceMeshCache>| {
                let mut meshes = world.resource_mut::<Assets<Mesh>>();
                let live =
                    cached_surface_mesh(&mut cache, &mut meshes, &source, Transform::IDENTITY);
                let cached = cached_surface_mesh(
                    &mut cache,
                    &mut meshes,
                    &source,
                    Transform::from_xyz(1.0, 0.0, 0.0),
                );
                (live, cached.id())
            });
    let material = app
        .world_mut()
        .resource_mut::<Assets<BuildingMaterial>>()
        .add(building_material(None, false, "concrete"));
    let entity = app
        .world_mut()
        .spawn((Mesh3d(live.clone()), MeshMaterial3d(material)))
        .id();
    assert_eq!(app.world().resource::<SurfaceMeshCache>().meshes.len(), 2);
    app.world_mut()
        .resource_mut::<Assets<Mesh>>()
        .remove(source.id());
    for _ in 0..4 {
        app.update();
    }
    assert!(app.world().resource::<SurfaceMeshCache>().meshes.is_empty());
    assert!(app.world().resource::<Assets<Mesh>>().get(&live).is_some());
    assert!(
        app.world()
            .resource::<Assets<Mesh>>()
            .get(cached_id)
            .is_none()
    );
    let world = app.world();
    let material = &world
        .get::<MeshMaterial3d<BuildingMaterial>>(entity)
        .unwrap()
        .0;
    let materials = world.resource::<Assets<BuildingMaterial>>();
    let contacts = &materials.get(material).unwrap().extension.contacts;
    let buffers = world.resource::<Assets<ShaderBuffer>>();
    assert_eq!(
        buffers
            .get(contacts)
            .unwrap()
            .cast_slice::<[f32; 4]>()
            .unwrap(),
        &[[0.0; 4]]
    );
    drop(live);
    app.world_mut().despawn(entity);
    for _ in 0..4 {
        app.update();
    }
    assert!(app.world().resource::<Assets<Mesh>>().is_empty());
}

#[test]
fn forward_and_deferred_materials_use_the_building_surface_shader() {
    for shader in [
        BuildingMaterial::fragment_shader(),
        BuildingMaterial::deferred_fragment_shader(),
    ] {
        let ShaderRef::Path(path) = shader else {
            panic!("Building material must load its surface shader");
        };
        assert_eq!(
            path.path(),
            std::path::Path::new("shaders/building_surface.wesl")
        );
        assert!(
            crate::test_fixtures::asset_root()
                .join(path.path())
                .is_file()
        );
    }
}
