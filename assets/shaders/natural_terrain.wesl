import bevy_pbr::render::{
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::alpha_discard,
};

@if(PREPASS_PIPELINE)
import bevy_pbr::{
    prepass::io::{VertexOutput, FragmentOutput},
    deferred::functions::deferred_output,
};
@else
import bevy_pbr::render::{
    forward_io::{VertexOutput, FragmentOutput},
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
};

struct NaturalTerrainExtension {
    tonal_bands: u32,
    weather: vec4<f32>,
    solar_direction: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(100)
var<uniform> natural_terrain: NaturalTerrainExtension;

@group(constants::MATERIAL_BIND_GROUP) @binding(101)
var cloud_shadow_texture: texture_2d<f32>;

@group(constants::MATERIAL_BIND_GROUP) @binding(102)
var cloud_shadow_sampler: sampler;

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
@if(PREPASS_PIPELINE) {
    out = deferred_output(in, pbr_input);
} @else {
    out.color = apply_pbr_lighting(pbr_input);

    // Preserve broad illustrated value grouping without hard threshold edges.
    // Smooth each band's transition so small normal/light changes do not create
    // mottled patches across the gently sculpted upland.
    let luminance = dot(out.color.rgb, vec3<f32>(0.2126, 0.7152, 0.0722));
    let band_count = max(f32(natural_terrain.tonal_bands), 1.0);
    let band_position = clamp(luminance, 0.0, 1.0) * band_count;
    let band_index = floor(band_position);
    let band_fraction = fract(band_position);
    let softened_fraction = smoothstep(0.2, 0.8, band_fraction);
    let band_luminance = clamp((band_index + softened_fraction) / band_count, 0.14, 1.0);
    let shade_scale = band_luminance / max(luminance, 0.08);
    let cel_colour = out.color.rgb * shade_scale;
    out.color = vec4<f32>(mix(out.color.rgb, cel_colour, 0.30), out.color.a);

    // The moving shower footprint darkens only the terrain beneath its rain.
    // World-space mapping matches the locked island transform and the core model.
    let weather = natural_terrain.weather;
    let local_position = vec2<f32>(
        in.world_position.x / 13.42 + 0.5,
        in.world_position.z / 9.76 + 0.5
    );
    let shower_delta = (local_position - weather.zw) * 1.15;
    let local_rain = weather.y * exp(-dot(shower_delta, shower_delta) * 3.2);
    let wetness = smoothstep(0.015, 0.48, local_rain);
    let weather_shade = 1.0 - wetness * 0.27 - weather.x * 0.035;
    out.color = vec4<f32>(out.color.rgb * weather_shade, out.color.a);

    // Project the solver's vertically integrated condensate along the solar
    // direction. The same world-normalised footprint drives cloud placement,
    // while solar altitude controls the physically bounded shadow displacement.
    let sun_direction = natural_terrain.solar_direction.xyz;
    let daylight = clamp(-sun_direction.y * 1.35, 0.0, 1.0);
    let shadow_distance = min(5.5 / max(-sun_direction.y, 0.15), 8.0);
    let shadow_offset = sun_direction.xz * shadow_distance / vec2<f32>(26.84, 19.52);
    let shadow_uv = clamp(
        local_position + shadow_offset,
        vec2<f32>(0.0, 0.0),
        vec2<f32>(1.0, 1.0)
    );
    let cloud_shadow = textureSampleLevel(
        cloud_shadow_texture,
        cloud_shadow_sampler,
        shadow_uv,
        0.0
    ).r;
    let shadow_strength = cloud_shadow * weather.x * daylight * 0.24;
    out.color = vec4<f32>(out.color.rgb * (1.0 - shadow_strength), out.color.a);

    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
}

    return out;
}
