//! Vivarium desktop application entry point.

use bevy::{
    camera::Exposure,
    core_pipeline::tonemapping::Tonemapping,
    light::{
        Atmosphere, AtmosphereEnvironmentMapLight, SunDisk, atmosphere::ScatteringMedium,
        light_consts::lux,
    },
    mesh::VertexAttributeValues,
    pbr::AtmosphereSettings,
    prelude::*,
};
use std::f32::consts::PI;

/// Fixed observer position for the first island composition.
///
/// This is intentionally not user-controllable: Vivarium is an ambient world,
/// not a game or scene editor. The values establish a calm elevated view over
/// the initial scene origin and can be art-directed as the scene develops.
const OBSERVER_CAMERA_POSITION: Vec3 = Vec3::new(0.0, 11.0, 27.0);
/// Initial composition centre; the island and shoreline are laid out around it.
const OBSERVER_CAMERA_TARGET: Vec3 = Vec3::new(0.0, 1.5, 0.0);

/// Scale of the broad sandy landform beneath the island's vegetated interior.
const ISLAND_SHORE_SCALE: Vec3 = Vec3::new(12.0, 1.45, 8.5);
const ISLAND_SHORE_POSITION: Vec3 = Vec3::new(0.0, -0.35, 0.0);
/// The inset green ground leaves a visible sandy margin as a natural shoreline.
const ISLAND_INTERIOR_SCALE: Vec3 = Vec3::new(9.1, 0.58, 6.15);
const ISLAND_INTERIOR_POSITION: Vec3 = Vec3::new(-0.25, 0.88, 0.15);
const OCEAN_LEVEL: f32 = -1.12;
const OCEAN_EXTENT: f32 = 240.0;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .insert_resource(ClearColor(Color::srgb(0.62, 0.79, 0.88)))
        .add_systems(
            Startup,
            (
                spawn_observer_camera,
                spawn_island_landform,
                spawn_ocean,
                spawn_atmosphere,
                spawn_daylight,
                announce_startup,
            ),
        )
        .run();
}

/// Install the single fixed observer camera used by the ambient presentation.
fn spawn_observer_camera(mut commands: Commands) {
    commands.spawn((
        Camera3d::default(),
        Transform::from_translation(OBSERVER_CAMERA_POSITION)
            .looking_at(OBSERVER_CAMERA_TARGET, Vec3::Y),
        AtmosphereSettings::default(),
        AtmosphereEnvironmentMapLight::default(),
        Exposure { ev100: 13.0 },
        Tonemapping::AcesFitted,
    ));
}

/// Build the first island silhouette from two gently irregular landform meshes.
///
/// A small, deterministic radial deformation breaks the mathematically perfect
/// ellipse while preserving a smooth, inexpensive silhouette. The larger warm
/// sand form remains visible around the inset green interior; this is deliberate
/// art direction for the first scene, not a general terrain-generation system.
fn spawn_island_landform(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let shore_mesh = meshes.add(build_island_mesh(0.0, 0.0));
    let interior_mesh = meshes.add(build_island_mesh(0.31, 0.62));
    let shore_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.78, 0.65, 0.43),
        perceptual_roughness: 0.94,
        ..default()
    });
    commands.spawn((
        Mesh3d(shore_mesh),
        MeshMaterial3d(shore_material),
        Transform::from_translation(ISLAND_SHORE_POSITION).with_scale(ISLAND_SHORE_SCALE),
        Name::new("Island — warm sandy shoreline"),
    ));

    let interior_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.20, 0.39, 0.25),
        perceptual_roughness: 1.0,
        ..default()
    });
    commands.spawn((
        Mesh3d(interior_mesh),
        MeshMaterial3d(interior_material),
        Transform::from_translation(ISLAND_INTERIOR_POSITION).with_scale(ISLAND_INTERIOR_SCALE),
        Name::new("Island — inset green ground"),
    ));
}

/// Construct a distinct, deterministic landform mesh for each island layer.
fn build_island_mesh(layer: f32, relief: f32) -> Mesh {
    let mut mesh = Sphere::new(1.0).mesh().ico(7).expect("valid island mesh");
    if let Some(VertexAttributeValues::Float32x3(positions)) =
        mesh.attribute_mut(Mesh::ATTRIBUTE_POSITION)
    {
        for position in positions {
            let angle = position[2].atan2(position[0]);
            let latitude = position[1].clamp(-1.0, 1.0);
            let coastal_band = (1.0 - latitude.abs()).clamp(0.0, 1.0).powf(0.7);
            let radius = island_radius(angle, latitude, layer);
            position[0] *= radius;
            position[2] *= radius;
            let broad_ridge = (position[0] * 0.42 + position[2] * 0.27).sin();
            let cross_ridge = (position[2] * 0.58 - position[0] * 0.19).cos();
            position[1] += coastal_band * relief * (0.58 * broad_ridge + 0.42 * cross_ridge);
            position[1] *= 1.0 + coastal_band * 0.018 * (4.0 * angle + 0.7).cos();
        }
    }
    mesh.compute_smooth_normals();
    mesh
}

