use std::time::Duration;

use super::*;
use bevy::{
    camera::NormalizedRenderTarget,
    picking::{
        backend::HitData,
        events::{Pointer, PointerClick},
        pointer::{Location, PointerButton, PointerId},
    },
    winit::{UpdateMode, WinitSettings},
};

fn click(entity: Entity, button: PointerButton) -> PointerClick {
    PointerClick {
        entity,
        button,
        pointer: Pointer::new(
            PointerId::Mouse,
            Location {
                target: NormalizedRenderTarget::None {
                    width: 1,
                    height: 1,
                },
                position: Vec2::ZERO,
            },
        ),
        hit: HitData::new(Entity::PLACEHOLDER, 0.0, None, None),
        duration: Duration::ZERO,
        count: 1,
    }
}

#[test]
fn named_menu_observers_handle_label_clicks_and_expire_with_their_buttons() {
    let mut app = App::new();
    app.add_plugins(PauseMenuPlugin);
    let world = app.world_mut();
    // 最小 App 没有 WindowPlugin，PointerTraversal 仍需注册可选的 Window 组件。
    world.register_component::<Window>();
    world.run_schedule(Startup);
    let mut labels = world.query::<(Entity, &Text, &ChildOf)>();
    let mut observers = world.query::<(Entity, &Name, &Observer)>();
    for (label, action) in [
        ("Resume", MenuAction::Resume),
        ("Reload", MenuAction::Reload),
        ("Quit", MenuAction::Quit),
    ] {
        let (text, _, parent) = labels
            .iter(world)
            .find(|(_, text, _)| text.0 == label)
            .unwrap();
        let button = parent.parent();
        let (observer, name, _) = observers
            .iter(world)
            .find(|(_, _, observer)| observer.descriptor().entities() == [button])
            .expect("Named observer bound to the button");
        assert_eq!(name.as_str(), format!("Handle {label} click"));

        world.trigger(click(text, PointerButton::Secondary));
        assert!(world.resource::<Messages<MenuAction>>().is_empty());
        world.trigger(click(text, PointerButton::Primary));
        let actions = world
            .resource_mut::<Messages<MenuAction>>()
            .drain()
            .collect::<Vec<_>>();
        assert_eq!(actions, [action]);

        world.despawn(button);
        world.flush();
        assert!(world.get_entity(observer).is_err());
    }
}

#[test]
fn idle_menu_wakes_on_window_input_and_restores_both_modes_for_reload_and_play() {
    let mut app = App::new();
    let original = WinitSettings {
        focused_mode: UpdateMode::Continuous,
        unfocused_mode: UpdateMode::reactive(Duration::from_millis(40)),
    };
    app.init_resource::<PauseMenu>()
        .insert_resource(original.clone())
        .add_systems(Last, update_pause_redraw);
    let modes = |app: &App| {
        let settings = app.world().resource::<WinitSettings>();
        (settings.focused_mode, settings.unfocused_mode)
    };
    let playing = (original.focused_mode, original.unfocused_mode);
    let idle = UpdateMode::reactive_low_power(Duration::from_millis(100));
    app.update();
    assert_eq!(modes(&app), playing);
    app.world_mut().resource_mut::<PauseMenu>().open = true;
    app.update();
    app.update();
    assert_eq!(modes(&app), (idle, idle));

    app.world_mut().resource_mut::<PauseMenu>().candidate = Some(Entity::PLACEHOLDER);
    app.update();
    assert_eq!(modes(&app), playing);
    app.world_mut().resource_mut::<PauseMenu>().candidate = None;
    app.update();
    assert_eq!(modes(&app), (idle, idle));
    app.world_mut().resource_mut::<PauseMenu>().open = false;
    app.update();
    assert_eq!(modes(&app), playing);
}
