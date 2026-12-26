//! Vivarium desktop application entry point.

use bevy::{
    asset::RenderAssetUsages,
    camera::Exposure,
    core_pipeline::tonemapping::Tonemapping,
    light::{
        Atmosphere, AtmosphereEnvironmentMapLight, SunDisk, atmosphere::ScatteringMedium,
        light_consts::lux,
    },
    mesh::{Indices, PrimitiveTopology},
    pbr::{AtmosphereSettings, ExtendedMaterial, MaterialExtension},
    prelude::*,
    render::render_resource::AsBindGroup,
    shader::ShaderRef,
};
use std::f32::consts::PI;

/// Fixed observer position for the first island composition.
///
/// This is intentionally not user-controllable: Vivarium is an ambient world,
/// not a game or scene editor. The values establish a calm elevated view over
/// the initial scene origin and can be art-directed as the scene develops.
const OBSERVER_CAMERA_POSITION: Vec3 = Vec3::new(0.0, 13.0, 24.0);
/// Initial composition centre; the island and shoreline are laid out around it.
const OBSERVER_CAMERA_TARGET: Vec3 = Vec3::new(0.0, 1.0, 0.0);

/// Shared world transform for the continuous coastal landform.
const ISLAND_SHORE_SCALE: Vec3 = Vec3::new(12.0, 1.85, 8.5);
const ISLAND_SHORE_POSITION: Vec3 = Vec3::new(0.0, -0.1395, 0.0);
/// The vegetated interior is a conforming inset surface, not a second ellipsoid.
const ISLAND_INTERIOR_SCALE: Vec3 = ISLAND_SHORE_SCALE;
const ISLAND_INTERIOR_POSITION: Vec3 = ISLAND_SHORE_POSITION;
const INTERIOR_FRACTION: f32 = 0.76;
const OCEAN_LEVEL: f32 = -1.12;
const OCEAN_EXTENT: f32 = 240.0;

/// A material-aware three-band direct-light treatment for opaque island terrain.
/// Ambient and atmospheric contributions remain continuous in the shader.
#[derive(Asset, AsBindGroup, Reflect, Debug, Clone, Default)]
struct NaturalTerrainExtension {
    #[uniform(100)]
    tonal_bands: u32,
}

impl MaterialExtension for NaturalTerrainExtension {
    fn fragment_shader() -> ShaderRef {
        "shaders/natural_terrain.wesl".into()
    }

    fn deferred_fragment_shader() -> ShaderRef {
        "shaders/natural_terrain.wesl".into()
    }
}

