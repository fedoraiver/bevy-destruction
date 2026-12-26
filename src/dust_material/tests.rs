use super::*;

#[test]
fn advancing_dust_age_preserves_the_emitted_shader_parameters() {
    for (kind, color) in [
        (MaterialKind::Steel, Color::srgb(0.47, 0.49, 0.51)),
        (MaterialKind::Wood, Color::srgb(0.65, 0.47, 0.27)),
        (MaterialKind::Brick, Color::srgb(0.66, 0.38, 0.27)),
        (MaterialKind::Other, Color::srgb(0.68, 0.64, 0.55)),
    ] {
        let initial = DustSettings::new(kind, 1.5, DUST_VARIANTS + 2, 0.4, 0.75);
        let mut expected = initial.packed();
        assert_eq!(expected[0], color.to_linear().to_vec4().to_array());
        assert_eq!(expected[1], [0.0, 1.5, 2.0, 0.4]);
        assert_eq!(expected[2], [0.75, 0.12, 0.08, 0.3]);
        expected[1][0] = 0.25;
        assert_eq!(initial.at_age(0.25).packed(), expected);
    }
}

#[test]
fn warmup_dust_uses_transparent_material_with_atlas_and_instance_data() {
    use bevy::{mesh::MeshTag, scene::ScenePlugin};

    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        AssetPlugin::default(),
        ScenePlugin,
        DustMaterialPlugin,
        crate::vfx::VfxPlugin,
    ))
    .init_resource::<Assets<Mesh>>()
    .init_resource::<Assets<Image>>()
    .init_resource::<Assets<StandardMaterial>>();
    app.finish();
    app.cleanup();
    let world = app.world_mut();
    world.run_schedule(Startup);

    let (material, tag, settings) = world
        .query::<(&MeshMaterial3d<DustMaterial>, &MeshTag, &DustSettings)>()
        .single(world)
        .unwrap();
    let materials = world.resource::<Assets<DustMaterial>>();
    let dust = materials.get(&material.0).unwrap();
    assert_eq!(dust.alpha_mode(), AlphaMode::Blend);
    assert!(!DustMaterial::enable_prepass());
    assert!(!DustMaterial::enable_shadows());
    let ShaderRef::Path(shader) = DustMaterial::fragment_shader() else {
        panic!("Dust must load its fragment shader");
    };
    assert_eq!(shader.path(), std::path::Path::new("shaders/dust.wesl"));
    assert!(
        crate::test_fixtures::asset_root()
            .join(shader.path())
            .is_file()
    );
    let atlas = world.resource::<Assets<Image>>().get(&dust.atlas).unwrap();
    assert_eq!(atlas.width(), TILE_SIZE * DUST_FRAMES);
    assert_eq!(atlas.height(), TILE_SIZE * DUST_VARIANTS);
    let buffers = world.resource::<Assets<ShaderBuffer>>();
    let rows = buffers
        .get(&dust.instances)
        .unwrap()
        .cast_slice::<[[f32; 4]; 4]>()
        .unwrap();
    assert_eq!(tag.value as usize, rows.len() - 1);
    assert_eq!(rows[tag.value as usize], settings.packed());
    assert_eq!(rows[tag.value as usize][1][3], 0.0);
}

#[test]
fn atlas_has_distinct_animated_shapes_and_transparent_borders() {
    let image = dust_atlas();
    let data = image.data.as_ref().unwrap();
    let width = (TILE_SIZE * DUST_FRAMES) as usize;
    for row in 0..DUST_VARIANTS as usize {
        for frame in 0..DUST_FRAMES as usize {
            for (x, y) in [(0, 0), (63, 0), (0, 63), (63, 63)] {
                assert_eq!(data[((row * 64 + y) * width + frame * 64 + x) * 4 + 3], 0);
            }
        }
    }
    let sample = |frame: usize, variant: usize| {
        (0..64)
            .flat_map(|y| {
                (0..64).map(move |x| ((variant * 64 + y) * width + frame * 64 + x) * 4 + 3)
            })
            .map(|index| data[index])
            .collect::<Vec<_>>()
    };
    assert_ne!(sample(0, 0), sample(7, 0));
    assert_ne!(sample(3, 0), sample(3, 1));
}
