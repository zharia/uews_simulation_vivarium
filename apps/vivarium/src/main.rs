//! Vivarium desktop application entry point.

use std::sync::Arc;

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
    render::render_resource::{
        AsBindGroup, Extent3d, TextureDimension, TextureFormat, TextureUsages,
    },
    shader::ShaderRef,
    window::{MonitorSelection, PrimaryWindow, WindowMode},
};
use vivarium_core::{
    AtmosphericEffects, DEFAULT_WORLD_SEED, TropicalEnvironment, WeatherRegime, WorldClock,
    cloud::CloudDomain,
};

mod weather_visuals;
use weather_visuals::WeatherVisualsPlugin;

/// Small forward-rendered material extension for the island's illustrated tonal treatment.
#[derive(Asset, AsBindGroup, Reflect, Debug, Clone, Default)]
struct NaturalTerrainExtension {
    /// Six restrained value groups preserve form without introducing hard posterisation.
    #[uniform(100)]
    tonal_bands: u32,
    #[uniform(100)]
    weather: Vec4,
    /// Direction from the sun towards the scene, used to project cloud shadows.
    #[uniform(100)]
    solar_direction: Vec4,
    #[texture(101)]
    #[sampler(102)]
    cloud_shadow_texture: Handle<Image>,
}

impl MaterialExtension for NaturalTerrainExtension {
    fn fragment_shader() -> ShaderRef {
        "shaders/natural_terrain.wesl".into()
    }

    // The custom shader deliberately applies its tonal treatment after forward PBR
    // lighting. Disable the prepass path so it cannot silently bypass that treatment.
    fn enable_prepass() -> bool {
        false
    }
}

/// Low-cost animated coastal water treatment. Time is the only changing uniform;
/// broad wave bands are evaluated per fragment on the GPU.
#[derive(Asset, AsBindGroup, Reflect, Debug, Clone, Default)]
struct ShallowWaterExtension {
    #[uniform(100)]
    wave_phases: Vec2,
    /// Wind vector, cloud fraction and normalised rainfall intensity.
    #[uniform(100)]
    wind_weather: Vec4,
    /// Shared 256-minute phase for deterministic local gust modulation.
    #[uniform(100)]
    wind_phase: f32,
}

impl MaterialExtension for ShallowWaterExtension {
    fn fragment_shader() -> ShaderRef {
        "shaders/shallow_water.wesl".into()
    }

    fn enable_prepass() -> bool {
        false
    }
}

/// Fixed observer position for the first island composition.
///
/// This is intentionally not user-controllable: Vivarium is an ambient world,
/// not a game or scene editor. The values establish a calm elevated view over
/// the initial scene origin and can be art-directed as the scene develops.
const OBSERVER_CAMERA_POSITION: Vec3 = Vec3::new(0.0, 13.0, 24.0);
/// Initial composition centre; the island and shoreline are laid out around it.
const OBSERVER_CAMERA_TARGET: Vec3 = Vec3::new(0.0, 1.0, 0.0);

/// Shared world transform for a compact offshore island, not a continent-scale landmass.
/// The 11 × 8 m footprint leaves the observer composition dominated by surrounding ocean.
const ISLAND_SHORE_SCALE: Vec3 = Vec3::new(5.5, 1.0, 4.0);
const ISLAND_SHORE_POSITION: Vec3 = Vec3::new(0.0, -0.59, 0.0);
const INTERIOR_FRACTION: f32 = 0.76;
const ROOTCAUSE_HEIGHTFIELD_SIZE: usize = 129;
const ROOTCAUSE_HEIGHTFIELD_R16: &[u8] =
    include_bytes!("../../../assets/generated/rootcause/m1/island_height.r16");
#[cfg(test)]
const ROOTCAUSE_SOURCE_METADATA: &str =
    include_str!("../../../assets/generated/rootcause/m1/island_source.json");
const OCEAN_LEVEL: f32 = -1.12;
const OCEAN_EXTENT: f32 = 240.0;
/// Direction in which sunlight travels through the scene (local -Z).
const DAYLIGHT_DIRECTION: Vec3 = Vec3::new(-0.32, -0.88, -0.35);
const SKY_FILL_ILLUMINANCE: f32 = 1_400.0;
/// One fixed runtime second advances one logical world minute.
const WORLD_TIME_SCALE: u32 = 60;

/// Engine-independent authoritative time and seeded environmental random stream.
#[derive(Resource)]
struct WorldClockState(WorldClock);

/// Holds deterministic weather capture presets steady while screenshots are taken.
#[derive(Resource, Default)]
struct WeatherCapturePreset(bool);

/// Enables structured natural-weather observations during the ordinary smoke run.
#[derive(Resource)]
struct WeatherObservationMode(bool);

/// Opt-in, deterministic real-device check for delayed one-shot thunder playback.
#[derive(Resource)]
struct ThunderAudioTestMode(bool);

/// Opt-in production-seed, accelerated full-day Bevy application verification.
#[derive(Resource)]
struct IntegratedWeatherSequenceMode(bool);

/// Authoritative atmospheric and hydrological state, advanced alongside world time.
#[derive(Resource)]
pub(crate) struct EnvironmentState(pub(crate) TropicalEnvironment);

/// Deterministic lightning and atmospheric optical effects, advanced in world seconds.
#[derive(Resource)]
pub(crate) struct AtmosphericState {
    pub(crate) effects: AtmosphericEffects,
    advanced_seconds: u64,
    last_logged_strike_count: u64,
    last_logged_thunder_count: u64,
}

/// Procedurally synthesised thunder source and edge-trigger state.
#[derive(Resource)]
struct ThunderAudioState {
    source: Handle<AudioSource>,
    was_audible: bool,
}

/// Bevy-owned atmospheric cloud field, advanced in deterministic ten-second steps.
#[derive(Resource)]
struct CloudSimulationState {
    domain: CloudDomain,
    advanced_minutes: u64,
}

#[derive(Resource)]
struct CloudShadowField {
    image: Handle<Image>,
}

impl Default for CloudSimulationState {
    fn default() -> Self {
        Self {
            domain: CloudDomain::tropical_cumulus([24, 12, 24], [80.0, 100.0, 80.0]),
            advanced_minutes: 0,
        }
    }
}

/// Convert vertically integrated condensate into a softened 2-D terrain shadow field.
fn cloud_shadow_bytes(domain: &CloudDomain) -> Vec<u8> {
    let [nx, ny, nz] = domain.dimensions();
    let mut columns = vec![0.0_f32; nx * nz];
    for z in 0..nz {
        for x in 0..nx {
            for y in 0..ny {
                columns[z * nx + x] += domain.cell(x, y, z).map_or(0.0, |cell| cell.liquid_g_kg);
            }
        }
    }

    // A separable 3×3 tent filter softens cell boundaries before projection.
    let mut shadows = Vec::with_capacity(nx * nz);
    for z in 0..nz {
        for x in 0..nx {
            let mut weighted = 0.0_f32;
            let mut weight_sum = 0.0_f32;
            for dz in -1_i32..=1 {
                for dx in -1_i32..=1 {
                    let sample_x = (x as i32 + dx).clamp(0, nx as i32 - 1) as usize;
                    let sample_z = (z as i32 + dz).clamp(0, nz as i32 - 1) as usize;
                    let weight =
                        (if dx == 0 { 2.0 } else { 1.0 }) * (if dz == 0 { 2.0 } else { 1.0 });
                    weighted += columns[sample_z * nx + sample_x] * weight;
                    weight_sum += weight;
                }
            }
            let optical_depth = (weighted / weight_sum / 3.0).clamp(0.0, 1.0);
            let softened = optical_depth * optical_depth * (3.0 - 2.0 * optical_depth);
            shadows.push((softened * 255.0 + 0.5) as u8);
        }
    }
    shadows
}

/// Advance the 3-D cloud field six ten-second steps for each completed world minute.
fn advance_cloud_simulation(
    mut environment: ResMut<EnvironmentState>,
    mut cloud: ResMut<CloudSimulationState>,
) {
    while cloud.advanced_minutes < environment.0.elapsed_minutes() {
        for _ in 0..6 {
            cloud.domain.step_with_wind_field(10.0, |x, z| {
                let [wind_x, wind_z] = environment.0.wind_at(x, z);
                [wind_x * 4.0, 0.0, wind_z * 4.0]
            });
        }

        // Average the 24×24 cloud-domain surface fallout into the 4×4
        // hydrology grid, preserving the area-mean rainfall in each tile.
        let [nx, _, nz] = cloud.domain.dimensions();
        let column_rainfall = cloud.domain.take_surface_precipitation_mm();
        let mut rainfall = [0.0_f32; 16];
        let mut counts = [0_u32; 16];
        for z in 0..nz {
            for x in 0..nx {
                let target_x = x * 4 / nx;
                let target_z = z * 4 / nz;
                let target = target_z * 4 + target_x;
                rainfall[target] += column_rainfall[z * nx + x];
                counts[target] += 1;
            }
        }
        for index in 0..16 {
            if counts[index] > 0 {
                rainfall[index] /= counts[index] as f32;
            }
        }
        environment.0.apply_cloud_fallout_mm(rainfall);
        cloud.advanced_minutes += 1;
    }
}

