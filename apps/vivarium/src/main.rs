use bevy::prelude::*;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_systems(Startup, announce_startup)
        .run();
}

fn announce_startup() {
    info!("Vivarium is starting — life, unfolding.");
}
