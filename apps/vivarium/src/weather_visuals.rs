//! Visible atmospheric manifestations driven by the authoritative tropical weather model.
use crate::{AtmosphericState, CloudSimulationState, EnvironmentState};
use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology},
    pbr::Material,
    prelude::*,
    render::render_resource::{
        AsBindGroup, Extent3d, TextureDimension, TextureFormat, TextureUsages,
    },
    shader::ShaderRef,
};

const RAIN_PARTICLES: usize = 1_400;
const RAIN_FIELD_HALF_WIDTH: f32 = 10.0;
const RAIN_FIELD_HALF_DEPTH: f32 = 8.0;
const RAIN_TOP: f32 = 14.5;
const RAIN_BOTTOM: f32 = 1.0;

pub struct WeatherVisualsPlugin;

impl Plugin for WeatherVisualsPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(MaterialPlugin::<CloudVolumeMaterial>::default())
            .add_systems(Startup, (spawn_cloud_volume, spawn_rain_field))
            .add_systems(Update, (update_cloud_volume_texture, update_rain_field));
    }
}

/// A raymarched volume whose density texture is sourced from the 3-D cloud solver.
#[derive(Asset, AsBindGroup, Reflect, Debug, Clone)]
struct CloudVolumeMaterial {
    #[uniform(0)]
    bounds_min: Vec4,
    #[uniform(1)]
    bounds_size: Vec4,
    #[texture(2, dimension = "3d")]
    #[sampler(3)]
    density_texture: Handle<Image>,
    #[uniform(4)]
    weather: Vec4,
    #[uniform(5)]
    illumination: Vec4,
}

impl Material for CloudVolumeMaterial {
    fn fragment_shader() -> ShaderRef {
        "shaders/cloud_volume.wesl".into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
    }

    fn enable_prepass() -> bool {
        false
    }

    fn enable_shadows() -> bool {
        false
    }
}

#[derive(Resource)]
struct CloudDensityField {
    image: Handle<Image>,
    material: Handle<CloudVolumeMaterial>,
}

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

fn spawn_cloud_volume(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<CloudVolumeMaterial>>,
    mut images: ResMut<Assets<Image>>,
    cloud: Res<CloudSimulationState>,
    environment: Res<EnvironmentState>,
    atmosphere: Res<AtmosphericState>,
) {
    let [nx, ny, nz] = cloud.domain.dimensions();
    let density = cloud_density_bytes(&cloud.domain, environment.0.cloud_cover);
    let mut image = Image::new_fill(
        Extent3d { width: nx as u32, height: ny as u32, depth_or_array_layers: nz as u32 },
        TextureDimension::D3,
        &density,
        TextureFormat::R8Unorm,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );
    image.texture_descriptor.usage |= TextureUsages::COPY_DST;
    let image = images.add(image);

    let solar = crate::solar_light_response(crate::solar_fraction_at_minute(
        environment.0.elapsed_minutes(),
    ));
    let material = materials.add(CloudVolumeMaterial {
        // The fixed observer looks down across the island. Keep both seeded
        // condensate layers within its upper sky frustum instead of placing
        // the solver volume entirely above the camera's view.
        bounds_min: Vec4::new(-20.0, -2.0, -22.0, 0.0),
        bounds_size: Vec4::new(40.0, 18.0, 20.0, 0.0),
        density_texture: image.clone(),
        weather: Vec4::new(
            environment.0.wind_x,
            environment.0.wind_z,
            environment.0.cloud_cover,
            (environment
                .0
                .rain_rate_mm_per_hour
                .max(environment.0.max_cloud_fallout_rate_mm_per_hour())
                / 30.0)
                .clamp(0.0, 1.0),
        ),
        illumination: Vec4::new(
            solar.x,
            solar.y,
            atmosphere.effects.flash_intensity,
            atmosphere.effects.rainbow_strength,
        ),
    });
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(40.0, 18.0, 20.0))),
        MeshMaterial3d(material.clone()),
        Transform::from_xyz(0.0, 7.0, -12.0),
        Name::new("Solver-driven volumetric tropical cloud"),
    ));
    commands.insert_resource(CloudDensityField { image, material });
}

fn update_cloud_volume_texture(
    cloud: Res<CloudSimulationState>,
    environment: Res<EnvironmentState>,
    atmosphere: Res<AtmosphericState>,
    field: Res<CloudDensityField>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<CloudVolumeMaterial>>,
) {
    if !cloud.is_changed() && !environment.is_changed() && !atmosphere.is_changed() {
        return;
    }
    if let Some(mut image) = images.get_mut(&field.image) {
        image.data = Some(cloud_density_bytes(&cloud.domain, environment.0.cloud_cover));
    }
    if let Some(mut material) = materials.get_mut(&field.material) {
        material.weather = Vec4::new(
            environment.0.wind_x,
            environment.0.wind_z,
            environment.0.cloud_cover,
            (environment
                .0
                .rain_rate_mm_per_hour
                .max(environment.0.max_cloud_fallout_rate_mm_per_hour())
                / 30.0)
                .clamp(0.0, 1.0),
        );
        let solar = crate::solar_light_response(crate::solar_fraction_at_minute(
            environment.0.elapsed_minutes(),
        ));
        material.illumination = Vec4::new(
            solar.x,
            solar.y,
            atmosphere.effects.flash_intensity,
            atmosphere.effects.rainbow_strength,
        );
    }
}

