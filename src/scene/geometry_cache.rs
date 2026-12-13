use std::{
    collections::{BTreeMap, btree_map::Entry},
    sync::Arc,
};

use bevy::{asset::AssetEvent, prelude::*, render::storage::ShaderBuffer};

use crate::{
    asset::DestructibleAsset, contact_mask::ContactMaskBuilder, fracture_detail::ContactPatch,
    material::surface_coordinates,
};

#[derive(Resource, Default)]
pub(crate) struct GeometryCache {
    pub(super) patches: BTreeMap<AssetId<DestructibleAsset>, Arc<Vec<ContactPatch>>>,
    pub(super) surface_masks: BTreeMap<AssetId<DestructibleAsset>, SurfaceMasks>,
}

pub(super) struct SurfaceMasks {
    pub(super) meshes: BTreeMap<(usize, AssetId<Mesh>), Handle<Mesh>>,
    pub(super) buffer: Handle<ShaderBuffer>,
}

pub(super) fn prepare_surface_masks<'cache, 'src>(
    cache: &'cache mut GeometryCache,
    asset: AssetId<DestructibleAsset>,
    sources: impl IntoIterator<Item = (usize, AssetId<Mesh>, Transform, &'src str)>,
    patches: &[ContactPatch],
    meshes: &mut Assets<Mesh>,
    buffers: &mut Assets<ShaderBuffer>,
) -> Result<&'cache SurfaceMasks, String> {
    let entry = match cache.surface_masks.entry(asset) {
        Entry::Occupied(entry) => return Ok(entry.into_mut()),
        Entry::Vacant(entry) => entry,
    };
    let mut builder = ContactMaskBuilder::default();
    let mut prepared = BTreeMap::new();
    for (index, source, transform, chunk) in sources {
        let mesh = surface_coordinates(meshes.get(source).unwrap().clone(), transform);
        let masked = builder.mask_mesh(mesh, patches, chunk)?;
        prepared.insert((index, source), meshes.add(masked));
    }
    Ok(entry.insert(SurfaceMasks {
        meshes: prepared,
        buffer: buffers.add(ShaderBuffer::from(builder.data().to_vec())),
    }))
}

pub(super) fn release_geometry_cache(
    mut events: MessageReader<AssetEvent<DestructibleAsset>>,
    mut cache: ResMut<GeometryCache>,
) {
    for event in events.read() {
        if let AssetEvent::Removed { id } | AssetEvent::Modified { id } = event {
            cache.patches.remove(id);
            cache.surface_masks.remove(id);
        }
    }
}