fn main() {
    App::new()
        .add_plugins(
            DefaultPlugins
                .set(AssetPlugin { file_path: "../../assets".to_string(), ..default() })
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "Vivarium — Life, unfolding.".into(),
                        resolution: (1280, 720).into(),
                        resizable: true,
                        ..default()
                    }),
                    ..default()
                }),
        )
        .add_plugins((
            MaterialPlugin::<ExtendedMaterial<StandardMaterial, NaturalTerrainExtension>>::default(
            ),
            MaterialPlugin::<ExtendedMaterial<StandardMaterial, ShallowWaterExtension>>::default(),
            WeatherVisualsPlugin,
        ))
        .insert_resource(WorldClockState(WorldClock::new(DEFAULT_WORLD_SEED)))
        .insert_resource(WeatherCapturePreset::default())
        .insert_resource(WeatherObservationMode(
            std::env::var_os("VIVARIUM_WEATHER_OBSERVATION").is_some(),
        ))
        .insert_resource(ThunderAudioTestMode(
            std::env::var_os("VIVARIUM_THUNDER_AUDIO_TEST").is_some(),
        ))
        .insert_resource(IntegratedWeatherSequenceMode(
            std::env::var_os("VIVARIUM_INTEGRATED_WEATHER_SEQUENCE").is_some(),
        ))
        .insert_resource(EnvironmentState(TropicalEnvironment::new()))
        .insert_resource(AtmosphericState {
            effects: AtmosphericEffects::default(),
            advanced_seconds: 0,
            last_logged_strike_count: 0,
            last_logged_thunder_count: 0,
        })
        .insert_resource(CloudSimulationState::default())
        .insert_resource(ClearColor(Color::srgb(0.62, 0.79, 0.88)))
        // Broad cool skylight fills terrain facets turned away from the sun;
        // direct daylight still establishes the scene's primary direction.
        .insert_resource(GlobalAmbientLight {
            color: Color::srgb(0.58, 0.72, 0.86),
            brightness: SKY_FILL_ILLUMINANCE,
            ..default()
        })
        .add_systems(
            Startup,
            (
                spawn_observer_camera,
                spawn_island_landform,
                spawn_ocean,
                spawn_atmosphere,
                spawn_daylight,
                announce_startup,
                apply_weather_capture_preset,
                spawn_thunder_audio,
                arm_thunder_audio_test,
            ),
        )
        .add_systems(
            Update,
            (
                toggle_fullscreen,
                animate_shallow_water,
                update_weather_lighting,
                play_delayed_thunder,
            ),
        )
        .add_systems(
            FixedUpdate,
            (advance_world_clock, advance_cloud_simulation, advance_atmospheric_effects).chain(),
        )
        .run();
}

/// Apply deterministic atmospheric conditions for automated renderer evidence.
/// This is deliberately opt-in; ordinary launches retain naturally evolving weather.
fn apply_weather_capture_preset(
    mut environment: ResMut<EnvironmentState>,
    mut capture: ResMut<WeatherCapturePreset>,
    observation: Res<WeatherObservationMode>,
) {
    if let Ok(preset) = std::env::var("VIVARIUM_WEATHER_CAPTURE_PRESET") {
        let weather = &mut environment.0;
        match preset.as_str() {
            "fair" => {
                weather.regime = WeatherRegime::Fair;
                weather.cloud_cover = 0.12;
                weather.rain_rate_mm_per_hour = 0.0;
                weather.shower_x = 0.5;
                weather.shower_z = 0.5;
            }
            "overcast" => {
                weather.regime = WeatherRegime::Unsettled;
                weather.cloud_cover = 0.94;
                weather.rain_rate_mm_per_hour = 0.0;
                weather.shower_x = 0.5;
                weather.shower_z = 0.5;
            }
            "rain" => {
                weather.regime = WeatherRegime::Wet;
                weather.cloud_cover = 0.88;
                weather.rain_rate_mm_per_hour = 12.0;
                weather.shower_x = 0.5;
                weather.shower_z = 0.5;
            }
            "storm" => {
                weather.regime = WeatherRegime::Wet;
                weather.cloud_cover = 1.0;
                weather.rain_rate_mm_per_hour = 30.0;
                weather.shower_x = 0.5;
                weather.shower_z = 0.5;
                weather.wind_x = 0.95;
                weather.wind_z = 0.55;
            }
            other => {
                error!("Unknown VIVARIUM_WEATHER_CAPTURE_PRESET={other:?}");
            }
        }
        capture.0 = true;
        info!(
            "WEATHER_CAPTURE_PRESET preset={} regime={:?} cloud_cover={:.2} rain_mm_per_hour={:.1} wind=({:.2},{:.2})",
            preset,
            weather.regime,
            weather.cloud_cover,
            weather.rain_rate_mm_per_hour,
            weather.wind_x,
            weather.wind_z
        );
    }

    if observation.0 {
        log_weather_observation(0, &environment.0);
    }
}

/// Bound the integrated evidence run to one complete logical day.
///
/// The accelerated Bevy clock can advance beyond midnight before the host
/// process observes the completion marker. Keep the authoritative weather
/// trace at exactly minutes 0..=1440 while leaving ordinary runs unbounded.
fn completed_weather_minutes(elapsed_seconds: u64, integrated_sequence: bool) -> u64 {
    let elapsed_minutes = elapsed_seconds / 60;
    if integrated_sequence { elapsed_minutes.min(1_440) } else { elapsed_minutes }
}

fn log_weather_observation(minute: u64, weather: &TropicalEnvironment) {
    info!(
        "WEATHER_OBSERVATION minute={} regime={:?} temp_c={:.3} humidity={:.4} cloud={:.4} rain_mm_per_hour={:.3} wind_x={:.4} wind_z={:.4}",
        minute,
        weather.regime,
        weather.air_temperature_c,
        weather.humidity,
        weather.cloud_cover,
        weather.rain_rate_mm_per_hour,
        weather.wind_x,
        weather.wind_z
    );
}

/// Advance authoritative world time from Bevy's fixed schedule, never render deltas.
fn advance_world_clock(
    fixed_time: Res<Time<Fixed>>,
    mut world: ResMut<WorldClockState>,
    mut environment: ResMut<EnvironmentState>,
    capture: Res<WeatherCapturePreset>,
    observation: Res<WeatherObservationMode>,
    thunder_test: Res<ThunderAudioTestMode>,
    integrated_sequence: Res<IntegratedWeatherSequenceMode>,
) {
    let time_scale = if integrated_sequence.0 { 600 } else { world_time_scale(thunder_test.0) };
    world.0.advance_fixed_step(fixed_time.delta(), time_scale);

    // Deterministic screenshot presets must remain stable for the complete
    // capture/telemetry window. Ordinary launches retain natural evolution.
    if capture.0 {
        return;
    }

    // The environment evolves in logical minutes, not render frames or fixed
    // ticks. Catch-up is explicit, so altered fixed rates do not alter weather.
    let completed_minutes =
        completed_weather_minutes(world.0.elapsed_seconds(), integrated_sequence.0);
    if integrated_sequence.0 && environment.0.elapsed_minutes() == 0 && completed_minutes > 0 {
        log_weather_observation(0, &environment.0);
    }
    while environment.0.elapsed_minutes() < completed_minutes {
        let next_minute = environment.0.elapsed_minutes().saturating_add(1);
        let solar_fraction = solar_fraction_at_minute(next_minute);
        environment.0.advance_minute(&mut world.0, solar_fraction);
        if integrated_sequence.0 || (observation.0 && next_minute % 10 == 0) {
            log_weather_observation(next_minute, &environment.0);
        }
        if integrated_sequence.0 && next_minute == 1_440 {
            info!(
                "INTEGRATED_WEATHER_SEQUENCE complete: 1440 natural world minutes; production seed; no weather presets."
            );
        }
    }
}

/// Build a short, deterministic, low-frequency thunder roll as a PCM WAV source.
fn thunder_wav_bytes() -> Vec<u8> {
    const SAMPLE_RATE: u32 = 22_050;
    const SECONDS: u32 = 4;
    let sample_count = SAMPLE_RATE * SECONDS;
    let data_bytes = sample_count * 2;
    let mut wav = Vec::with_capacity(44 + data_bytes as usize);
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&(36 + data_bytes).to_le_bytes());
    wav.extend_from_slice(b"WAVEfmt ");
    wav.extend_from_slice(&16_u32.to_le_bytes());
    wav.extend_from_slice(&1_u16.to_le_bytes());
    wav.extend_from_slice(&1_u16.to_le_bytes());
    wav.extend_from_slice(&SAMPLE_RATE.to_le_bytes());
    wav.extend_from_slice(&(SAMPLE_RATE * 2).to_le_bytes());
    wav.extend_from_slice(&2_u16.to_le_bytes());
    wav.extend_from_slice(&16_u16.to_le_bytes());
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&data_bytes.to_le_bytes());

    let mut random = 0x5448_554E_u32;
    let mut low_frequency_noise = 0.0_f32;
    for index in 0..sample_count {
        let time = index as f32 / SAMPLE_RATE as f32;
        random ^= random << 13;
        random ^= random >> 17;
        random ^= random << 5;
        let noise = (random as f32 / u32::MAX as f32) * 2.0 - 1.0;
        low_frequency_noise += (noise - low_frequency_noise) * 0.012;
        let decay = (-time * 1.18).exp();
        let rolling = (time * 2.0 * std::f32::consts::PI * 2.1).sin().mul_add(0.18, 0.72);
        let crack = if time < 0.09 { noise * (-time * 34.0).exp() * 0.62 } else { 0.0 };
        let sub_bass = (time * 2.0 * std::f32::consts::PI * 38.0).sin() * decay * 0.18;
        let sample =
            (low_frequency_noise * decay * rolling * 0.92 + crack + sub_bass).clamp(-0.98, 0.98);
        let pcm = (sample * i16::MAX as f32) as i16;
        wav.extend_from_slice(&pcm.to_le_bytes());
    }
    wav
}