fn main() {
    App::new()
        .add_plugins(
            DefaultPlugins.set(AssetPlugin { file_path: "../../assets".to_string(), ..default() }),
        )
        .add_plugins(
            MaterialPlugin::<ExtendedMaterial<StandardMaterial, NaturalTerrainExtension>>::default(
            ),
        )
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

/// Build an organic coastal landform from a polar heightfield.
///
/// The sandy terrain is one continuous surface from its low coastal shelf to
/// the central upland. The green interior conforms to that same heightfield
/// and terminates well inland, exposing an irregular beach rather than forming
/// a second stacked ellipsoid. Geometry is deterministic and generated once.
fn spawn_island_landform(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ExtendedMaterial<StandardMaterial, NaturalTerrainExtension>>>,
) {
    let shore_mesh = meshes.add(build_coastal_surface(1.0, 0.0));
    let interior_mesh = meshes.add(build_coastal_surface(INTERIOR_FRACTION, 1.0));
    let shore_material = materials.add(ExtendedMaterial {
        base: StandardMaterial {
            base_color: Color::srgb_u8(217, 185, 130),
            perceptual_roughness: 0.96,
            ..default()
        },
        extension: NaturalTerrainExtension { tonal_bands: 3 },
    });
    commands.spawn((
        Mesh3d(shore_mesh),
        MeshMaterial3d(shore_material),
        Transform::from_translation(ISLAND_SHORE_POSITION).with_scale(ISLAND_SHORE_SCALE),
        Name::new("Island — continuous sculpted sandy coast"),
    ));

    let interior_material = materials.add(ExtendedMaterial {
        base: StandardMaterial {
            base_color: Color::srgb_u8(40, 107, 80),
            perceptual_roughness: 1.0,
            ..default()
        },
        extension: NaturalTerrainExtension { tonal_bands: 3 },
    });
    commands.spawn((
        Mesh3d(interior_mesh),
        MeshMaterial3d(interior_material),
        Transform::from_translation(ISLAND_INTERIOR_POSITION).with_scale(ISLAND_INTERIOR_SCALE),
        Name::new("Island — conforming vegetated upland"),
    ));
}

/// Construct a radial terrain surface with an irregular coastline and broad
/// inland relief. Extent controls radial coverage; vegetated adds the low-
/// frequency upland shape while preserving beach elevation at its edge.
fn build_coastal_surface(extent: f32, vegetated: f32) -> Mesh {
    const ANGULAR_SEGMENTS: usize = 160;
    const RADIAL_SEGMENTS: usize = 32;

    let mut positions = Vec::with_capacity(1 + ANGULAR_SEGMENTS * RADIAL_SEGMENTS);
    let mut uvs = Vec::with_capacity(positions.capacity());
    positions.push([0.0, coastal_height(0.0), 0.0]);
    uvs.push([0.5, 0.5]);

    for ring in 1..=RADIAL_SEGMENTS {
        let radial = ring as f32 / RADIAL_SEGMENTS as f32;
        for segment in 0..ANGULAR_SEGMENTS {
            let angle = segment as f32 / ANGULAR_SEGMENTS as f32 * std::f32::consts::TAU;
            let coast = island_radius(angle, 0.0, 0.0);
            // Both meshes share the exact same angular boundary profile; the
            // interior is simply a smaller, conforming radial domain.
            let radius = radial * extent * coast;
            let x = angle.cos() * radius;
            let z = angle.sin() * radius;
            // Elevation follows the normalised ring, not the irregular
            // horizontal radius. This keeps every shoreline vertex on one
            // waterline while preserving the asymmetric coastline in X/Z.
            let y =
                coastal_height(radial * extent) + vegetated * upland_relief(radial, radius, angle);
            positions.push([x, y, z]);
            uvs.push([0.5 + x * 0.5, 0.5 + z * 0.5]);
        }
    }

    let mut indices = Vec::with_capacity(ANGULAR_SEGMENTS * RADIAL_SEGMENTS * 6);
    for segment in 0..ANGULAR_SEGMENTS {
        let next = (segment + 1) % ANGULAR_SEGMENTS;
        indices.extend_from_slice(&[0, (1 + next) as u32, (1 + segment) as u32]);
    }
    for ring in 0..(RADIAL_SEGMENTS - 1) {
        let inner_start = 1 + ring * ANGULAR_SEGMENTS;
        let outer_start = inner_start + ANGULAR_SEGMENTS;
        for segment in 0..ANGULAR_SEGMENTS {
            let next = (segment + 1) % ANGULAR_SEGMENTS;
            let a = (inner_start + segment) as u32;
            let b = (inner_start + next) as u32;
            let c = (outer_start + segment) as u32;
            let d = (outer_start + next) as u32;
            indices.extend_from_slice(&[a, b, c, b, d, c]);
        }
    }

    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));
    mesh.compute_smooth_normals();
    mesh
}

/// Normalised elevation profile: a low coastal shelf rises continuously toward
/// the centre, with asymmetric ridges and shallow valleys on vegetated land.
fn coastal_height(normalised_radius: f32) -> f32 {
    let inland = (1.0 - normalised_radius.clamp(0.0, 1.0)).max(0.0);
    -0.53 + 1.65 * inland.powf(0.78)
}

