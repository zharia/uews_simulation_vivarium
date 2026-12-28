import bevy_pbr::render::{
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{alpha_discard, apply_pbr_lighting, main_pass_post_lighting_processing},
    forward_io::{VertexOutput, FragmentOutput},
};

struct ShallowWaterExtension {
    wave_phases: vec2<f32>,
    wind_weather: vec4<f32>,
    wind_phase: f32,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(100)
var<uniform> shallow_water: ShallowWaterExtension;

@fragment
fn fragment(
    in: VertexOutput,
    @builtin(front_facing) is_front: bool,
) -> FragmentOutput {
    var pbr_input = pbr_input_from_standard_material(in, is_front);

    pbr_input.material.base_color = alpha_discard(
        pbr_input.material.flags,
        pbr_input.material.alpha_cutoff,
        pbr_input.material.base_color
    );

    var out: FragmentOutput;
    out.color = apply_pbr_lighting(pbr_input);

    // Two low-frequency directional wave fields create broad, slow surface
    // movement. The amplitudes are deliberately restrained so the water reads
    // as a quiet coastal surface rather than a stylised ripple effect.
    let world_xz = in.world_position.xz;
    let base_wind = shallow_water.wind_weather.xy;
    let base_wind_speed = length(base_wind);
    let local_uv = clamp(
        world_xz / vec2<f32>(20.0, 16.0) + vec2<f32>(0.5, 0.5),
        vec2<f32>(0.0, 0.0),
        vec2<f32>(1.0, 1.0)
    );
    let edge_exposure = clamp(
        max(abs(local_uv.x - 0.5), abs(local_uv.y - 0.5)) * 2.0,
        0.0,
        1.0
    );
    var directional_exposure = 1.0;
    if base_wind_speed > 0.000001 {
        let upwind_projection = dot(
            (vec2<f32>(0.5, 0.5) - local_uv) * 2.0,
            base_wind / base_wind_speed
        );
        directional_exposure = 0.92
            + 0.08 * clamp((upwind_projection + 1.0) * 0.5, 0.0, 1.0);
    }
    let local_gust = 1.0 + sin(
        local_uv.x * 12.7 + local_uv.y * 9.2 + shallow_water.wind_phase
    ) * 0.04;
    let wind = base_wind
        * (0.58 + 0.42 * edge_exposure)
        * directional_exposure
        * local_gust;
    let wind_speed = clamp(length(wind), 0.0, 1.4);
    let wind_direction = normalize(wind + vec2<f32>(0.0001, 0.0001));
    let wave_a_direction = normalize(vec2<f32>(0.58, 0.31) + wind_direction * 0.28);
    let wave_b_direction = normalize(vec2<f32>(-0.24, 0.72) + wind_direction * 0.20);
    let wave_a = sin(dot(world_xz, wave_a_direction) * 1.25
        + shallow_water.wave_phases.x);
    let wave_b = sin(dot(world_xz, wave_b_direction) * 0.92
        + shallow_water.wave_phases.y);
    let broad_wave = (wave_a + wave_b) * 0.5;
    let cloud_cover = clamp(shallow_water.wind_weather.z, 0.0, 1.0);
    let rainfall = clamp(shallow_water.wind_weather.w, 0.0, 1.0);
    let wave_amplitude = 0.025 + wind_speed * 0.035 + rainfall * 0.075;
    let atmospheric_dimming = 1.0 - cloud_cover * 0.20 - rainfall * 0.12;

    let water_light_response = (1.0 + broad_wave * wave_amplitude) * atmospheric_dimming;
    out.color = vec4<f32>(out.color.rgb * water_light_response, out.color.a);
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);

    return out;
}