/// Register the synthesised source once; no external sound asset or licence is required.
fn spawn_thunder_audio(mut commands: Commands, mut audio_assets: ResMut<Assets<AudioSource>>) {
    let source = audio_assets.add(AudioSource { bytes: Arc::from(thunder_wav_bytes()) });
    commands.insert_resource(ThunderAudioState { source, was_audible: false });
}

/// A fixed 2.5 km strike makes the real-device audio check reproducible.
const THUNDER_AUDIO_TEST_DISTANCE_M: f32 = 2_500.0;

/// Seed one visible strike and its physically derived thunder travel interval.
fn thunder_audio_test_effects() -> AtmosphericEffects {
    AtmosphericEffects {
        flash_remaining_s: 0.16,
        thunder_delay_s: THUNDER_AUDIO_TEST_DISTANCE_M / 343.0,
        strike_position: [1.0, 0.5],
        flash_intensity: 1.0,
        strike_count: 1,
        ..default()
    }
}

/// Keep the test delay audible in wall time: one logical second per real second.
fn world_time_scale(thunder_test: bool) -> u32 {
    if thunder_test { 1 } else { WORLD_TIME_SCALE }
}

/// Opt-in startup event; ordinary launches remain fully natural and unchanged.
fn arm_thunder_audio_test(
    mut atmosphere: ResMut<AtmosphericState>,
    test_mode: Res<ThunderAudioTestMode>,
) {
    if !test_mode.0 {
        return;
    }
    atmosphere.effects = thunder_audio_test_effects();
    info!(
        "THUNDER_AUDIO_TEST armed: lightning flash now; one-shot thunder expected after {:.2} seconds (2.5 km at 343 m/s).",
        THUNDER_AUDIO_TEST_DISTANCE_M / 343.0
    );
}

/// Detect only the transition into the audible phase, preventing per-frame retriggers.
fn thunder_audio_trigger(audible: bool, was_audible: bool) -> bool {
    audible && !was_audible
}

/// Play once when the authoritative delayed-thunder lifecycle enters its audible phase.
fn play_delayed_thunder(
    atmosphere: Res<AtmosphericState>,
    mut state: ResMut<ThunderAudioState>,
    mut commands: Commands,
    test_mode: Res<ThunderAudioTestMode>,
    world: Res<WorldClockState>,
) {
    let audible = atmosphere.effects.thunder_audible();
    if thunder_audio_trigger(audible, state.was_audible) {
        if test_mode.0 {
            info!(
                "THUNDER_AUDIO_TEST playback started at logical_second={} (one-shot interval).",
                world.0.elapsed_seconds()
            );
        }
        commands.spawn((AudioPlayer::new(state.source.clone()), PlaybackSettings::DESPAWN));
    }
    state.was_audible = audible;
}

/// Advance deterministic lightning, delayed thunder and optical weather effects
/// from the authoritative logical world clock rather than render-frame time.
fn advance_atmospheric_effects(
    mut world: ResMut<WorldClockState>,
    environment: Res<EnvironmentState>,
    mut atmosphere: ResMut<AtmosphericState>,
    integrated_sequence: Res<IntegratedWeatherSequenceMode>,
) {
    let completed_seconds = if integrated_sequence.0 {
        world.0.elapsed_seconds().min(86_400)
    } else {
        world.0.elapsed_seconds()
    };
    while atmosphere.advanced_seconds < completed_seconds {
        let next_second = atmosphere.advanced_seconds.saturating_add(1);
        let solar = solar_fraction_at_minute(next_second / 60);
        atmosphere.effects.advance_second(&environment.0, &mut world.0, solar, [0.5, 0.5]);
        atmosphere.advanced_seconds = next_second;
        if integrated_sequence.0
            && atmosphere.effects.strike_count > atmosphere.last_logged_strike_count
        {
            atmosphere.last_logged_strike_count = atmosphere.effects.strike_count;
            info!(
                "WEATHER_LIGHTNING logical_second={} minute={} strike_count={} flash_intensity={:.3} thunder_delay_s={:.3}",
                next_second,
                next_second / 60,
                atmosphere.effects.strike_count,
                atmosphere.effects.flash_intensity,
                atmosphere.effects.thunder_delay_s
            );
        }
        if integrated_sequence.0
            && atmosphere.effects.thunder_audible()
            && atmosphere.effects.strike_count > atmosphere.last_logged_thunder_count
        {
            atmosphere.last_logged_thunder_count = atmosphere.effects.strike_count;
            info!(
                "WEATHER_THUNDER logical_second={} strike_count={} thunder_remaining_s={:.3}",
                next_second,
                atmosphere.effects.strike_count,
                atmosphere.effects.thunder_remaining_s
            );
        }
    }
}

/// Solar phase at the end of a logical world minute, independent of catch-up size.
fn solar_fraction_at_minute(minute: u64) -> f32 {
    ((minute % 1_440 + 720) % 1_440) as f32 / 1_440.0
}

