use bevy::app::AppExit;
use bevy_destruction::{DemoSettingsPlugin, build_app};

fn main() -> AppExit {
    build_app().add_plugins(DemoSettingsPlugin).run()
}