/// Broad, low-frequency upland relief fades to zero at the vegetated boundary,
/// so the green surface meets the underlying sandy terrain without a step.
fn upland_relief(radial: f32, radius: f32, angle: f32) -> f32 {
    let ridge = 0.22 * (1.35 * radius * angle.cos() + 0.72 * radius * angle.sin()).sin();
    let cross_ridge = 0.12 * (2.1 * radius * (angle - 0.8).cos()).cos();
    let valley = 0.06 * (3.0 * radius * (angle + 1.1).sin()).sin();
    (ridge + cross_ridge + valley) * (1.0 - radial).max(0.0).powf(0.65)
}

/// Deterministic asymmetric radial profile: broad headlands and embayments
/// dominate, while weaker harmonics prevent a repeated scallop.
fn island_radius(angle: f32, latitude: f32, layer: f32) -> f32 {
    let coastal_band = (1.0 - latitude.abs()).clamp(0.0, 1.0).powf(0.7);
    let broad = 0.12 * (2.0 * angle + 0.42).sin()
        + 0.06 * (3.0 * angle - 1.1).sin()
        + 0.035 * (5.0 * angle + 0.8).cos();
    let detail = 0.018 * (9.0 * angle - 0.3).sin();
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
        INTERIOR_FRACTION, ISLAND_INTERIOR_POSITION, ISLAND_INTERIOR_SCALE, ISLAND_SHORE_POSITION,
        ISLAND_SHORE_SCALE, OBSERVER_CAMERA_POSITION, OBSERVER_CAMERA_TARGET,
        build_coastal_surface, coastal_height, island_radius, upland_relief,
    };
    use bevy::{
        mesh::VertexAttributeValues,
        prelude::{Mesh, Transform, Vec3},
    };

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
    fn every_generated_shoreline_vertex_meets_the_ocean_waterline() {
        const ANGULAR_SEGMENTS: usize = 160;
        const RADIAL_SEGMENTS: usize = 32;
        let mesh = build_coastal_surface(1.0, 0.0);
        let Some(VertexAttributeValues::Float32x3(positions)) =
            mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("coastal mesh must expose float3 positions");
        };
        let shoreline_start = 1 + (RADIAL_SEGMENTS - 1) * ANGULAR_SEGMENTS;
        let shoreline = &positions[shoreline_start..];

        assert_eq!(shoreline.len(), ANGULAR_SEGMENTS);
        for position in shoreline {
            let edge_world_y = ISLAND_SHORE_POSITION.y + ISLAND_SHORE_SCALE.y * position[1];
            assert!(
                (edge_world_y - super::OCEAN_LEVEL).abs() < 0.02,
                "shoreline vertex at ({}, {}) is {} above sea level",
                position[0],
                position[2],
                edge_world_y - super::OCEAN_LEVEL
            );
        }
    }

    #[test]
    fn central_upland_rises_above_the_coastal_shelf() {
        let centre = coastal_height(0.0);
        let coast = coastal_height(1.0);
        assert!(centre - coast > 1.5);
    }

    #[test]
    fn vegetated_upland_contains_a_visible_ridge_and_valley() {
        let samples = [
            upland_relief(0.25, 0.3, 0.0),
            upland_relief(0.45, 0.5, 1.1),
            upland_relief(0.65, 0.7, 2.3),
            upland_relief(0.35, 0.4, 3.4),
            upland_relief(0.55, 0.6, 4.8),
        ];
        let minimum = samples.iter().copied().fold(f32::INFINITY, f32::min);
        let maximum = samples.iter().copied().fold(f32::NEG_INFINITY, f32::max);

        assert!(maximum - minimum > 0.2);
        assert!(maximum < 0.3);
        assert!(minimum > -0.3);
    }

    #[test]
    fn vegetated_surface_is_inset_with_a_continuous_shared_transform() {
        let interior_fraction = std::hint::black_box(INTERIOR_FRACTION);
        assert!(interior_fraction > 0.5 && interior_fraction < 0.9);
        assert!(upland_relief(1.0, INTERIOR_FRACTION, 0.7).abs() < 1.0e-6);
        assert_eq!(ISLAND_SHORE_POSITION, ISLAND_INTERIOR_POSITION);
        assert_eq!(ISLAND_SHORE_SCALE, ISLAND_INTERIOR_SCALE);
    }
}
