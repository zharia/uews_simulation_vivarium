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
const RAIN_FIELD_MIN_X: f32 = -18.0;
const RAIN_FIELD_MIN_Z: f32 = -22.0;
const RAIN_FIELD_SIZE_X: f32 = 36.0;
const RAIN_FIELD_SIZE_Z: f32 = 20.0;
const CLOUD_BASE_MIN_Y: f32 = 0.6;
const CLOUD_BASE_HEIGHT: f32 = 22.0;
const RAIN_MAX_TOP: f32 = CLOUD_BASE_MIN_Y + CLOUD_BASE_HEIGHT;
const RAIN_BOTTOM: f32 = 0.4;

pub struct WeatherVisualsPlugin;

impl Plugin for WeatherVisualsPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(MaterialPlugin::<CloudVolumeMaterial>::default())
            .add_systems(Startup, (spawn_cloud_volume, spawn_rain_field, spawn_atmospheric_optics))
            .add_systems(
                Update,
                (update_cloud_volume_texture, update_rain_field, update_atmospheric_optics),
            );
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
    #[uniform(6)]
    motion: Vec4,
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

#[derive(Resource)]
struct AtmosphericOpticalFields {
    mist_material: Handle<StandardMaterial>,
    rainbow_material: Handle<StandardMaterial>,
}

fn spawn_atmospheric_optics(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let mist_material = materials.add(StandardMaterial {
        base_color: Color::srgba(0.82, 0.89, 0.94, 0.0),
        unlit: true,
        alpha_mode: AlphaMode::Blend,
        cull_mode: None,
        ..default()
    });
    let rainbow_material = materials.add(StandardMaterial {
        base_color: Color::srgba(1.0, 1.0, 1.0, 0.0),
        unlit: true,
        alpha_mode: AlphaMode::Blend,
        cull_mode: None,
        ..default()
    });
    commands.spawn((
        Mesh3d(meshes.add(mist_haze_mesh())),
        MeshMaterial3d(mist_material.clone()),
        Transform::IDENTITY,
        Name::new("Humidity-driven near-surface mist"),
    ));
    commands.spawn((
        Mesh3d(meshes.add(rainbow_arc_mesh())),
        MeshMaterial3d(rainbow_material.clone()),
        Transform::IDENTITY,
        Name::new("Sunlight and rainfall-conditioned rainbow"),
    ));
    commands.insert_resource(AtmosphericOpticalFields { mist_material, rainbow_material });
}

fn update_atmospheric_optics(
    atmosphere: Res<AtmosphericState>,
    fields: Res<AtmosphericOpticalFields>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    if let Some(mut mist) = materials.get_mut(&fields.mist_material) {
        mist.base_color = Color::srgba(0.82, 0.89, 0.94, atmosphere.effects.mist_density * 0.24);
    }
    if let Some(mut rainbow) = materials.get_mut(&fields.rainbow_material) {
        rainbow.base_color =
            Color::srgba(1.0, 1.0, 1.0, atmosphere.effects.rainbow_strength * 0.52);
    }
}

fn mist_haze_mesh() -> Mesh {
    const RINGS: usize = 12;
    const SEGMENTS: usize = 64;
    const RADIUS: f32 = 15.0;
    let mut positions = vec![[0.0, 0.55, 0.0]];
    let mut colours = vec![[0.88, 0.93, 0.97, 0.30]];
    let mut indices = Vec::with_capacity(RINGS * SEGMENTS * 6);
    for ring in 1..=RINGS {
        let radial = ring as f32 / RINGS as f32;
        let alpha = (1.0 - radial).powi(2) * 0.30;
        for segment in 0..SEGMENTS {
            let angle = segment as f32 / SEGMENTS as f32 * std::f32::consts::TAU;
            positions.push([angle.cos() * RADIUS * radial, 0.55, angle.sin() * RADIUS * radial]);
            colours.push([0.88, 0.93, 0.97, alpha]);
        }
    }
    for segment in 0..SEGMENTS {
        let next = (segment + 1) % SEGMENTS;
        indices.extend_from_slice(&[0, (1 + segment) as u32, (1 + next) as u32]);
    }
    for ring in 1..RINGS {
        let inner = 1 + (ring - 1) * SEGMENTS;
        let outer = 1 + ring * SEGMENTS;
        for segment in 0..SEGMENTS {
            let next = (segment + 1) % SEGMENTS;
            let a = (inner + segment) as u32;
            let b = (inner + next) as u32;
            let c = (outer + segment) as u32;
            let d = (outer + next) as u32;
            indices.extend_from_slice(&[a, c, b, b, c, d]);
        }
    }
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colours);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

