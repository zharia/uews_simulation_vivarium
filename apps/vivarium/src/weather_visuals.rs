//! Visible atmospheric manifestations driven by the authoritative tropical weather model.
use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};
use crate::EnvironmentState;

const RAIN_PARTICLES: usize = 1_400;
const RAIN_FIELD_HALF_WIDTH: f32 = 10.0;
const RAIN_FIELD_HALF_DEPTH: f32 = 8.0;
const RAIN_TOP: f32 = 14.5;
const RAIN_BOTTOM: f32 = 1.0;

pub struct WeatherVisualsPlugin;

impl Plugin for WeatherVisualsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, (spawn_cloud_bank, spawn_rain_field))
            .add_systems(Update, (animate_cloud_bank, update_rain_field));
    }
}

#[derive(Component)]
struct CloudPuff {
    drift: f32,
    base_scale: Vec3,
}

#[derive(Resource)]
struct CloudMaterialHandle(Handle<StandardMaterial>);

#[derive(Clone, Copy)]
struct RainParticle {
    x: f32,
    z: f32,
    phase: f32,
    density: f32,
    width: f32,
    length: f32,
}

#[derive(Resource)]
struct RainField {
    mesh: Handle<Mesh>,
    material: Handle<StandardMaterial>,
    particles: Vec<RainParticle>,
}

fn spawn_cloud_bank(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let mesh = meshes.add(Sphere::new(1.0).mesh().uv(20, 14));
    let material = materials.add(StandardMaterial {
        base_color: Color::srgba(0.88, 0.91, 0.94, 0.14),
        unlit: true,
        alpha_mode: AlphaMode::Blend,
        cull_mode: None,
        ..default()
    });

    // The bank sits in the fixed observer's rear atmospheric plane. Overlapping
    // smooth lobes form broad cloud masses rather than a decorative sky overlay.
    for index in 0..16 {
        let a = unit_hash(index as u32 * 17 + 3);
        let b = unit_hash(index as u32 * 31 + 11);
        let c = unit_hash(index as u32 * 47 + 19);
        let base_scale = Vec3::new(2.2 + a * 3.0, 0.55 + b * 0.85, 1.45 + c * 1.7);
        let position = Vec3::new(
            -15.0 + a * 30.0,
            7.1 + b * 2.8,
            7.0 + c * 11.0,
        );
        commands.spawn((
            Mesh3d(mesh.clone()),
            MeshMaterial3d(material.clone()),
            Transform::from_translation(position).with_scale(base_scale),
            CloudPuff {
                drift: 0.65 + a * 0.7,
                base_scale,
            },
            Name::new("Dynamic tropical cloud"),
        ));
    }

    commands.insert_resource(CloudMaterialHandle(material));
}

fn animate_cloud_bank(
    time: Res<Time>,
    environment: Res<EnvironmentState>,
    material_handle: Res<CloudMaterialHandle>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut clouds: Query<(&mut Transform, &CloudPuff)>,
) {
    let cloud = environment.0.cloud_cover.clamp(0.0, 1.0);
    let rain = (environment.0.rain_rate_mm_per_hour / 30.0).clamp(0.0, 1.0);
    let (shade, opacity) = cloud_visual_response(cloud, rain);

    if let Some(material) = materials.get_mut(&material_handle.0) {
        material.base_color = Color::srgba(shade, shade * 1.015, shade * 1.04, opacity);
    }

    let wind = Vec3::new(environment.0.wind_x, 0.0, environment.0.wind_z);
    let delta = time.delta_secs();
    let scale_factor = 0.78 + cloud * 0.46;
    for (mut transform, puff) in &mut clouds {
        transform.translation += wind * (delta * 0.34 * puff.drift);
        if transform.translation.x > 19.0 {
            transform.translation.x = -19.0;
        } else if transform.translation.x < -19.0 {
            transform.translation.x = 19.0;
        }
        if transform.translation.z > 21.0 {
            transform.translation.z = 6.0;
        } else if transform.translation.z < 6.0 {
            transform.translation.z = 21.0;
        }
        transform.scale = puff.base_scale * scale_factor;
    }
}