/// Install the single fixed observer camera used by the ambient presentation.
fn spawn_observer_camera(mut commands: Commands) {
    commands.spawn((
        Camera3d::default(),
        Transform::from_translation(OBSERVER_CAMERA_POSITION)
            .looking_at(OBSERVER_CAMERA_TARGET, Vec3::Y),
        AtmosphereSettings::default(),
        AtmosphereEnvironmentMapLight::default(),
        // Fixed photographic exposure keeps the first composition repeatable.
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
    mut images: ResMut<Assets<Image>>,
    cloud: Res<CloudSimulationState>,
    environment: Res<EnvironmentState>,
) {
    // One continuous heightfield is essential here. The former implementation
    // laid a second green mesh over the sandy mesh; negative relief intersected
    // the underlying surface and produced the large, hard-edged colour islands
    // visible in the M1 captures. A single mesh owns both landform and material
    // boundaries, so no surface can occlude another.
    let island_mesh = meshes.add(build_coastal_surface(1.0, 1.0));
    let [shadow_width, _, shadow_height] = cloud.domain.dimensions();
    let shadow_bytes = cloud_shadow_bytes(&cloud.domain);
    let mut shadow_image = Image::new_fill(
        Extent3d {
            width: shadow_width as u32,
            height: shadow_height as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        &shadow_bytes,
        TextureFormat::R8Unorm,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );
    shadow_image.texture_descriptor.usage |= TextureUsages::COPY_DST;
    let shadow_image = images.add(shadow_image);
    let solar_fraction = solar_fraction_at_minute(environment.0.elapsed_minutes());
    let sun_direction = solar_direction(solar_fraction);

    let island_material = materials.add(ExtendedMaterial {
        base: StandardMaterial {
            base_color: Color::WHITE,
            perceptual_roughness: 0.92,
            unlit: false,
            ..default()
        },
        extension: NaturalTerrainExtension {
            tonal_bands: 6,
            weather: Vec4::ZERO,
            solar_direction: sun_direction.extend(0.0),
            cloud_shadow_texture: shadow_image.clone(),
        },
    });
    commands.insert_resource(CloudShadowField { image: shadow_image });
    commands.spawn((
        Mesh3d(island_mesh),
        MeshMaterial3d(island_material),
        Transform::from_translation(ISLAND_SHORE_POSITION).with_scale(ISLAND_SHORE_SCALE),
        Name::new("Island — continuous sculpted landform and coastal shelf"),
    ));
}

/// Construct a radial terrain surface with an irregular coastline and broad
/// inland relief. Extent controls radial coverage; vegetated adds the low-
/// frequency upland shape while preserving beach elevation at its edge.
fn build_coastal_surface(extent: f32, vegetated: f32) -> Mesh {
    const ANGULAR_SEGMENTS: usize = 256;
    const RADIAL_SEGMENTS: usize = 64;

    let mut positions = Vec::with_capacity(1 + ANGULAR_SEGMENTS * RADIAL_SEGMENTS);
    let mut uvs = Vec::with_capacity(positions.capacity());
    let mut colours = Vec::with_capacity(positions.capacity());
    let centre_height = coastal_height(0.0) + vegetated * rootcause_upland_relief(0.0, 0.0, 0.0);
    positions.push([0.0, centre_height, 0.0]);
    uvs.push([0.5, 0.5]);
    colours.push(terrain_vertex_colour(0.0, 0.0, centre_height));

    for ring in 1..=RADIAL_SEGMENTS {
        let radial = ring as f32 / RADIAL_SEGMENTS as f32;
        for segment in 0..ANGULAR_SEGMENTS {
            let angle = segment as f32 / ANGULAR_SEGMENTS as f32 * std::f32::consts::TAU;
            let coast = island_radius(angle, 0.0, 0.0);
            // The coastal outline is shared by the entire heightfield; the
            // interior relief fades to zero before the beach material transition.
            let radius = radial * extent * coast;
            let x = angle.cos() * radius;
            let z = angle.sin() * radius;
            // Elevation follows the normalised ring, not the irregular
            // horizontal radius. This keeps every shoreline vertex on one
            // waterline while preserving the asymmetric coastline in X/Z.
            let normalised_interior = (radial * extent / INTERIOR_FRACTION).clamp(0.0, 1.0);
            let relief = if radial * extent < INTERIOR_FRACTION {
                rootcause_upland_relief(normalised_interior, radius, angle)
            } else {
                0.0
            };
            let y = coastal_height(radial * extent) + vegetated * relief;
            positions.push([x, y, z]);
            uvs.push([0.5 + x * 0.5, 0.5 + z * 0.5]);
            colours.push(terrain_vertex_colour(radial * extent, angle, y));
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
    let normals = terrain_normals(&positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colours);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

/// Build stable upward-facing normals directly from the heightfield grid.
///
/// Bevy's indexed smooth-normal accumulation produced zero-length normals on
/// much of the innermost rings for this polar mesh. Central differences along
/// the angular and radial axes avoid cancellation at the centre fan and retain
/// the actual broad relief without relying on face-area accumulation.
fn terrain_normals(positions: &[[f32; 3]]) -> Vec<[f32; 3]> {
    const ANGULAR_SEGMENTS: usize = 256;
    const RADIAL_SEGMENTS: usize = 64;

    let position = |ring: usize, segment: usize| -> Vec3 {
        if ring == 0 {
            Vec3::from_array(positions[0])
        } else {
            let index = 1 + (ring - 1) * ANGULAR_SEGMENTS + segment % ANGULAR_SEGMENTS;
            Vec3::from_array(positions[index])
        }
    };

    let mut normals = Vec::with_capacity(positions.len());
    normals.push(Vec3::Y.to_array());
    for ring in 1..=RADIAL_SEGMENTS {
        for segment in 0..ANGULAR_SEGMENTS {
            let previous = position(ring, (segment + ANGULAR_SEGMENTS - 1) % ANGULAR_SEGMENTS);
            let next = position(ring, (segment + 1) % ANGULAR_SEGMENTS);
            let inner = position(ring - 1, segment);
            let outer = if ring < RADIAL_SEGMENTS {
                position(ring + 1, segment)
            } else {
                position(ring, segment) + (position(ring, segment) - inner)
            };
            let angular_tangent = next - previous;
            let radial_tangent = outer - inner;
            let normal = angular_tangent.cross(radial_tangent).normalize_or_zero();
            normals.push(if normal.y >= 0.0 { normal.to_array() } else { (-normal).to_array() });
        }
    }
    normals
}

/// Normalised elevation profile: a low coastal shelf rises continuously toward
/// the centre, with asymmetric ridges and shallow valleys on vegetated land.
fn coastal_height(normalised_radius: f32) -> f32 {
    let radius = normalised_radius.clamp(0.0, 1.0);
    let interior_edge = INTERIOR_FRACTION;

    if radius >= interior_edge {
        // The outer 24% is a continuous beach ramp from the dry upland edge
        // to the ocean waterline.
        let beach = ((1.0 - radius) / (1.0 - interior_edge)).clamp(0.0, 1.0);
        let eased = beach * beach * (3.0 - 2.0 * beach);
        -0.53 + 0.565 * eased
    } else {
        // Keep the upland datum level: the authored ridge and drainage field,
        // not a hidden radial dome, must define the interior landform.
        0.035
    }
}

/// Smoothly blend authored upland and beach palettes on the same continuous mesh.
/// Vertex colours are emitted in linear space, as required by the PBR material path.
fn terrain_vertex_colour(radial: f32, angle: f32, height: f32) -> [f32; 4] {
    let broad = (1.35 * radial * angle.cos() + 0.72 * radial * angle.sin()).sin();
    let cross = (2.1 * radial * (angle - 0.8).cos()).cos();
    let fine = (3.0 * radial * (angle + 1.1).sin()).sin();
    let variation = (1.0 + 0.055 * broad + 0.03 * cross + 0.012 * fine).clamp(0.90, 1.08);

    // The transition sits just inside the coastal shelf. Both palettes share
    // the same vertices and normals; there is no inset overlay to z-fight or
    // expose the lower surface through negative relief.
    let blend = ((radial - 0.715) / 0.075).clamp(0.0, 1.0);
    let blend = blend * blend * (3.0 - 2.0 * blend);
    let elevation = ((height - 0.05) / 0.55).clamp(0.0, 1.0);
    let upland =
        [0.07_f32 + 0.16 * elevation, 0.23_f32 + 0.26 * elevation, 0.13_f32 + 0.17 * elevation];
    let beach = [0.79_f32, 0.67_f32, 0.46_f32];
    let mut colour = [0.0; 4];
    for channel in 0..3 {
        let srgb = (upland[channel] * (1.0 - blend) + beach[channel] * blend) * variation;
        colour[channel] =
            if srgb <= 0.04045 { srgb / 12.92 } else { ((srgb + 0.055) / 1.055).powf(2.4) };
    }
    colour[3] = 1.0;
    colour
}

/// Bilinearly sample the pinned RootCause CLI's normalized 129×129 R16 heightfield.
/// The source bytes are little-endian uint16 values; the island adapter maps them
/// into its own local relief envelope and coastline without running terrain generation.
fn rootcause_heightfield_sample(u: f32, v: f32) -> f32 {
    let maximum = (ROOTCAUSE_HEIGHTFIELD_SIZE - 1) as f32;
    let x = u.clamp(0.0, 1.0) * maximum;
    let y = v.clamp(0.0, 1.0) * maximum;
    let x0 = x.floor() as usize;
    let y0 = y.floor() as usize;
    let x1 = (x0 + 1).min(ROOTCAUSE_HEIGHTFIELD_SIZE - 1);
    let y1 = (y0 + 1).min(ROOTCAUSE_HEIGHTFIELD_SIZE - 1);
    let tx = x - x0 as f32;
    let ty = y - y0 as f32;

    let sample = |sx: usize, sy: usize| {
        let offset = (sy * ROOTCAUSE_HEIGHTFIELD_SIZE + sx) * 2;
        u16::from_le_bytes([
            ROOTCAUSE_HEIGHTFIELD_R16[offset],
            ROOTCAUSE_HEIGHTFIELD_R16[offset + 1],
        ]) as f32
            / u16::MAX as f32
    };

    let top = sample(x0, y0) * (1.0 - tx) + sample(x1, y0) * tx;
    let bottom = sample(x0, y1) * (1.0 - tx) + sample(x1, y1) * tx;
    top * (1.0 - ty) + bottom * ty
}

/// Adapt RootCause's tropical-moist biome heightfield to the island's local relief.
/// The radial fade is Vivarium's coastline constraint, not a second terrain generator.
fn rootcause_upland_relief(radial: f32, radius: f32, angle: f32) -> f32 {
    let x = (radius * angle.cos() / INTERIOR_FRACTION).clamp(-1.0, 1.0);
    let z = (radius * angle.sin() / INTERIOR_FRACTION).clamp(-1.0, 1.0);
    let normalised = rootcause_heightfield_sample((x + 1.0) * 0.5, (z + 1.0) * 0.5);

    // Re-map the source biome's broad elevation range into Vivarium's shallow
    // island relief. The 0.75 gain preserves broad summit/saddle separation while
    // keeping transformed world-space normals above the validated 0.55 floor.
    let relief = (normalised - 0.22) * 0.75;
    let taper = ((radial.clamp(0.0, 1.0) - 0.55) / 0.45).clamp(0.0, 1.0);
    let taper = taper * taper * (3.0 - 2.0 * taper);
    relief * (1.0 - taper)
}

/// Deterministic asymmetric radial profile: broad headlands and embayments
/// dominate, while weaker harmonics prevent a repeated scallop.
fn island_radius(angle: f32, latitude: f32, layer: f32) -> f32 {
    let coastal_band = (1.0 - latitude.abs()).clamp(0.0, 1.0).powf(0.7);
    let broad = 0.16 * (2.0 * angle + 0.42).sin()
        + 0.08 * (3.0 * angle - 1.1).sin()
        + 0.045 * (5.0 * angle + 0.8).cos();
    let detail = 0.025 * (9.0 * angle - 0.3).sin() + 0.012 * (13.0 * angle + 0.65).cos();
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
    mut shallow_water_materials: ResMut<
        Assets<ExtendedMaterial<StandardMaterial, ShallowWaterExtension>>,
    >,
) {
    let ocean_mesh = meshes.add(Plane3d::default().mesh().size(OCEAN_EXTENT, OCEAN_EXTENT));
    let ocean_material = shallow_water_materials.add(ExtendedMaterial {
        base: StandardMaterial {
            base_color: Color::srgb(0.035, 0.27, 0.34),
            perceptual_roughness: 0.32,
            metallic: 0.08,
            ..default()
        },
        extension: ShallowWaterExtension::default(),
    });
    commands.spawn((
        Mesh3d(ocean_mesh),
        MeshMaterial3d(ocean_material),
        Transform::from_xyz(0.0, OCEAN_LEVEL, 0.0),
        Name::new("Open tropical ocean"),
    ));

    // A shallow, colour-graded shelf gives the coast a submerged transition
    // instead of making the beach meet the deep-ocean plane at one hard edge.
    let shelf_mesh = meshes.add(build_shallow_shelf());
    let shelf_material = shallow_water_materials.add(ExtendedMaterial {
        base: StandardMaterial {
            // The ocean plane remains visible through the shallow shelf, allowing
            // the underlying water colour to contribute to the coastal transition.
            base_color: Color::WHITE,
            alpha_mode: AlphaMode::Blend,
            perceptual_roughness: 0.32,
            metallic: 0.08,
            ..default()
        },
        extension: ShallowWaterExtension::default(),
    });
    commands.spawn((
        Mesh3d(shelf_mesh),
        MeshMaterial3d(shelf_material),
        Transform::from_translation(ISLAND_SHORE_POSITION).with_scale(ISLAND_SHORE_SCALE),
        Name::new("Turquoise coastal shallows"),
    ));
}

/// Return the authored shallow-water opacity at a normalised shelf depth.
fn shallow_water_opacity(blend: f32) -> f32 {
    0.58 + (0.30 - 0.58) * blend.clamp(0.0, 1.0)
}

/// Convert an authored sRGB channel to linear-light intensity.
fn srgb_to_linear(channel: f32) -> f32 {
    if channel <= 0.04045 { channel / 12.92 } else { ((channel + 0.055) / 1.055).powf(2.4) }
}

/// Construct a narrow submerged shelf that follows the exact irregular island
/// outline. The vertex-colour gradient transitions from lagoon turquoise at
/// the beach to the open-ocean palette at its outer edge. Geometry is static
/// and generated once; it adds no per-frame CPU work or weather simulation.
fn build_shallow_shelf() -> Mesh {
    const ANGULAR_SEGMENTS: usize = 256;
    const RADIAL_RINGS: usize = 12;
    const INNER_RADIUS: f32 = 1.0;
    const OUTER_RADIUS: f32 = 1.22;
    const LOCAL_WATER_HEIGHT: f32 = -0.526;

    let mut positions = Vec::with_capacity(ANGULAR_SEGMENTS * (RADIAL_RINGS + 1));
    let mut colours = Vec::with_capacity(positions.capacity());
    let mut indices = Vec::with_capacity(ANGULAR_SEGMENTS * RADIAL_RINGS * 6);
    let inner_srgb = [0.10_f32, 0.43, 0.46];
    let outer_srgb = [0.035_f32, 0.27, 0.34];
    let inner_linear: [f32; 3] = std::array::from_fn(|channel| srgb_to_linear(inner_srgb[channel]));
    let outer_linear: [f32; 3] = std::array::from_fn(|channel| srgb_to_linear(outer_srgb[channel]));

    for ring in 0..=RADIAL_RINGS {
        let blend = ring as f32 / RADIAL_RINGS as f32;
        let radius = INNER_RADIUS + (OUTER_RADIUS - INNER_RADIUS) * blend;
        for segment in 0..ANGULAR_SEGMENTS {
            let angle = segment as f32 / ANGULAR_SEGMENTS as f32 * std::f32::consts::TAU;
            let coast = island_radius(angle, 0.0, 0.0);
            positions.push([
                angle.cos() * radius * coast,
                LOCAL_WATER_HEIGHT,
                angle.sin() * radius * coast,
            ]);

            // Convert each authored sRGB endpoint first, then interpolate
            // linear-light values. Interpolating sRGB and converting afterwards
            // produces a different, perceptually darker ramp.
            let mut colour = [0.0; 4];
            for channel in 0..3 {
                colour[channel] =
                    inner_linear[channel] * (1.0 - blend) + outer_linear[channel] * blend;
            }
            colour[3] = shallow_water_opacity(blend);
            colours.push(colour);
        }
    }

    for ring in 0..RADIAL_RINGS {
        let inner_start = ring * ANGULAR_SEGMENTS;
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

    let normals = vec![Vec3::Y.to_array(); positions.len()];
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colours);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

/// Advance the shallow-water shader's two wrapped phase uniforms. The broad
/// wave fields are evaluated in the fragment shader; no mesh vertices or
/// CPU-side wave grid are updated each frame.
fn animate_shallow_water(
    time: Res<Time>,
    environment: Res<EnvironmentState>,
    mut materials: ResMut<Assets<ExtendedMaterial<StandardMaterial, ShallowWaterExtension>>>,
    water_entities: Query<
        &MeshMaterial3d<ExtendedMaterial<StandardMaterial, ShallowWaterExtension>>,
    >,
) {
    // Keep phase arithmetic in f64: the scene is intended to remain alive
    // for long periods, and f32 elapsed time progressively loses sub-frame
    // precision as uptime grows.
    let wave_phases = shallow_water_wave_phases(time.elapsed_secs_f64());
    let wind_weather = shallow_water_weather_uniform(&environment.0);
    let wind_phase = shallow_water_wind_phase(environment.0.elapsed_minutes());
    for material_handle in &water_entities {
        if let Some(mut material) = materials.get_mut(&material_handle.0) {
            material.extension.wave_phases = wave_phases;
            material.extension.wind_weather = wind_weather;
            material.extension.wind_phase = wind_phase;
        }
    }
}

/// Apply cloud and rainfall attenuation to direct daylight while increasing
/// diffuse ambient fill under overcast conditions.
#[allow(clippy::too_many_arguments)] // Bevy injects the weather, image and lighting resources independently.
fn update_weather_lighting(
    environment: Res<EnvironmentState>,
    cloud: Res<CloudSimulationState>,
    shadow_field: Res<CloudShadowField>,
    mut images: ResMut<Assets<Image>>,
    mut daylight: Query<(&mut DirectionalLight, &mut Transform)>,
    mut ambient: ResMut<GlobalAmbientLight>,
    mut terrain_materials: ResMut<
        Assets<ExtendedMaterial<StandardMaterial, NaturalTerrainExtension>>,
    >,
    terrain_entities: Query<
        &MeshMaterial3d<ExtendedMaterial<StandardMaterial, NaturalTerrainExtension>>,
    >,
) {
    let solar_fraction = solar_fraction_at_minute(environment.0.elapsed_minutes());
    let solar = solar_light_response(solar_fraction);
    let response =
        weather_light_response(environment.0.cloud_cover, environment.0.rain_rate_mm_per_hour);
    let direction = solar_direction(solar_fraction);
    if cloud.is_changed()
        && let Some(mut image) = images.get_mut(&shadow_field.image)
    {
        image.data = Some(cloud_shadow_bytes(&cloud.domain));
    }
    for (mut light, mut transform) in &mut daylight {
        light.illuminance = lux::RAW_SUNLIGHT * solar.x * response.x;
        transform.rotation = Transform::IDENTITY.looking_to(direction, Vec3::Y).rotation;
    }
    ambient.brightness = SKY_FILL_ILLUMINANCE * solar.y * response.y;

    // Carry the local shower footprint into the terrain material. Wet ground
    // darkens beneath the moving shower instead of relying on a global tint.
    let weather = Vec4::new(
        environment.0.cloud_cover.clamp(0.0, 1.0),
        (environment.0.rain_rate_mm_per_hour / 30.0).clamp(0.0, 1.0),
        environment.0.shower_x,
        environment.0.shower_z,
    );
    for material_handle in &terrain_entities {
        if let Some(mut material) = terrain_materials.get_mut(&material_handle.0) {
            material.extension.weather = weather;
            material.extension.solar_direction = direction.extend(0.0);
        }
    }
}

/// Solar direct-light and sky-fill multipliers for the logical tropical day.
fn solar_light_response(solar_fraction: f32) -> Vec2 {
    let phase = std::f32::consts::TAU * solar_fraction.clamp(0.0, 1.0);
    let raw_altitude = (phase - std::f32::consts::FRAC_PI_2).sin();
    let altitude = if raw_altitude.abs() < 1e-5 { 0.0 } else { raw_altitude };
    let daylight = altitude.max(0.0);
    let twilight = ((altitude + 0.12) / 0.24).clamp(0.0, 1.0);
    Vec2::new(daylight.powf(0.7), 0.035 + daylight.sqrt() * 0.945 + twilight * 0.02)
}

/// Sun travels east-to-west on a bounded tropical arc. The vector points
/// from the sun toward the scene, matching Bevy's directional-light convention.
fn solar_direction(solar_fraction: f32) -> Vec3 {
    let phase = std::f32::consts::TAU * solar_fraction.clamp(0.0, 1.0);
    let altitude = (phase - std::f32::consts::FRAC_PI_2).sin() * 0.82;
    let horizontal = (1.0 - altitude * altitude).sqrt();
    Vec3::new(phase.cos() * horizontal, -altitude, phase.sin() * horizontal).normalize()
}

/// Return strong but bounded direct-sun and diffuse-fill responses.
fn weather_light_response(cloud_cover: f32, rain_rate_mm_per_hour: f32) -> Vec2 {
    let cloud = cloud_cover.clamp(0.0, 1.0);
    let rain = (rain_rate_mm_per_hour / 30.0).clamp(0.0, 1.0);
    Vec2::new(
        (1.0 - cloud * 0.42 - rain * 0.16).clamp(0.40, 1.0),
        (1.0 - cloud * 0.22 - rain * 0.12).clamp(0.60, 1.0),
    )
}

/// Derive independently wrapped phases for the two coastal wave fields.
///
/// Wrapping each phase by its own period avoids the discontinuous visual jump
/// caused by resetting a shared elapsed-time uniform at an arbitrary duration.
fn shallow_water_wave_phases(elapsed_seconds: f64) -> Vec2 {
    let tau = std::f64::consts::TAU;
    Vec2::new(
        (elapsed_seconds * 0.11_f64).rem_euclid(tau) as f32,
        (elapsed_seconds * -0.075_f64).rem_euclid(tau) as f32,
    )
}

/// Pack authoritative wind, cloud and rainfall state for the shared water shader.
fn shallow_water_wind_phase(elapsed_minutes: u64) -> f32 {
    (elapsed_minutes % 256) as f32 * std::f32::consts::TAU / 256.0
}

fn shallow_water_weather_uniform(environment: &TropicalEnvironment) -> Vec4 {
    Vec4::new(
        environment.wind_x,
        environment.wind_z,
        environment.cloud_cover.clamp(0.0, 1.0),
        (environment.rain_rate_mm_per_hour / 30.0).clamp(0.0, 1.0),
    )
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
        // The current low-relief island is smaller than the directional
        // shadow-map texel footprint at this observer scale. Hard shadow
        // silhouettes overwhelm the terrain; retain direct daylight but
        // disable cast shadows until a tuned cascade/bias configuration exists.
        DirectionalLight {
            illuminance: lux::RAW_SUNLIGHT,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::IDENTITY.looking_to(DAYLIGHT_DIRECTION, Vec3::Y),
        SunDisk::EARTH,
        Name::new("Island daylight"),
    ));
}

/// Toggle between the normal resizable window and borderless fullscreen.
///
/// F11 is the sole presentation control; it does not expose camera movement,
/// simulation controls or editor functionality.
fn toggle_fullscreen(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut windows: Query<&mut Window, With<PrimaryWindow>>,
) {
    if !keyboard.just_pressed(KeyCode::F11) {
        return;
    }

    let Some(mut window) = windows.iter_mut().next() else {
        return;
    };
    window.mode = next_window_mode(&window.mode);
}

fn next_window_mode(mode: &WindowMode) -> WindowMode {
    match mode {
        WindowMode::Windowed => WindowMode::BorderlessFullscreen(MonitorSelection::Current),
        _ => WindowMode::Windowed,
    }
}

fn announce_startup() {
    info!("Vivarium is starting — life, unfolding.");
}

#[cfg(test)]
mod tests {
    use super::{
        DAYLIGHT_DIRECTION, DEFAULT_WORLD_SEED, INTERIOR_FRACTION, ISLAND_SHORE_POSITION,
        ISLAND_SHORE_SCALE, OBSERVER_CAMERA_POSITION, OBSERVER_CAMERA_TARGET,
        ROOTCAUSE_HEIGHTFIELD_R16, ROOTCAUSE_HEIGHTFIELD_SIZE, ROOTCAUSE_SOURCE_METADATA,
        TropicalEnvironment, WORLD_TIME_SCALE, WorldClock, build_coastal_surface,
        cloud_shadow_bytes, coastal_height, completed_weather_minutes, island_radius,
        next_window_mode, rootcause_upland_relief, shallow_water_wave_phases,
        shallow_water_weather_uniform, shallow_water_wind_phase, solar_direction,
        solar_fraction_at_minute, solar_light_response, thunder_audio_test_effects,
        thunder_audio_trigger, thunder_wav_bytes, weather_light_response, world_time_scale,
    };
    use bevy::{
        mesh::VertexAttributeValues,
        prelude::{Mesh, Transform, Vec2, Vec3, Vec4},
        window::{MonitorSelection, WindowMode},
    };

    #[test]
    fn cloud_shadow_field_is_soft_and_spatially_localised() {
        let domain =
            vivarium_core::cloud::CloudDomain::tropical_cumulus([24, 12, 24], [80.0, 100.0, 80.0]);
        let shadow = cloud_shadow_bytes(&domain);
        assert_eq!(shadow.len(), 24 * 24);
        let peak = *shadow.iter().max().expect("shadow field is non-empty");
        assert!(peak > 0);
        let minimum = *shadow.iter().min().expect("shadow field is non-empty");
        assert!(minimum < peak, "cloud shadows must be spatially non-uniform");
        assert!(shadow.iter().filter(|value| **value > 32).count() < shadow.len() / 2);
    }

    #[test]
    fn presentation_mode_toggles_between_windowed_and_borderless_fullscreen() {
        assert_eq!(
            next_window_mode(&WindowMode::Windowed),
            WindowMode::BorderlessFullscreen(MonitorSelection::Current)
        );
        assert_eq!(
            next_window_mode(&WindowMode::BorderlessFullscreen(MonitorSelection::Current)),
            WindowMode::Windowed
        );
    }

    #[test]
    fn solar_fraction_tracks_each_caught_up_world_minute() {
        assert!((solar_fraction_at_minute(1) - 721.0 / 1_440.0).abs() < 1e-7);
        assert_eq!(solar_fraction_at_minute(720), 0.0);
        assert_eq!(solar_fraction_at_minute(1_440), 0.5);
        assert_eq!(solar_fraction_at_minute(2_880), 0.5);
    }

    #[test]
    fn solar_illumination_and_direction_follow_a_complete_day() {
        let midnight = solar_light_response(solar_fraction_at_minute(720));
        let dawn = solar_light_response(solar_fraction_at_minute(1_080));
        let noon = solar_light_response(solar_fraction_at_minute(0));
        let dusk = solar_light_response(solar_fraction_at_minute(360));

        assert_eq!(midnight.x, 0.0);
        assert!(midnight.y < dawn.y);
        assert!(noon.x > 0.9 && noon.y > 0.8);
        assert!((dawn.y - dusk.y).abs() < 0.0001);
        assert!(solar_direction(0.5).y < 0.0);
        assert!(solar_direction(0.0).y > 0.0);
    }

    #[test]
    fn overcast_weather_darkens_direct_sun_and_ambient_fill() {
        let clear = weather_light_response(0.0, 0.0);
        let overcast = weather_light_response(1.0, 0.0);
        let storm = weather_light_response(1.0, 30.0);

        assert_eq!(clear, Vec2::new(1.0, 1.0));
        assert!(overcast.x < clear.x);
        assert!(overcast.y < clear.y);
        assert!(overcast.x > 0.55 && overcast.x < 0.60);
        assert!(overcast.y > 0.75 && overcast.y < 0.80);
        assert!(storm.y > 0.65 && storm.y < 0.70);
        assert!(storm.x < overcast.x);
        assert!(storm.x > 0.40 && storm.x < 0.45);
        assert!(storm.is_finite());
    }

    #[test]
    fn ocean_wind_phase_wraps_with_the_shared_local_gust_period() {
        assert!((shallow_water_wind_phase(0) - shallow_water_wind_phase(256)).abs() < 1.0e-6);
        assert!((shallow_water_wind_phase(128) - std::f32::consts::PI).abs() < 1.0e-6);
    }

    #[test]
    fn ocean_weather_uniform_tracks_wind_cloud_and_rain() {
        let mut environment = TropicalEnvironment::new();
        environment.wind_x = -0.4;
        environment.wind_z = 0.8;
        environment.cloud_cover = 0.65;
        environment.rain_rate_mm_per_hour = 15.0;

        let packed = shallow_water_weather_uniform(&environment);
        assert_eq!(packed, Vec4::new(-0.4, 0.8, 0.65, 0.5));

        environment.cloud_cover = 1.4;
        environment.rain_rate_mm_per_hour = 90.0;
        let bounded = shallow_water_weather_uniform(&environment);
        assert_eq!(bounded.z, 1.0);
        assert_eq!(bounded.w, 1.0);
        assert!(bounded.is_finite());
    }

    #[test]
    fn shallow_water_wave_phases_wrap_without_changing_wave_state() {
        let tau = std::f32::consts::TAU;
        let long_uptime = 1_000_000_000.0_f64;
        let phases = shallow_water_wave_phases(long_uptime);
        assert!((0.0..tau).contains(&phases.x));
        assert!((0.0..tau).contains(&phases.y));

        // At this uptime, f32 elapsed time cannot represent millisecond-scale
        // increments. The f64 path must still advance both shader phases.
        let next_millisecond = shallow_water_wave_phases(long_uptime + 0.001);
        assert_ne!(phases.x, next_millisecond.x);
        assert_ne!(phases.y, next_millisecond.y);

        for elapsed in [0.0, 1.0, 60.0, 4096.0, 1_000_000.0, 1_000_000_000.0] {
            let phases = shallow_water_wave_phases(elapsed);
            assert!(phases.is_finite());
            assert!((0.0..tau).contains(&phases.x));
            assert!((0.0..tau).contains(&phases.y));
        }

        // Crossing either phase's wrap boundary must preserve its sine/cosine
        // state, even though the stored scalar phase moves from TAU to zero.
        let cycle_a = std::f64::consts::TAU / 0.11_f64;
        let before_a = shallow_water_wave_phases(cycle_a - 0.001).x;
        let after_a = shallow_water_wave_phases(cycle_a + 0.001).x;
        assert!(before_a > tau - 0.001);
        assert!(after_a < 0.001);
        assert!((before_a.sin() - after_a.sin()).abs() < 0.001);
        assert!((before_a.cos() - after_a.cos()).abs() < 0.001);

        let cycle_b = std::f64::consts::TAU / 0.075_f64;
        let before_b = shallow_water_wave_phases(cycle_b - 0.001).y;
        let after_b = shallow_water_wave_phases(cycle_b + 0.001).y;
        assert!(before_b < 0.001);
        assert!(after_b > tau - 0.001);
        assert!((before_b.sin() - after_b.sin()).abs() < 0.001);
        assert!((before_b.cos() - after_b.cos()).abs() < 0.001);
    }

    #[test]
    fn daylight_direction_points_downward_toward_the_landform() {
        let transform = Transform::IDENTITY.looking_to(DAYLIGHT_DIRECTION, Vec3::Y);
        let light_direction = transform.rotation * Vec3::NEG_Z;

        assert!(
            light_direction.y < -0.8,
            "directional daylight must point down toward the terrain, got {light_direction:?}"
        );
    }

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

        assert!(minimum > 0.60);
        assert!(maximum < 1.40);
        assert!(maximum - minimum > 0.35);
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
    fn island_footprint_remains_compact_against_the_ocean() {
        let diameter = 2.0 * ISLAND_SHORE_SCALE.x.max(ISLAND_SHORE_SCALE.z);
        assert!(
            diameter <= 12.0,
            "island must remain a compact offshore landform, got {diameter} m diameter"
        );
        assert!(
            diameter / super::OCEAN_EXTENT <= 0.05,
            "island must occupy no more than five percent of the ocean plane's width"
        );
    }

    #[test]
    fn every_generated_shoreline_vertex_meets_the_ocean_waterline() {
        const ANGULAR_SEGMENTS: usize = 256;
        const RADIAL_SEGMENTS: usize = 64;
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
    fn shallow_shelf_has_a_complete_coloured_ring_at_the_waterline() {
        const ANGULAR_SEGMENTS: usize = 256;
        const RADIAL_RINGS: usize = 12;
        let mesh = super::build_shallow_shelf();

        let Some(VertexAttributeValues::Float32x3(positions)) =
            mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("shallow shelf must expose float3 positions");
        };
        let Some(VertexAttributeValues::Float32x4(colours)) = mesh.attribute(Mesh::ATTRIBUTE_COLOR)
        else {
            panic!("shallow shelf must expose float4 vertex colours");
        };

        assert_eq!(positions.len(), ANGULAR_SEGMENTS * (RADIAL_RINGS + 1));
        assert_eq!(colours.len(), positions.len());
        assert!(positions.iter().all(|position| {
            (position[1] - (-0.526)).abs() < 1.0e-6
                && position.iter().all(|value| value.is_finite())
        }));
        assert!(colours.iter().all(|colour| {
            (0.29..=0.59).contains(&colour[3]) && colour.iter().all(|value| value.is_finite())
        }));

        let inner = colours[0];
        let outer = colours[RADIAL_RINGS * ANGULAR_SEGMENTS];
        assert!(inner[1] > outer[1], "shallows should grade from turquoise to ocean blue");
        assert!(inner[2] > outer[2], "inner shelf should retain a lagoon hue");
    }

    #[test]
    fn shallow_shelf_tracks_the_irregular_coastline_and_sits_just_above_ocean() {
        const ANGULAR_SEGMENTS: usize = 256;
        let mesh = super::build_shallow_shelf();
        let Some(VertexAttributeValues::Float32x3(positions)) =
            mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("shallow shelf must expose float3 positions");
        };

        for (segment, position) in positions.iter().take(ANGULAR_SEGMENTS).enumerate() {
            let angle = segment as f32 / ANGULAR_SEGMENTS as f32 * std::f32::consts::TAU;
            let expected_radius = super::island_radius(angle, 0.0, 0.0);
            let actual_radius = position[0].hypot(position[2]);
            assert!(
                (actual_radius - expected_radius).abs() < 1.0e-5,
                "inner shelf edge must follow coastline at segment {segment}"
            );
            let world_height =
                super::ISLAND_SHORE_POSITION.y + super::ISLAND_SHORE_SCALE.y * position[1];
            assert!(
                (world_height - super::OCEAN_LEVEL - 0.004).abs() < 1.0e-5,
                "shelf must sit four millimetres above the open-ocean plane"
            );
        }
    }

    #[test]
    fn shallow_shelf_opacity_fades_outward_to_reveal_underlying_ocean() {
        const ANGULAR_SEGMENTS: usize = 256;
        const RADIAL_RINGS: usize = 12;
        let mesh = super::build_shallow_shelf();
        let Some(VertexAttributeValues::Float32x4(colours)) = mesh.attribute(Mesh::ATTRIBUTE_COLOR)
        else {
            panic!("shallow shelf must expose float4 vertex colours");
        };

        let mut previous = f32::INFINITY;
        for ring in 0..=RADIAL_RINGS {
            let opacity = colours[ring * ANGULAR_SEGMENTS][3];
            assert!(opacity < previous, "shelf opacity must decrease monotonically offshore");
            previous = opacity;
        }
        assert!((colours[0][3] - 0.58).abs() < 1.0e-6);
        assert!((colours[RADIAL_RINGS * ANGULAR_SEGMENTS][3] - 0.30).abs() < 1.0e-6);
        assert!((super::shallow_water_opacity(0.5) - 0.44).abs() < 1.0e-6);
    }

    #[test]
    fn shallow_shelf_palette_interpolates_in_linear_light() {
        let inner = super::srgb_to_linear(0.10);
        let outer = super::srgb_to_linear(0.035);
        assert!((inner - 0.0100228).abs() < 1.0e-5);
        assert!((outer - 0.002708).abs() < 1.0e-5);

        let mesh = super::build_shallow_shelf();
        let Some(VertexAttributeValues::Float32x4(colours)) = mesh.attribute(Mesh::ATTRIBUTE_COLOR)
        else {
            panic!("shallow shelf must expose float4 vertex colours");
        };
        const ANGULAR_SEGMENTS: usize = 256;
        const RADIAL_RINGS: usize = 12;
        let middle = colours[(RADIAL_RINGS / 2) * ANGULAR_SEGMENTS];
        let expected = inner * 0.5 + outer * 0.5;
        assert!((middle[0] - expected).abs() < 1.0e-6);
    }

    #[test]
    fn shallow_shelf_topology_is_closed_upward_and_in_bounds() {
        const ANGULAR_SEGMENTS: usize = 256;
        const RADIAL_RINGS: usize = 12;
        let mesh = super::build_shallow_shelf();

        let Some(VertexAttributeValues::Float32x3(normals)) =
            mesh.attribute(Mesh::ATTRIBUTE_NORMAL)
        else {
            panic!("shallow shelf must expose float3 normals");
        };
        let Some(VertexAttributeValues::Float32x3(positions)) =
            mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("shallow shelf must expose float3 positions");
        };
        let Some(VertexAttributeValues::Float32x4(colours)) = mesh.attribute(Mesh::ATTRIBUTE_COLOR)
        else {
            panic!("shallow shelf must expose float4 colours");
        };
        let Some(super::Indices::U32(indices)) = mesh.indices() else {
            panic!("shallow shelf must use indexed triangle-list geometry");
        };

        let expected_vertices = ANGULAR_SEGMENTS * (RADIAL_RINGS + 1);
        let expected_indices = ANGULAR_SEGMENTS * RADIAL_RINGS * 6;
        assert_eq!(positions.len(), expected_vertices);
        assert_eq!(normals.len(), expected_vertices);
        assert_eq!(colours.len(), expected_vertices);
        assert_eq!(indices.len(), expected_indices);
        assert_eq!(indices.len() % 3, 0);
        assert!(indices.iter().all(|index| (*index as usize) < expected_vertices));
        assert!(positions.iter().flatten().all(|value| value.is_finite()));
        assert!(colours.iter().flatten().all(|value| value.is_finite()));
        assert!(normals.iter().all(|normal| {
            normal.iter().all(|component| component.is_finite())
                && normal[0].abs() < 1.0e-6
                && (normal[1] - 1.0).abs() < 1.0e-6
                && normal[2].abs() < 1.0e-6
        }));

        // Check both triangles in every quad for non-degenerate upward winding.
        for triangle in indices.as_chunks::<3>().0 {
            let a = Vec3::from_array(positions[triangle[0] as usize]);
            let b = Vec3::from_array(positions[triangle[1] as usize]);
            let c = Vec3::from_array(positions[triangle[2] as usize]);
            let upward_area = (b - a).cross(c - a).y;
            assert!(
                upward_area > 1.0e-8,
                "every shelf triangle must be non-degenerate and face upward; got {upward_area}"
            );
        }

        // The final quad of every radial strip must wrap segment 255 to segment 0.
        for ring in 0..RADIAL_RINGS {
            let quad = (ring * ANGULAR_SEGMENTS + ANGULAR_SEGMENTS - 1) * 6;
            let inner_start = ring * ANGULAR_SEGMENTS;
            let outer_start = (ring + 1) * ANGULAR_SEGMENTS;
            assert_eq!(
                &indices[quad..quad + 6],
                &[
                    (inner_start + ANGULAR_SEGMENTS - 1) as u32,
                    inner_start as u32,
                    (outer_start + ANGULAR_SEGMENTS - 1) as u32,
                    inner_start as u32,
                    outer_start as u32,
                    (outer_start + ANGULAR_SEGMENTS - 1) as u32,
                ],
                "angular seam must close for radial strip {ring}"
            );
        }
    }

    #[test]
    fn generated_terrain_normals_remain_upward_facing() {
        let mesh = build_coastal_surface(1.0, 1.0);
        let Some(VertexAttributeValues::Float32x3(normals)) =
            mesh.attribute(Mesh::ATTRIBUTE_NORMAL)
        else {
            panic!("coastal mesh must expose float3 normals");
        };
        let degenerate_normals: Vec<usize> = normals
            .iter()
            .enumerate()
            .filter(|(_, normal)| {
                normal.iter().map(|channel| channel * channel).sum::<f32>() < 1.0e-12
            })
            .map(|(index, _)| index)
            .collect();
        let minimum_world_up = normals
            .iter()
            .filter_map(|normal| {
                let world_normal = Vec3::new(
                    normal[0] / ISLAND_SHORE_SCALE.x,
                    normal[1] / ISLAND_SHORE_SCALE.y,
                    normal[2] / ISLAND_SHORE_SCALE.z,
                )
                .normalize_or_zero();
                (world_normal.length_squared() > 0.5).then_some(world_normal.y)
            })
            .fold(f32::INFINITY, f32::min);
        assert!(
            degenerate_normals.is_empty(),
            "terrain contains zero-length normals at vertex indices {degenerate_normals:?}"
        );
        assert!(
            minimum_world_up > 0.55,
            "world-space terrain normals must remain upward-facing; minimum Y component was {minimum_world_up}"
        );
    }

    #[test]
    fn terrain_vertex_colours_have_visible_bounded_variation() {
        let samples: Vec<[f32; 4]> = (0..128)
            .map(|step| {
                let angle = step as f32 / 128.0 * std::f32::consts::TAU;
                super::terrain_vertex_colour(0.9, angle, -0.2)
            })
            .collect();
        assert!(samples.iter().all(|colour| colour[3] == 1.0));
        let red_values: Vec<f32> = samples.iter().map(|colour| colour[0]).collect();
        let minimum = red_values.iter().copied().fold(f32::INFINITY, f32::min);
        let maximum = red_values.iter().copied().fold(f32::NEG_INFINITY, f32::max);
        assert!(maximum - minimum > 0.015, "coastal sand needs visible tonal structure");
        assert!(maximum - minimum < 0.22, "coastal variation must remain painterly, not noisy");
    }

    #[test]
    fn generated_mesh_carries_one_colour_per_vertex() {
        let mesh = build_coastal_surface(1.0, 0.0);
        let Some(VertexAttributeValues::Float32x4(colours)) = mesh.attribute(Mesh::ATTRIBUTE_COLOR)
        else {
            panic!("coastal mesh must expose float4 vertex colours");
        };
        let Some(VertexAttributeValues::Float32x3(positions)) =
            mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("coastal mesh must expose float3 positions");
        };
        assert_eq!(colours.len(), positions.len());
        assert!(colours.iter().all(|colour| colour[3] == 1.0));
    }

    #[test]
    fn central_upland_is_a_broad_platform_above_the_beach() {
        let centre = coastal_height(0.0);
        let inner = coastal_height(0.35);
        let interior_edge = coastal_height(INTERIOR_FRACTION);
        let shoreline = coastal_height(1.0);

        assert!((centre - inner).abs() < 0.01, "upland interior must form a broad platform");
        assert!(centre - interior_edge < 0.5, "base profile must not impose a central dome");
        assert!(interior_edge - shoreline > 0.5, "the beach must rise continuously to the upland");
        assert!((shoreline + 0.53).abs() < 1.0e-6, "shoreline height must remain at the waterline");
    }

    #[test]
    fn sandy_material_has_visible_but_bounded_tonal_variation() {
        let samples: Vec<[f32; 4]> = (0..128)
            .map(|step| {
                let angle = step as f32 / 128.0 * std::f32::consts::TAU;
                super::terrain_vertex_colour(0.9, angle, -0.2)
            })
            .collect();
        let red_values: Vec<f32> = samples.iter().map(|colour| colour[0]).collect();
        let minimum = red_values.iter().copied().fold(f32::INFINITY, f32::min);
        let maximum = red_values.iter().copied().fold(f32::NEG_INFINITY, f32::max);

        assert!(maximum - minimum > 0.015, "sand variation must remain visible at observer scale");
        assert!(maximum - minimum < 0.22, "sand variation must not become noisy");
    }

    #[test]
    fn generated_upland_mesh_has_real_peak_to_saddle_elevation_range() {
        const ANGULAR_SEGMENTS: usize = 256;
        const RADIAL_SEGMENTS: usize = 64;
        let mesh = build_coastal_surface(1.0, 1.0);
        let Some(VertexAttributeValues::Float32x3(positions)) =
            mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("coastal mesh must expose float3 positions");
        };

        let interior_heights: Vec<f32> = positions
            .iter()
            .enumerate()
            .filter_map(|(index, position)| {
                let radial = if index == 0 {
                    0.0
                } else {
                    ((index - 1) / ANGULAR_SEGMENTS + 1) as f32 / RADIAL_SEGMENTS as f32
                };
                (radial < INTERIOR_FRACTION).then_some(position[1])
            })
            .collect();
        let minimum = interior_heights.iter().copied().fold(f32::INFINITY, f32::min);
        let maximum = interior_heights.iter().copied().fold(f32::NEG_INFINITY, f32::max);

        assert!(maximum > 0.40, "upland peaks must rise above the datum: {maximum}");
        assert!(minimum < 0.0, "the drainage saddle must sit below the datum: {minimum}");
        assert!(
            maximum - minimum > 0.50,
            "generated upland must retain sculptural relief: {minimum}..{maximum}"
        );
        assert!(
            maximum < 0.70,
            "upland peaks must remain within the authored height envelope: {maximum}"
        );
        assert!(minimum > -0.20, "drainage must remain shallow: {minimum}");
    }

    #[test]
    fn integrated_weather_sequence_stops_at_exactly_one_day() {
        assert_eq!(completed_weather_minutes(86_400, true), 1_440);
        assert_eq!(completed_weather_minutes(86_460, true), 1_440);
        assert_eq!(completed_weather_minutes(86_520, true), 1_440);
        assert_eq!(completed_weather_minutes(86_520, false), 1_442);
    }

    #[test]
    fn thunder_audio_plays_once_per_audible_interval() {
        assert!(thunder_audio_trigger(true, false));
        assert!(!thunder_audio_trigger(true, true));
        assert!(!thunder_audio_trigger(false, true));
        assert!(!thunder_audio_trigger(false, false));
    }

    #[test]
    fn thunder_audio_test_uses_distance_delay_and_wall_time_scale() {
        let mut effects = thunder_audio_test_effects();
        assert!(!effects.thunder_audible());
        assert!((effects.thunder_delay_s - (2_500.0 / 343.0)).abs() < 1.0e-6);
        assert_eq!(world_time_scale(true), 1);
        assert_eq!(world_time_scale(false), WORLD_TIME_SCALE);

        let weather = TropicalEnvironment::new();
        let mut clock = WorldClock::new(DEFAULT_WORLD_SEED);
        for _ in 0..7 {
            effects.advance_second(&weather, &mut clock, 0.5, [0.5, 0.5]);
            assert!(!effects.thunder_audible(), "distant thunder must remain delayed");
        }
        effects.advance_second(&weather, &mut clock, 0.5, [0.5, 0.5]);
        assert!(effects.thunder_audible(), "thunder must become audible after the distance delay");
        assert_eq!(effects.thunder_remaining_s, 2.4);
    }

    #[test]
    fn synthesised_thunder_is_a_valid_four_second_pcm_wave() {
        let wav = thunder_wav_bytes();
        assert_eq!(&wav[0..4], b"RIFF");
        assert_eq!(&wav[8..12], b"WAVE");
        assert_eq!(&wav[36..40], b"data");
        assert_eq!(u32::from_le_bytes(wav[40..44].try_into().unwrap()), 22_050 * 4 * 2);
        assert_eq!(wav.len(), 44 + 22_050 * 4 * 2);
        let pcm_samples = wav[44..].as_chunks::<2>().0;
        assert!(pcm_samples.iter().any(|sample| *sample != [0, 0]));
    }

    #[test]
    fn rootcause_heightfield_asset_has_valid_dimensions_seed_and_relief() {
        assert_eq!(
            ROOTCAUSE_HEIGHTFIELD_R16.len(),
            ROOTCAUSE_HEIGHTFIELD_SIZE * ROOTCAUSE_HEIGHTFIELD_SIZE * 2
        );
        assert!(
            ROOTCAUSE_SOURCE_METADATA
                .contains("\"generator_revision\": \"3c993c50bb1ac86576d937660b1fc7a65131b9a1\"")
        );
        assert!(ROOTCAUSE_SOURCE_METADATA.contains("\"seed\": 42"));

        let values: Vec<u16> = ROOTCAUSE_HEIGHTFIELD_R16
            .as_chunks::<2>()
            .0
            .iter()
            .map(|bytes| u16::from_le_bytes(*bytes))
            .collect();
        let minimum = values.iter().copied().min().expect("heightfield must not be empty");
        let maximum = values.iter().copied().max().expect("heightfield must not be empty");

        assert_eq!(minimum, 0, "RootCause R16 must preserve its normalized minimum");
        assert_eq!(maximum, u16::MAX, "RootCause R16 must preserve its normalized maximum");
        assert!(maximum - minimum > 50_000, "source terrain must contain meaningful relief");
    }

    #[test]
    fn vegetated_upland_contains_a_visible_ridge_and_valley() {
        let samples: Vec<f32> = (0..64)
            .map(|step| {
                let angle = step as f32 / 64.0 * std::f32::consts::TAU;
                let coast = island_radius(angle, 0.0, 0.0);
                rootcause_upland_relief(0.45 / INTERIOR_FRACTION, 0.45 * coast, angle)
            })
            .collect();
        let minimum = samples.iter().copied().fold(f32::INFINITY, f32::min);
        let maximum = samples.iter().copied().fold(f32::NEG_INFINITY, f32::max);

        assert!(
            maximum - minimum > 0.20,
            "upland must retain visible broad relief at observer scale"
        );
        assert!(maximum < 0.60, "upland peaks must remain gently sloped");
        assert!(minimum > -0.2, "upland valleys must not form deep, shadow-prone cuts");
    }

    #[test]
    fn island_uses_one_continuous_surface_with_a_smooth_material_transition() {
        let mesh = build_coastal_surface(1.0, 1.0);
        let Some(VertexAttributeValues::Float32x4(colours)) = mesh.attribute(Mesh::ATTRIBUTE_COLOR)
        else {
            panic!("island mesh must expose float4 vertex colours");
        };
        let Some(VertexAttributeValues::Float32x3(positions)) =
            mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("island mesh must expose float3 positions");
        };
        assert_eq!(colours.len(), positions.len());
        assert!(colours.iter().all(|colour| colour[3] == 1.0));

        let centre = colours[0];
        let outer_beach = colours[1 + (64 - 1) * 256];
        assert!(centre[1] > centre[0], "upland palette must be green-dominant");
        assert!(outer_beach[0] > outer_beach[1], "beach palette must be warm-dominant");
        assert!(colours.iter().flatten().all(|value| value.is_finite()));
    }
}
