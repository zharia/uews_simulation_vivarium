import bevy_pbr::render::{
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{alpha_discard, apply_pbr_lighting, main_pass_post_lighting_processing},
    forward_io::{VertexOutput, FragmentOutput},
};

struct ShallowWaterExtension {
    elapsed_seconds: f32,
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
    let wave_a = sin(dot(world_xz, vec2<f32>(0.58, 0.31)) * 1.25
        + shallow_water.elapsed_seconds * 0.11);
    let wave_b = sin(dot(world_xz, vec2<f32>(-0.24, 0.72)) * 0.92
        - shallow_water.elapsed_seconds * 0.075);
    let broad_wave = (wave_a + wave_b) * 0.5;
    let light_variation = 1.0 + broad_wave * 0.035;

    out.color.rgb *= light_variation;
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);

    return out;
}