fn spawn_rain_field(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let particles: Vec<RainParticle> = (0..RAIN_PARTICLES)
        .map(|index| {
            let i = index as u32;
            let x = (unit_hash(i.wrapping_mul(17).wrapping_add(5)) * 2.0 - 1.0)
                * RAIN_FIELD_HALF_WIDTH;
            let z = (unit_hash(i.wrapping_mul(29).wrapping_add(13)) * 2.0 - 1.0)
                * RAIN_FIELD_HALF_DEPTH;
            RainParticle {
                x,
                z,
                phase: unit_hash(i.wrapping_mul(43).wrapping_add(23)),
                density: unit_hash(i.wrapping_mul(61).wrapping_add(37)),
                width: 0.010 + unit_hash(i.wrapping_mul(73).wrapping_add(41)) * 0.014,
                length: 0.28 + unit_hash(i.wrapping_mul(89).wrapping_add(53)) * 0.34,
            }
        })
        .collect();

    let mut positions = Vec::with_capacity(RAIN_PARTICLES * 4);
    let mut normals = Vec::with_capacity(RAIN_PARTICLES * 4);
    let mut uvs = Vec::with_capacity(RAIN_PARTICLES * 4);
    let mut indices = Vec::with_capacity(RAIN_PARTICLES * 6);
    for (index, particle) in particles.iter().enumerate() {
        let y = RAIN_BOTTOM + particle.phase * (RAIN_TOP - RAIN_BOTTOM);
        let centre = Vec3::new(particle.x, y, particle.z);
        let half_width = Vec3::X * (particle.width + 4.0);
        let depth_margin = Vec3::Z * 4.0;
        let end = centre + Vec3::new(0.0, -particle.length, 0.0);
        // The initial bounds include the maximum wind displacement so the
        // renderer's static mesh AABB remains conservative during animation.
        positions.extend_from_slice(&[
            (centre - half_width - depth_margin).to_array(),
            (centre + half_width + depth_margin).to_array(),
            (end + half_width + depth_margin).to_array(),
            (end - half_width - depth_margin).to_array(),
        ]);
        normals.extend_from_slice(&[[0.0, 0.0, 1.0]; 4]);
        uvs.extend_from_slice(&[[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]]);
        let base = (index * 4) as u32;
        indices.extend_from_slice(&[base, base + 2, base + 1, base, base + 3, base + 2]);
    }

    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));
    let mesh = meshes.add(mesh);

    let material = materials.add(StandardMaterial {
        base_color: Color::srgba(0.68, 0.82, 0.96, 0.0),
        emissive: LinearRgba::rgb(0.035, 0.055, 0.075),
        unlit: true,
        alpha_mode: AlphaMode::Blend,
        cull_mode: None,
        ..default()
    });

    commands.spawn((
        Mesh3d(mesh.clone()),
        MeshMaterial3d(material.clone()),
        Transform::IDENTITY,
        Name::new("Wind-driven tropical rainfall"),
    ));
    commands.insert_resource(RainField {
        mesh,
        material,
        particles,
    });
}

fn update_rain_field(
    time: Res<Time>,
    environment: Res<EnvironmentState>,
    field: Res<RainField>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let elapsed = time.elapsed_secs_f64() as f32;
    let wind = Vec3::new(environment.0.wind_x, 0.0, environment.0.wind_z);
    let wind_shear = Vec3::new(wind.x * 0.24, 0.0, wind.z * 0.24);
    let camera_right = Vec3::X;
    let mut positions = Vec::with_capacity(field.particles.len() * 4);
    let mut visible = 0usize;

    for particle in &field.particles {
        let sample_x = (particle.x / (RAIN_FIELD_HALF_WIDTH * 2.0) + 0.5).clamp(0.0, 1.0);
        let sample_z = (particle.z / (RAIN_FIELD_HALF_DEPTH * 2.0) + 0.5).clamp(0.0, 1.0);
        let local_rate = environment.0.rainfall_at(sample_x, sample_z);
        if !rain_particle_visible(local_rate, particle.density) {
            let hidden = [particle.x, RAIN_BOTTOM, particle.z];
            positions.extend_from_slice(&[hidden, hidden, hidden, hidden]);
            continue;
        }

        visible += 1;
        let cycle = (elapsed * (0.72 + particle.density * 0.38) + particle.phase)
            .rem_euclid(1.0);
        let y = RAIN_TOP - cycle * (RAIN_TOP - RAIN_BOTTOM);
        let fall_distance = RAIN_TOP - y;
        let centre = Vec3::new(particle.x, y, particle.z) + wind_shear * fall_distance;
        let direction = (Vec3::new(wind.x * 0.30, -1.0, wind.z * 0.30)).normalize();
        let end = centre + direction * particle.length;
        let half_width = camera_right * particle.width;
        positions.extend_from_slice(&[
            (centre - half_width).to_array(),
            (centre + half_width).to_array(),
            (end + half_width).to_array(),
            (end - half_width).to_array(),
        ]);
    }

    if let Some(mesh) = meshes.get_mut(&field.mesh) {
        mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    }

    let alpha = rain_visual_alpha(visible, environment.0.rain_rate_mm_per_hour);
    if let Some(material) = materials.get_mut(&field.material) {
        material.base_color = Color::srgba(0.64, 0.79, 0.94, alpha);
    }
}