fn rainbow_arc_mesh() -> Mesh {
    const SEGMENTS: usize = 96;
    const RADIAL_SEGMENTS: usize = 56;
    const SPECTRUM: [[f32; 3]; 7] = [
        [0.72, 0.25, 0.22],
        [0.86, 0.47, 0.25],
        [0.84, 0.72, 0.35],
        [0.42, 0.70, 0.48],
        [0.34, 0.55, 0.76],
        [0.43, 0.40, 0.68],
        [0.63, 0.39, 0.66],
    ];
    const OUTER_RADIUS: f32 = 8.6;
    const BAND_WIDTH: f32 = 1.05;
    const CENTRE_HEIGHT: f32 = 0.6;
    const DEPTH: f32 = -12.0;
    const MAX_VERTEX_ALPHA: f32 = 0.22;

    let smooth = |value: f32| {
        let t = value.clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    };
    let spectral_colour = |position: f32| {
        let scaled = position.clamp(0.0, 1.0) * (SPECTRUM.len() - 1) as f32;
        let lower = (scaled.floor() as usize).min(SPECTRUM.len() - 2);
        let blend = scaled - lower as f32;
        [
            SPECTRUM[lower][0] * (1.0 - blend) + SPECTRUM[lower + 1][0] * blend,
            SPECTRUM[lower][1] * (1.0 - blend) + SPECTRUM[lower + 1][1] * blend,
            SPECTRUM[lower][2] * (1.0 - blend) + SPECTRUM[lower + 1][2] * blend,
        ]
    };

    let mut positions = Vec::with_capacity(SEGMENTS * RADIAL_SEGMENTS * 4);
    let mut colours = Vec::with_capacity(SEGMENTS * RADIAL_SEGMENTS * 4);
    let mut indices = Vec::with_capacity(SEGMENTS * RADIAL_SEGMENTS * 6);
    for radial in 0..RADIAL_SEGMENTS {
        let t0 = radial as f32 / RADIAL_SEGMENTS as f32;
        let t1 = (radial + 1) as f32 / RADIAL_SEGMENTS as f32;
        for segment in 0..SEGMENTS {
            let u0 = segment as f32 / SEGMENTS as f32;
            let u1 = (segment + 1) as f32 / SEGMENTS as f32;
            let angle0 = u0 * std::f32::consts::PI;
            let angle1 = u1 * std::f32::consts::PI;
            for (angle, radial_position, spectral_position) in [
                (angle0, t0, t0),
                (angle0, t1, t1),
                (angle1, t0, t0),
                (angle1, t1, t1),
            ] {
                let radius = OUTER_RADIUS - radial_position * BAND_WIDTH;
                positions.push([
                    angle.cos() * radius,
                    CENTRE_HEIGHT + angle.sin() * radius,
                    DEPTH,
                ]);
                let edge_fade = smooth(radial_position / 0.16)
                    * smooth((1.0 - radial_position) / 0.16);
                let arc_position = if angle <= angle0 { u0 } else { u1 };
                let arc_fade =
                    smooth(arc_position / 0.10) * smooth((1.0 - arc_position) / 0.10);
                let rgb = spectral_colour(spectral_position);
                let alpha = MAX_VERTEX_ALPHA * edge_fade * arc_fade;
                colours.push([rgb[0], rgb[1], rgb[2], alpha]);
            }
            let base = ((radial * SEGMENTS + segment) * 4) as u32;
            indices.extend_from_slice(&[base, base + 1, base + 2, base + 2, base + 1, base + 3]);
        }
    }
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colours);
    mesh.insert_indices(Indices::U32(indices));
    mesh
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
        // Give the solver field a more cumulus-like observer-scale aspect:
        // modestly tighten its horizontal span and increase vertical relief.
        // The texture remains the authoritative cloud shape; this only changes
        // the volume's world-space presentation.
        bounds_min: Vec4::new(RAIN_FIELD_MIN_X, CLOUD_BASE_MIN_Y, RAIN_FIELD_MIN_Z, 0.0),
        bounds_size: Vec4::new(RAIN_FIELD_SIZE_X, CLOUD_BASE_HEIGHT, RAIN_FIELD_SIZE_Z, 0.0),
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
        motion: Vec4::new(environment.0.wind_x, environment.0.wind_z, 0.0, 0.0),
    });
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(RAIN_FIELD_SIZE_X, CLOUD_BASE_HEIGHT, RAIN_FIELD_SIZE_Z))),
        MeshMaterial3d(material.clone()),
        Transform::from_xyz(
            0.0,
            CLOUD_BASE_MIN_Y + CLOUD_BASE_HEIGHT * 0.5,
            RAIN_FIELD_MIN_Z + RAIN_FIELD_SIZE_Z * 0.5,
        ),
        Name::new("Solver-driven volumetric tropical cloud"),
    ));
    commands.insert_resource(CloudDensityField { image, material });
}

