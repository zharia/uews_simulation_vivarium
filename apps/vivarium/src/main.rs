//! Vivarium desktop application entry point.

use bevy::prelude::*;

/// Fixed observer position for the first island composition.
///
/// This is intentionally not user-controllable: Vivarium is an ambient world,
/// not a game or scene editor. The values establish a calm elevated view over
/// the initial scene origin and can be art-directed once the landform exists.
const OBSERVER_CAMERA_POSITION: Vec3 = Vec3::new(0.0, 11.0, 27.0);
/// Initial composition centre; the island and shoreline are laid out around it.
const OBSERVER_CAMERA_TARGET: Vec3 = Vec3::new(0.0, 1.5, 0.0);

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_systems(Startup, (spawn_observer_camera, announce_startup))
        .run();
}

/// Install the single fixed observer camera used by the ambient presentation.
fn spawn_observer_camera(mut commands: Commands) {
    commands.spawn((
        Camera3d::default(),
        Transform::from_translation(OBSERVER_CAMERA_POSITION)
            .looking_at(OBSERVER_CAMERA_TARGET, Vec3::Y),
    ));
}

fn announce_startup() {
    info!("Vivarium is starting — life, unfolding.");
}

#[cfg(test)]
mod tests {
    use super::{OBSERVER_CAMERA_POSITION, OBSERVER_CAMERA_TARGET};
    use bevy::prelude::{Transform, Vec3};

    #[test]
    fn observer_camera_faces_the_initial_composition_centre() {
        let transform = Transform::from_translation(OBSERVER_CAMERA_POSITION)
            .looking_at(OBSERVER_CAMERA_TARGET, Vec3::Y);
        let expected_direction = (OBSERVER_CAMERA_TARGET - OBSERVER_CAMERA_POSITION).normalize();
        let actual_direction = transform.rotation * Vec3::NEG_Z;

        assert!(actual_direction.distance(expected_direction) < 1.0e-5);
    }

    #[test]
    fn observer_camera_is_elevated_and_outside_the_scene_origin() {
        assert!(OBSERVER_CAMERA_POSITION.y > OBSERVER_CAMERA_TARGET.y);
        assert!(OBSERVER_CAMERA_POSITION.distance(OBSERVER_CAMERA_TARGET) > 20.0);
    }
}
