use std::time::Duration;

use bevy::winit::{UpdateMode, WinitSettings};

use super::*;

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