fn cloud_density_bytes(domain: &vivarium_core::cloud::CloudDomain, cloud_cover: f32) -> Vec<u8> {
    let [nx, ny, nz] = domain.dimensions();
    let mut density = Vec::with_capacity(nx * ny * nz);
    // Bevy's 3-D image layout is x-fastest, then y, then z. CloudDomain uses
    // x-fastest, then z, then y, so reorder explicitly for texture correctness.
    for z in 0..nz {
        for y in 0..ny {
            for x in 0..nx {
                let liquid = domain.cell(x, y, z).map_or(0.0, |cell| cell.liquid_g_kg);
                let coverage_response = 0.08 + cloud_cover.clamp(0.0, 1.0) * 0.92;
                density
                    .push((liquid / 1.2 * coverage_response).clamp(0.0, 1.0).mul_add(255.0, 0.5)
                        as u8);
            }
        }
    }
    density
}

fn spawn_rain_field(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let particles: Vec<RainParticle> = (0..RAIN_PARTICLES)
        .map(|index| {
            let i = index as u32;
            let x =
                (unit_hash(i.wrapping_mul(17).wrapping_add(5)) * 2.0 - 1.0) * RAIN_FIELD_HALF_WIDTH;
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
    commands.insert_resource(RainField { mesh, material, particles });
}

fn local_rain_wind(environment: &vivarium_core::TropicalEnvironment, x: f32, z: f32) -> Vec3 {
    let [wind_x, wind_z] = environment.wind_at(x, z);
    Vec3::new(wind_x, 0.0, wind_z)
}

fn update_rain_field(
    time: Res<Time>,
    environment: Res<EnvironmentState>,
    field: Res<RainField>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let elapsed = time.elapsed_secs_f64() as f32;
    let camera_right = Vec3::X;
    let mut positions = Vec::with_capacity(field.particles.len() * 4);
    let mut visible = 0usize;

    for particle in &field.particles {
        let sample_x = (particle.x / (RAIN_FIELD_HALF_WIDTH * 2.0) + 0.5).clamp(0.0, 1.0);
        let sample_z = (particle.z / (RAIN_FIELD_HALF_DEPTH * 2.0) + 0.5).clamp(0.0, 1.0);
        let local_wind = local_rain_wind(&environment.0, sample_x, sample_z);
        let wind_shear = Vec3::new(local_wind.x * 0.24, 0.0, local_wind.z * 0.24);
        let local_rate = environment.0.rainfall_at(sample_x, sample_z);
        if !rain_particle_visible(local_rate, particle.density) {
            let hidden = [particle.x, RAIN_BOTTOM, particle.z];
            positions.extend_from_slice(&[hidden, hidden, hidden, hidden]);
            continue;
        }

        visible += 1;
        let cycle = (elapsed * (0.72 + particle.density * 0.38) + particle.phase).rem_euclid(1.0);
        let y = RAIN_TOP - cycle * (RAIN_TOP - RAIN_BOTTOM);
        let fall_distance = RAIN_TOP - y;
        let centre = Vec3::new(particle.x, y, particle.z) + wind_shear * fall_distance;
        let direction = (Vec3::new(local_wind.x * 0.30, -1.0, local_wind.z * 0.30)).normalize();
        let end = centre + direction * particle.length;
        let half_width = camera_right * particle.width;
        positions.extend_from_slice(&[
            (centre - half_width).to_array(),
            (centre + half_width).to_array(),
            (end + half_width).to_array(),
            (end - half_width).to_array(),
        ]);
    }

    if let Some(mut mesh) = meshes.get_mut(&field.mesh) {
        mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    }

    let effective_rain_rate =
        environment.0.rain_rate_mm_per_hour.max(environment.0.max_cloud_fallout_rate_mm_per_hour());
    let alpha = rain_visual_alpha(visible, effective_rain_rate);
    if let Some(mut material) = materials.get_mut(&field.material) {
        material.base_color = Color::srgba(0.64, 0.79, 0.94, alpha);
    }
}

fn rain_particle_visible(local_rate_mm_per_hour: f32, density: f32) -> bool {
    local_rate_mm_per_hour >= 0.35 && density <= (local_rate_mm_per_hour / 18.0).clamp(0.0, 1.0)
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
        RAIN_PARTICLES, local_rain_wind, rain_particle_visible, rain_visual_alpha, unit_hash,
    };
    use vivarium_core::TropicalEnvironment;

    #[test]
    fn volume_texture_contains_the_initial_solver_condensate_field() {
        let domain =
            vivarium_core::cloud::CloudDomain::tropical_cumulus([24, 12, 24], [80.0, 100.0, 80.0]);
        let density = super::cloud_density_bytes(&domain, 0.8);
        assert_eq!(density.len(), 24 * 12 * 24);
        assert!(density.iter().any(|sample| *sample > 0));
        assert!(density.contains(&0));
    }

    #[test]
    fn volumetric_density_responds_to_cloud_cover() {
        let domain =
            vivarium_core::cloud::CloudDomain::tropical_cumulus([24, 12, 24], [80.0, 100.0, 80.0]);
        let fair = super::cloud_density_bytes(&domain, 0.12);
        let overcast = super::cloud_density_bytes(&domain, 0.94);
        let fair_total: u64 = fair.iter().map(|sample| u64::from(*sample)).sum();
        let overcast_total: u64 = overcast.iter().map(|sample| u64::from(*sample)).sum();
        assert!(overcast_total > fair_total);
    }

    #[test]
    fn rain_streak_wind_uses_local_coastal_exposure() {
        let mut environment = TropicalEnvironment::new();
        environment.wind_x = 0.8;
        environment.wind_z = 0.1;
        let sheltered = local_rain_wind(&environment, 0.5, 0.5);
        let exposed = local_rain_wind(&environment, 1.0, 0.5);
        assert!(exposed.length() > sheltered.length());
    }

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
