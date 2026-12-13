use std::{
    collections::BTreeMap,
    sync::{Arc, Weak},
};

use bevy::{
    asset::RenderAssetUsages, camera::visibility::NoFrustumCulling, ecs::system::SystemParam,
    mesh::PrimitiveTopology, prelude::*,
};

use crate::{
    fracture_detail::{ContactPatch, detail_mesh},
    material::{BuildingMaterial, rim_material, surface_coordinates},
    menu::PendingReload,
    settings::DemoSettings,
};

use super::{
    BondInstance, BuildingInstance, ChunkInstance, DamageDetail, DemoCamera, DetailStats,
    PatchInstance, PatchOfBond, RefreshDamageDetails,
};

const DETAIL_TRIANGLE_LIMIT: usize = 180_000;

#[derive(Resource, Default)]
pub(crate) struct RimMaterials {
    by_material: BTreeMap<String, Handle<BuildingMaterial>>,
}

#[derive(SystemParam)]
pub(crate) struct SceneMaterials<'w> {
    pub(super) assets: ResMut<'w, Assets<BuildingMaterial>>,
    rims: ResMut<'w, RimMaterials>,
}

impl SceneMaterials<'_> {
    pub(super) fn rim(&mut self, material_id: &str) -> Handle<BuildingMaterial> {
        if let Some(handle) = self.rims.by_material.get(material_id) {
            return handle.clone();
        }
        let handle = self.assets.add(rim_material(material_id));
        self.rims
            .by_material
            .insert(material_id.into(), handle.clone());
        handle
    }
}

#[derive(Component)]
pub(super) struct RimPipelineWarmup {
    frames_remaining: u32,
}

struct CachedDetailMesh {
    mesh: Mesh,
    triangles: usize,
}

pub(super) struct DetailMeshCache {
    // 同一资产重载前后的面片索引可相同，只有共享同一份几何的实例才能复用网格。
    geometry: Weak<Vec<ContactPatch>>,
    by_patch: BTreeMap<(usize, bool), Option<Arc<CachedDetailMesh>>>,
}

fn cache_for_geometry<'a>(
    caches: &'a mut Vec<DetailMeshCache>,
    geometry: &Arc<Vec<ContactPatch>>,
) -> &'a mut DetailMeshCache {
    let source = Arc::downgrade(geometry);
    if let Some(index) = caches
        .iter()
        .position(|cache| cache.geometry.ptr_eq(&source))
    {
        return &mut caches[index];
    }
    caches.push(DetailMeshCache {
        geometry: source,
        by_patch: BTreeMap::new(),
    });
    caches.last_mut().unwrap()
}

fn update_cache_stats(caches: &[DetailMeshCache], stats: &mut DetailStats) {
    let meshes = caches
        .iter()
        .flat_map(|cache| cache.by_patch.values().flatten());
    (stats.cached_meshes, stats.cached_triangles) = meshes
        .fold((0, 0), |(count, triangles), mesh| {
            (count + 1, triangles + mesh.triangles)
        });
}

pub(super) fn warm_rim_pipeline(
    mut commands: Commands,
    settings: Res<DemoSettings>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: SceneMaterials,
) {
    if !settings.detail {
        return;
    }
    // Match the real rim vertex layout, including attached surface coordinates and its prepass.
    let mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(
        Mesh::ATTRIBUTE_POSITION,
        vec![[-0.5, -0.5, 0.0], [0.5, -0.5, 0.0], [0.0, 0.5, 0.0]],
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0, 0.0, 1.0]; 3])
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, vec![[0.0, 0.5, 1.0, 1.0]; 3]);
    let mesh = surface_coordinates(mesh, Transform::IDENTITY);
    commands.spawn((
        Name::new("Fracture rim pipeline warmup"),
        RimPipelineWarmup {
            frames_remaining: 90,
        },
        NoFrustumCulling,
        Mesh3d(meshes.add(mesh)),
        MeshMaterial3d(materials.rim("concrete")),
        Transform::from_xyz(0.0, 0.0, -1.0).with_scale(Vec3::splat(0.00001)),
        Visibility::Visible,
    ));
}

