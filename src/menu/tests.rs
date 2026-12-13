use super::*;
use bevy::{
    camera::NormalizedRenderTarget,
    picking::{
        backend::HitData,
        events::{Pointer, PointerClick},
        pointer::{Location, PointerButton, PointerId},
    },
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
        duration: std::time::Duration::ZERO,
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
