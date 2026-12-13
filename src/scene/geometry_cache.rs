use std::{
    collections::{BTreeMap, BTreeSet, btree_map::Entry},
    sync::Arc,
};

use bevy::{asset::AssetEvent, prelude::*, render::storage::ShaderBuffer};

use crate::{
    asset::DestructibleAsset,
    contact_mask::ContactMaskBuilder,
    fracture_detail::ContactPatch,
    material::{append_fracture, surface_coordinates},
};

#[derive(Resource, Default)]
pub(crate) struct GeometryCache {
    pub(super) patches: BTreeMap<AssetId<DestructibleAsset>, Arc<Vec<ContactPatch>>>,
    pub(super) surface_masks: BTreeMap<AssetId<DestructibleAsset>, SurfaceMasks>,
}

pub(super) struct SurfaceMasks {
    pub(super) meshes: BTreeMap<(usize, AssetId<Mesh>), Handle<Mesh>>,
    pub(super) combined_chunks: BTreeSet<usize>,
    pub(super) buffer: Handle<ShaderBuffer>,
}

pub(super) struct SurfaceSource<'a> {
    pub(super) index: usize,
    pub(super) chunk: &'a str,
    pub(super) transform: Transform,
    pub(super) exterior: AssetId<Mesh>,
    pub(super) fracture: Option<AssetId<Mesh>>,
}

pub(super) fn prepare_surface_masks<'cache, 'src>(
    cache: &'cache mut GeometryCache,
    asset: AssetId<DestructibleAsset>,
    sources: impl IntoIterator<Item = SurfaceSource<'src>>,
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
    let mut combined_chunks = BTreeSet::new();
    for source in sources {
        let mesh = surface_coordinates(
            meshes.get(source.exterior).unwrap().clone(),
            source.transform,
        );
        let mut masked = builder.mask_mesh(mesh, patches, source.chunk)?;
        if let Some(fracture) = source.fracture
            && append_fracture(&mut masked, meshes.get(fracture).unwrap(), source.transform)
        {
            combined_chunks.insert(source.index);
        }
        prepared.insert((source.index, source.exterior), meshes.add(masked));
    }
    Ok(entry.insert(SurfaceMasks {
        meshes: prepared,
        combined_chunks,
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