pub(super) fn maintain_rim_warmup(
    mut commands: Commands,
    cameras: Query<&Transform, With<DemoCamera>>,
    mut warmups: Query<(Entity, &mut RimPipelineWarmup, &mut Transform), Without<DemoCamera>>,
) {
    for (entity, mut warmup, mut transform) in &mut warmups {
        warmup.frames_remaining -= 1;
        if warmup.frames_remaining == 0 {
            commands.entity(entity).despawn();
        } else if let Ok(camera) = cameras.single() {
            transform.translation =
                camera.translation + camera.rotation * Vec3::new(0.35, -0.2, -1.0);
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn update_details(
    mut commands: Commands,
    settings: Res<DemoSettings>,
    instances: Query<(&BuildingInstance, Has<PendingReload>)>,
    dirty: Query<Entity, (With<BuildingInstance>, With<RefreshDamageDetails>)>,
    chunks: Query<(&ChunkInstance, Option<&Children>)>,
    bonds: Query<&BondInstance>,
    patches: Query<(&PatchInstance, &PatchOfBond)>,
    details: Query<&DamageDetail>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: SceneMaterials,
    mut caches: Local<Vec<DetailMeshCache>>,
    mut stats: ResMut<DetailStats>,
) {
    // 即使关闭了细节显示或没有新的破坏请求，也要释放失去最后一个来源的网格。
    let previous = caches.len();
    caches.retain(|cache| cache.geometry.strong_count() > 0);
    if !settings.detail || dirty.is_empty() {
        if previous != caches.len() {
            update_cache_stats(&caches, &mut stats);
        }
        return;
    }
    for building in &dirty {
        commands.entity(building).remove::<RefreshDamageDetails>();
    }
    let start = bevy::platform::time::Instant::now();
    let mut triangle_count = 0;
    let mut mesh_count = 0;
    // The triangle budget applies to all buildings, including those without a refresh request.
    let mut buildings = instances.iter().collect::<Vec<_>>();
    buildings.sort_by_key(|(instance, pending)| (*pending, instance.scene_slot));
    for (instance, _) in buildings {
        let Some(&first) = instance.patches.first() else {
            continue;
        };
        let (first, _) = patches.get(first).unwrap();
        let detail_cache = cache_for_geometry(&mut caches, &first.geometry);
        let mut exposed = BTreeMap::<String, Vec<&PatchInstance>>::new();
        let alive = |id: &str| chunks.get(instance.chunks[id]).unwrap().0.alive;
        for &entity in &instance.patches {
            let (runtime_patch, owner) = patches.get(entity).unwrap();
            let patch = runtime_patch.patch();
            if let Some(survivor) = patch.exposed_survivor(alive) {
                exposed
                    .entry(survivor.to_owned())
                    .or_default()
                    .push(runtime_patch);
            } else if alive(&patch.a) && alive(&patch.b) && !bonds.get(owner.bond).unwrap().active {
                for id in [&patch.a, &patch.b] {
                    exposed.entry(id.clone()).or_default().push(runtime_patch);
                }
            }
        }
        for (id, &chunk_entity) in &instance.chunks {
            let (chunk, children) = chunks.get(chunk_entity).unwrap();
            let mut selected = Vec::new();
            let mut patch_ids = Vec::new();
            for &runtime_patch in exposed.get(id).into_iter().flatten() {
                let patch = runtime_patch.patch();
                let cached = detail_cache
                    .by_patch
                    .entry((runtime_patch.index, patch.a == *id))
                    .or_insert_with(|| {
                        detail_mesh(patch, id).map(|mesh| {
                            let triangles = mesh
                                .indices()
                                .map_or(mesh.count_vertices(), |indices| indices.len())
                                / 3;
                            Arc::new(CachedDetailMesh { mesh, triangles })
                        })
                    });
                if let Some(cached) = cached {
                    if triangle_count + cached.triangles > DETAIL_TRIANGLE_LIMIT {
                        continue;
                    }
                    triangle_count += cached.triangles;
                    selected.push(cached.clone());
                    patch_ids.push(patch.id.clone());
                }
            }
            if let Some((entity, old)) = children
                .into_iter()
                .flatten()
                .find_map(|&entity| details.get(entity).ok().map(|detail| (entity, detail)))
            {
                if old.patch_ids == patch_ids {
                    mesh_count += 1;
                    continue;
                }
                commands.entity(entity).despawn();
            }
            let mut selected = selected.into_iter();
            let combined = selected.next().map(|first| {
                let mut mesh = first.mesh.clone();
                for part in selected {
                    mesh.merge(&part.mesh).expect("Consistent rim mesh layout");
                }
                mesh
            });
            if let Some(mesh) = combined {
                #[cfg(feature = "acceptance-test")]
                let triangles = mesh
                    .indices()
                    .map_or(mesh.count_vertices(), |indices| indices.len())
                    / 3;
                let material = materials.rim(&chunk.material);
                let local = Transform::from_matrix(chunk.transform.to_matrix().inverse());
                mesh_count += 1;
                commands.spawn((
                    Name::new("Exposed jagged fracture rim"),
                    ChildOf(chunk_entity),
                    Mesh3d(
                        meshes.add(
                            surface_coordinates(mesh, Transform::IDENTITY).transformed_by(local),
                        ),
                    ),
                    MeshMaterial3d(material),
                    Transform::IDENTITY,
                    DamageDetail {
                        patch_ids,
                        #[cfg(feature = "acceptance-test")]
                        triangles,
                    },
                ));
            }
        }
    }
    stats.active_meshes = mesh_count;
    stats.triangles = triangle_count;
    update_cache_stats(&caches, &mut stats);
    stats.max_update_ms = stats
        .max_update_ms
        .max(start.elapsed().as_secs_f64() * 1000.0);
}

pub(super) fn detail_lod(
    cameras: Query<&GlobalTransform, With<DemoCamera>>,
    mut details: Query<(&GlobalTransform, &mut Visibility), With<DamageDetail>>,
) {
    let Ok(camera) = cameras.single() else {
        return;
    };
    for (transform, mut visibility) in &mut details {
        let distance_squared = transform
            .translation()
            .distance_squared(camera.translation());
        if distance_squared > 28.0 * 28.0 {
            visibility.set_if_neq(Visibility::Hidden);
        } else if distance_squared < 24.0 * 24.0 {
            visibility.set_if_neq(Visibility::Inherited);
        }
    }
}
