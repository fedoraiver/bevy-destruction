use std::{
    collections::{BTreeMap, BTreeSet},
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
    pub(super) exterior: &'a Handle<Mesh>,
    pub(super) fracture: Option<&'a Handle<Mesh>>,
}

impl GeometryCache {
    pub(super) fn prepare_surface_masks<'a>(
        &mut self,
        asset: AssetId<DestructibleAsset>,
        sources: impl IntoIterator<Item = SurfaceSource<'a>>,
        patches: &[ContactPatch],
        meshes: &mut Assets<Mesh>,
        buffers: &mut Assets<ShaderBuffer>,
    ) -> Result<&SurfaceMasks, String> {
        if let std::collections::btree_map::Entry::Vacant(entry) = self.surface_masks.entry(asset) {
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
                prepared.insert((source.index, source.exterior.id()), meshes.add(masked));
            }
            entry.insert(SurfaceMasks {
                meshes: prepared,
                combined_chunks,
                buffer: buffers.add(ShaderBuffer::from(builder.data().to_vec())),
            });
        }
        Ok(&self.surface_masks[&asset])
    }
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
