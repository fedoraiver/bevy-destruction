use bevy::prelude::*;

use crate::{
    camera::CameraControl,
    projectiles::{LaunchRequest, LaunchRequests, ProjectileShape},
    scene::DemoCamera,
};

use super::{DamageRequest, Tool};

#[allow(clippy::too_many_arguments)]
pub(crate) fn use_tool(
    keys: Res<ButtonInput<KeyCode>>,
    buttons: Res<ButtonInput<MouseButton>>,
    control: Res<CameraControl>,
    windows: Query<&Window>,
    cameras: Query<(Entity, &Camera), With<DemoCamera>>,
    transforms: TransformHelper,
    mut tool: ResMut<Tool>,
    mut damage: MessageWriter<DamageRequest>,
    launches: Option<ResMut<LaunchRequests>>,
) {
    let Ok(window) = windows.single() else {
        return;
    };
    if !control.captured || control.suppress_click || !window.focused {
        return;
    }
    if let Some((selected, _)) = Tool::ALL
        .into_iter()
        .zip([KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3])
        .find(|&(_, key)| keys.just_pressed(key))
    {
        tool.set_if_neq(selected);
    }
    if !buttons.just_pressed(MouseButton::Left) {
        return;
    }
    let Ok((entity, camera)) = cameras.single() else {
        return;
    };
    let Ok(transform) = transforms.compute_global_transform(entity) else {
        return;
    };

    let shape = match *tool {
        Tool::Remove => {
            if let Ok(ray) = camera.viewport_to_world(&transform, window.size() * 0.5) {
                damage.write(DamageRequest { ray });
            }
            return;
        }
        Tool::SteelBall => ProjectileShape::Sphere,
        Tool::RigidCube => ProjectileShape::Cube,
    };
    if let Some(mut launches) = launches {
        let direction = transform.forward();
        launches.queue.push_back(LaunchRequest {
            origin: transform.translation() + direction * 1.5,
            direction,
            shape,
        });
    }
}
