use std::collections::{BTreeMap, BTreeSet};

use bevy::{platform::collections::HashMap, prelude::*};

use crate::asset::Manifest;

#[derive(Debug, PartialEq, Eq)]
pub struct Component {
    pub chunks: Vec<String>,
    pub anchored: bool,
}

pub fn components(
    manifest: &Manifest,
    alive: &BTreeSet<String>,
    bonds: &BTreeMap<String, bool>,
) -> Vec<Component> {
    let indices: HashMap<&str, usize> = alive
        .iter()
        .enumerate()
        .map(|(index, id)| (id.as_str(), index))
        .collect();
    let mut parents: Vec<_> = (0..alive.len()).collect();
    for bond in &manifest.bonds {
        if bonds.get(&bond.id) == Some(&true)
            && let (Some(&a), Some(&b)) =
                (indices.get(bond.a.as_str()), indices.get(bond.b.as_str()))
        {
            let a = root(&mut parents, a);
            let b = root(&mut parents, b);
            parents[a] = b;
        }
    }
    // The ordered live IDs determine both component and member order, regardless of union order.
    let mut groups = vec![None; alive.len()];
    let mut components = Vec::new();
    for (index, id) in alive.iter().enumerate() {
        let group = groups[root(&mut parents, index)].get_or_insert_with(|| {
            components.push(Component {
                chunks: Vec::new(),
                anchored: false,
            });
            components.len() - 1
        });
        components[*group].chunks.push(id.clone());
    }
    for anchor in &manifest.anchors {
        if anchor.kind == "fixed"
            && let Some(&index) = indices.get(anchor.chunk.as_str())
        {
            let group = groups[root(&mut parents, index)].unwrap();
            components[group].anchored = true;
        }
    }
    components
}

fn root(parents: &mut [usize], mut index: usize) -> usize {
    while parents[index] != index {
        parents[index] = parents[parents[index]];
        index = parents[index];
    }
    index
}

pub fn inherited_velocity(
    linear: Vec3,
    angular: Vec3,
    parent_center: Vec3,
    child_center: Vec3,
) -> Vec3 {
    linear + angular.cross(child_center - parent_center)
}

#[cfg(test)]
mod tests;