fn cloud_visual_response(cloud_cover: f32, rain_fraction: f32) -> (f32, f32) {
    let cloud = cloud_cover.clamp(0.0, 1.0);
    let rain = rain_fraction.clamp(0.0, 1.0);
    let storm = (cloud * 0.58 + rain * 0.42).clamp(0.0, 1.0);
    (0.94 - storm * 0.48, (0.025 + cloud * 0.54).clamp(0.0, 0.58))
}

fn rain_particle_visible(local_rate_mm_per_hour: f32, density: f32) -> bool {
    local_rate_mm_per_hour >= 0.35
        && density <= (local_rate_mm_per_hour / 18.0).clamp(0.0, 1.0)
}

fn rain_visual_alpha(visible_particles: usize, rain_rate_mm_per_hour: f32) -> f32 {
    if visible_particles == 0 {
        0.0
    } else {
        0.22 + (rain_rate_mm_per_hour / 24.0).clamp(0.0, 1.0) * 0.55
    }
}

fn unit_hash(mut value: u32) -> f32 {
    value ^= value >> 16;
    value = value.wrapping_mul(0x7feb_352d);
    value ^= value >> 15;
    value = value.wrapping_mul(0x846c_a68b);
    value ^= value >> 16;
    (value as f32 / u32::MAX as f32).clamp(0.0, 0.999_999_94)
}

#[cfg(test)]
mod tests {
    use super::{
        RAIN_PARTICLES, cloud_visual_response, rain_particle_visible, rain_visual_alpha, unit_hash,
    };

    #[test]
    fn deterministic_rain_field_has_stable_bounded_particle_parameters() {
        assert_eq!(RAIN_PARTICLES, 1_400);
        for index in 0..RAIN_PARTICLES as u32 {
            let a = unit_hash(index.wrapping_mul(17).wrapping_add(5));
            let b = unit_hash(index.wrapping_mul(17).wrapping_add(5));
            assert_eq!(a, b);
            assert!((0.0..1.0).contains(&a));
        }
    }

    #[test]
    fn cloud_bank_changes_from_light_scattered_cloud_to_dark_storm_mass() {
        let fair = cloud_visual_response(0.22, 0.0);
        let overcast = cloud_visual_response(0.85, 0.0);
        let storm = cloud_visual_response(1.0, 1.0);
        assert!(fair.1 < overcast.1);
        assert!(overcast.1 < storm.1);
        assert!(storm.0 < overcast.0);
        assert!(overcast.0 < fair.0);
    }

    #[test]
    fn rain_density_tracks_the_local_shower_and_stops_outside_its_footprint() {
        assert!(!rain_particle_visible(0.0, 0.0));
        assert!(!rain_particle_visible(0.2, 0.0));
        assert!(rain_particle_visible(3.6, 0.15));
        assert!(!rain_particle_visible(3.6, 0.25));
        assert!(rain_particle_visible(24.0, 0.99));
    }

    #[test]
    fn rainfall_alpha_is_zero_when_dry_and_rises_with_precipitation() {
        assert_eq!(rain_visual_alpha(0, 24.0), 0.0);
        assert_eq!(rain_visual_alpha(20, 0.0), 0.22);
        assert!(rain_visual_alpha(20, 24.0) > rain_visual_alpha(20, 3.0));
    }
}