fn update_cloud_volume_texture(
    time: Res<Time>,
    cloud: Res<CloudSimulationState>,
    environment: Res<EnvironmentState>,
    atmosphere: Res<AtmosphericState>,
    field: Res<CloudDensityField>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<CloudVolumeMaterial>>,
) {
    let simulation_changed =
        cloud.is_changed() || environment.is_changed() || atmosphere.is_changed();
    if simulation_changed && let Some(mut image) = images.get_mut(&field.image) {
        image.data = Some(cloud_density_bytes(&cloud.domain, environment.0.cloud_cover));
    }
    if let Some(mut material) = materials.get_mut(&field.material) {
        if simulation_changed {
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
        // The solver updates the condensate texture at its fixed cadence;
        // this per-frame signal animates the resolved cloud billows between
        // solver steps, with advection direction inherited from shared wind.
        material.motion =
            Vec4::new(environment.0.wind_x, environment.0.wind_z, time.elapsed_secs(), 0.0);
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
                    .push((liquid / 4.0 * coverage_response).clamp(0.0, 1.0).mul_add(255.0, 0.5)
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
            let x = RAIN_FIELD_MIN_X
                + unit_hash(i.wrapping_mul(17).wrapping_add(5)) * RAIN_FIELD_SIZE_X;
            let z = RAIN_FIELD_MIN_Z
                + unit_hash(i.wrapping_mul(29).wrapping_add(13)) * RAIN_FIELD_SIZE_Z;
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
        let y = RAIN_BOTTOM + particle.phase * (RAIN_MAX_TOP - RAIN_BOTTOM);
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
    cloud: Res<CloudSimulationState>,
    field: Res<RainField>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let elapsed = time.elapsed_secs_f64() as f32;
    let camera_right = Vec3::X;
    let mut positions = Vec::with_capacity(field.particles.len() * 4);
    let mut visible = 0usize;

    for particle in &field.particles {
        let sample_x = ((particle.x - RAIN_FIELD_MIN_X) / RAIN_FIELD_SIZE_X).clamp(0.0, 1.0);
        let sample_z = ((particle.z - RAIN_FIELD_MIN_Z) / RAIN_FIELD_SIZE_Z).clamp(0.0, 1.0);
        let local_wind = local_rain_wind(&environment.0, sample_x, sample_z);
        let wind_shear = Vec3::new(local_wind.x * 0.24, 0.0, local_wind.z * 0.24);
        let local_rate = environment.0.rainfall_at(sample_x, sample_z);
        let Some(cloud_base_y) = cloud_column_base_y(&cloud.domain, sample_x, sample_z) else {
            let hidden = [particle.x, RAIN_BOTTOM, particle.z];
            positions.extend_from_slice(&[hidden, hidden, hidden, hidden]);
            continue;
        };
        if !rain_particle_visible(local_rate, particle.density) {
            let hidden = [particle.x, RAIN_BOTTOM, particle.z];
            positions.extend_from_slice(&[hidden, hidden, hidden, hidden]);
            continue;
        }

        visible += 1;
        let cycle = (elapsed * (0.72 + particle.density * 0.38) + particle.phase).rem_euclid(1.0);
        let y = cloud_base_y - cycle * (cloud_base_y - RAIN_BOTTOM).max(0.1);
        let fall_distance = cloud_base_y - y;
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

fn cloud_column_base_y(
    domain: &vivarium_core::cloud::CloudDomain,
    sample_x: f32,
    sample_z: f32,
) -> Option<f32> {
    let [nx, ny, nz] = domain.dimensions();
    let x = (sample_x.clamp(0.0, 1.0) * (nx - 1) as f32).round() as usize;
    let z = (sample_z.clamp(0.0, 1.0) * (nz - 1) as f32).round() as usize;
    let lowest_cloud_layer =
        (0..ny).find(|&y| domain.cell(x, y, z).is_some_and(|cell| cell.liquid_g_kg > 0.02));
    // If all cloud water has autoconverted, use the uppermost active fallout
    // layer as the visible source rather than letting drops respawn at the
    // lowest atmospheric cell after they have already descended.
    let source_layer = lowest_cloud_layer.or_else(|| {
        (0..ny).rev().find(|&y| {
            domain.cell(x, y, z).is_some_and(|cell| cell.falling_precipitation_mm > 0.0001)
        })
    });
    source_layer.map(|y| CLOUD_BASE_MIN_Y + y as f32 / (ny - 1) as f32 * CLOUD_BASE_HEIGHT)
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
        CLOUD_BASE_MIN_Y, RAIN_MAX_TOP, RAIN_PARTICLES, cloud_column_base_y, local_rain_wind,
        rain_particle_visible, rain_visual_alpha, unit_hash,
    };
    use vivarium_core::TropicalEnvironment;

    #[test]
    fn volume_texture_contains_the_initial_solver_condensate_field() {
        let domain =
            vivarium_core::cloud::CloudDomain::tropical_cumulus([24, 12, 24], [80.0, 100.0, 80.0]);
        let density = super::cloud_density_bytes(&domain, 0.8);
        assert_eq!(density.len(), 24 * 12 * 24);
        assert!(density.iter().any(|sample| *sample > 40 && *sample < 220));
        assert!(density.contains(&0));
        assert!(
            density.iter().copied().max().unwrap_or_default() < 220,
            "initial condensate must retain headroom for volumetric billow detail"
        );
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
    fn rain_origin_tracks_the_local_cloud_base() {
        let domain =
            vivarium_core::cloud::CloudDomain::tropical_cumulus([24, 12, 24], [80.0, 100.0, 80.0]);
        let base = (0..24)
            .flat_map(|z| (0..24).map(move |x| (x, z)))
            .find_map(|(x, z)| cloud_column_base_y(&domain, x as f32 / 23.0, z as f32 / 23.0));
        assert!(base.is_some_and(|height| (CLOUD_BASE_MIN_Y..=RAIN_MAX_TOP).contains(&height)));
        let clear_column = (0..24).flat_map(|z| (0..24).map(move |x| (x, z))).find(|(x, z)| {
            (0..12).all(|y| {
                let cell = domain.cell(*x, y, *z).unwrap();
                cell.liquid_g_kg <= 0.02 && cell.falling_precipitation_mm <= 0.0001
            })
        });
        if let Some((x, z)) = clear_column {
            assert_eq!(
                cloud_column_base_y(&domain, x as f32 / 23.0, z as f32 / 23.0),
                None,
                "rain must not originate above a clear atmospheric column"
            );
        }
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

    #[test]
    fn mist_and_rainbow_meshes_have_finite_nonempty_geometry() {
        use bevy::mesh::{Mesh, VertexAttributeValues};

        for (mesh, expected_vertices) in
            [(super::mist_haze_mesh(), 769), (super::rainbow_arc_mesh(), 96 * 56 * 4)]
        {
            let Some(VertexAttributeValues::Float32x3(positions)) =
                mesh.attribute(Mesh::ATTRIBUTE_POSITION)
            else {
                panic!("atmospheric mesh must expose float3 positions");
            };
            assert_eq!(positions.len(), expected_vertices);
            assert!(positions.iter().flatten().all(|value| value.is_finite()));
            if positions.len() == 96 * 56 * 4 {
                let min_x = positions.iter().map(|p| p[0]).fold(f32::INFINITY, f32::min);
                let max_x = positions.iter().map(|p| p[0]).fold(f32::NEG_INFINITY, f32::max);
                let max_y = positions.iter().map(|p| p[1]).fold(f32::NEG_INFINITY, f32::max);
                assert!(min_x >= -8.61 && max_x <= 8.61);
                assert!(max_y <= 9.21, "rainbow must remain inside the observer sky frame");
                let Some(VertexAttributeValues::Float32x4(colours)) =
                    mesh.attribute(Mesh::ATTRIBUTE_COLOR)
                else {
                    panic!("rainbow must expose spectral vertex colours");
                };
                assert_eq!(colours.len(), expected_vertices);
                let colours_are_finite_and_bounded = colours
                    .iter()
                    .flatten()
                    .all(|value| value.is_finite() && (0.0..=1.0).contains(value));
                assert!(colours_are_finite_and_bounded);
                let alpha_min = colours.iter().map(|colour| colour[3]).fold(f32::INFINITY, f32::min);
                let alpha_max = colours.iter().map(|colour| colour[3]).fold(0.0_f32, f32::max);
                assert_eq!(alpha_min, 0.0, "rainbow boundaries must feather to transparency");
                assert!(alpha_max <= 0.22 && alpha_max > 0.15);
                assert!(
                    colours[28 * 96 * 4][3] > 0.15,
                    "the centre of the spectral arc should remain softly visible"
                );
                let first = colours[28 * 96 * 4];
                let next = colours[28 * 96 * 4 + 1];
                assert_ne!(&first[..3], &next[..3], "spectrum must blend across radial samples");
            }
        }
    }
}
