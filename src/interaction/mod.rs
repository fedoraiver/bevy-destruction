mod damage;
mod feedback;
mod hud;
mod input;
mod selection;

use bevy::prelude::*;

pub(crate) use damage::apply_damage;
pub(crate) use feedback::build_bond_feedback;
pub(crate) use input::use_tool;

use hud::{spawn_toolbar, update_toolbar};

#[cfg(test)]
use crate::scene::{BuildingInstance, ChunkInstance, PatchInstance};
#[cfg(test)]
use avian3d::prelude::{ColliderOf, MassProperties3d, Position, RigidBody, Rotation};
#[cfg(test)]
use selection::{closest_on_triangle, surface_distance};

pub const BREAK_RADIUS: f32 = 0.4;
pub const BREAK_LIMIT: usize = 6;

pub struct InteractionPlugin;

impl Plugin for InteractionPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Tool>()
            .add_message::<DamageRequest>()
            .add_systems(Startup, spawn_toolbar)
            .add_systems(
                Update,
                (
                    use_tool.after(crate::camera::move_camera),
                    (apply_damage, update_toolbar),
                )
                    .chain(),
            );
    }
}

#[derive(Resource, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) enum Tool {
    #[default]
    Remove,
    SteelBall,
    RigidCube,
}

impl Tool {
    const ALL: [Self; 3] = [Self::Remove, Self::SteelBall, Self::RigidCube];
}

#[derive(Message)]
#[cfg_attr(feature = "acceptance-test", derive(Reflect), reflect(Message))]
pub(crate) struct DamageRequest {
    pub ray: Ray3d,
}

#[cfg(test)]
mod tests;