/// Deterministic, asymmetric radial profile for the island's coastal silhouette.
/// Broad bays and headlands dominate; smaller harmonics keep the edge from
/// reading as a repeated scallop. Each landform layer has its own coastline.
fn island_radius(angle: f32, latitude: f32, layer: f32) -> f32 {
    let coastal_band = (1.0 - latitude.abs()).clamp(0.0, 1.0).powf(0.7);
    let broad = 0.105 * (2.0 * angle + 0.42).sin()
        + 0.052 * (3.0 * angle - 1.1).sin()
        + 0.028 * (5.0 * angle + 0.8).cos();
    let detail = 0.014 * (9.0 * angle - 0.3).sin();
    let layer_variation =
        layer * (0.035 * (4.0 * angle + 0.9).cos() + 0.018 * (7.0 * angle - 0.5).sin());
    1.0 + coastal_band * (broad + detail + layer_variation)
}

/// A quiet, broad water plane establishes the island's coastal setting.
///
/// This is intentionally a static first-pass surface: no wave simulation,
/// shoreline dynamics or high-frequency animation is introduced at M1.
fn spawn_ocean(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let ocean_mesh = meshes.add(Plane3d::default().mesh().size(OCEAN_EXTENT, OCEAN_EXTENT));
    let ocean_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.035, 0.27, 0.34),
        perceptual_roughness: 0.32,
        metallic: 0.08,
        ..default()
    });
    commands.spawn((
        Mesh3d(ocean_mesh),
        MeshMaterial3d(ocean_material),
        Transform::from_xyz(0.0, OCEAN_LEVEL, 0.0),
        Name::new("Still tropical ocean"),
    ));
}

/// Add Bevy's Earth-like scattering medium for a physically based sky.
///
/// The atmosphere is a rendering environment only; it does not introduce a
/// weather simulation or any time-varying environmental state.
fn spawn_atmosphere(
    mut commands: Commands,
    mut scattering_media: ResMut<Assets<ScatteringMedium>>,
) {
    let medium = scattering_media.add(ScatteringMedium::earth(256, 256));
    commands.spawn(Atmosphere::earth(medium));
}

/// One broad daylight source gives the first landform legible volume.
fn spawn_daylight(mut commands: Commands) {
    commands.spawn((
        DirectionalLight { illuminance: lux::RAW_SUNLIGHT, shadow_maps_enabled: true, ..default() },
        Transform::from_rotation(Quat::from_euler(EulerRot::XYZ, -PI / 4.0, PI / 8.0, 0.0)),
        SunDisk::EARTH,
        Name::new("Island daylight"),
    ));
}

fn announce_startup() {
    info!("Vivarium is starting — life, unfolding.");
}

#[cfg(test)]
mod tests {
    use super::{
        ISLAND_INTERIOR_POSITION, ISLAND_INTERIOR_SCALE, ISLAND_SHORE_POSITION, ISLAND_SHORE_SCALE,
        OBSERVER_CAMERA_POSITION, OBSERVER_CAMERA_TARGET, island_radius,
    };
    use bevy::prelude::{Transform, Vec3};

    #[test]
    fn island_shoreline_has_bounded_natural_variation() {
        let radii: Vec<f32> = (0..128)
            .map(|step| {
                let angle = step as f32 / 128.0 * std::f32::consts::TAU;
                island_radius(angle, 0.0, 0.0)
            })
            .collect();
        let minimum = radii.iter().copied().fold(f32::INFINITY, f32::min);
        let maximum = radii.iter().copied().fold(f32::NEG_INFINITY, f32::max);

        assert!(minimum > 0.75);
        assert!(maximum < 1.25);
        assert!(maximum - minimum > 0.20);
        assert_eq!(island_radius(0.0, 1.0, 0.0), 1.0);
        assert_eq!(island_radius(0.0, -1.0, 0.0), 1.0);
    }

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
        let camera_position = std::hint::black_box(OBSERVER_CAMERA_POSITION);
        let target_position = std::hint::black_box(OBSERVER_CAMERA_TARGET);

        assert!(camera_position.y > target_position.y);
        assert!(camera_position.distance(target_position) > 20.0);
    }

    #[test]
    fn ocean_surface_sits_below_the_island_interior() {
        let shore_position = std::hint::black_box(ISLAND_SHORE_POSITION);
        let shore_scale = std::hint::black_box(ISLAND_SHORE_SCALE);
        let interior_position = std::hint::black_box(ISLAND_INTERIOR_POSITION);
        let interior_scale = std::hint::black_box(ISLAND_INTERIOR_SCALE);
        let ocean_level = std::hint::black_box(super::OCEAN_LEVEL);
        let ocean_extent = std::hint::black_box(super::OCEAN_EXTENT);

        assert!(shore_position.y - shore_scale.y < ocean_level);
        assert!(ocean_level < interior_position.y - interior_scale.y);
        assert!(ocean_extent > shore_scale.x * 10.0);
    }

    #[test]
    fn sandy_shoreline_remains_visible_around_the_green_interior() {
        let shore_position = std::hint::black_box(ISLAND_SHORE_POSITION);
        let shore_scale = std::hint::black_box(ISLAND_SHORE_SCALE);
        let interior_position = std::hint::black_box(ISLAND_INTERIOR_POSITION);
        let interior_scale = std::hint::black_box(ISLAND_INTERIOR_SCALE);

        assert!(shore_scale.x > interior_scale.x);
        assert!(shore_scale.z > interior_scale.z);
        assert!(shore_position.y < interior_position.y);
        assert!(interior_scale.y < shore_scale.y);
    }
}
