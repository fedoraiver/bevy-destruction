use super::*;

#[test]
fn advancing_dust_age_preserves_the_emitted_shader_parameters() {
    let initial = DustSettings::new(MaterialKind::Wood, 1.5, DUST_VARIANTS + 2, 0.4, 0.75);
    let mut expected = initial.packed();
    assert_eq!(
        expected[0],
        Color::srgb(0.65, 0.47, 0.27)
            .to_linear()
            .to_vec4()
            .to_array()
    );
    assert_eq!(expected[1], [0.0, 1.5, 2.0, 0.4]);
    assert_eq!(expected[2], [0.75, 0.12, 0.08, 0.3]);
    expected[1][0] = 0.25;
    assert_eq!(initial.at_age(0.25).packed(), expected);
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
