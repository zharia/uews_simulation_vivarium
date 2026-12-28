import bevy_pbr::render::forward_io::VertexOutput;
import bevy_pbr::render::mesh_view_bindings::view;

@group(constants::MATERIAL_BIND_GROUP) @binding(0)
var<uniform> volume_bounds_min: vec4<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(1)
var<uniform> volume_bounds_size: vec4<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2)
var cloud_density_texture: texture_3d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(3)
var cloud_density_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(4)
var<uniform> volume_weather: vec4<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(5)
var<uniform> volume_illumination: vec4<f32>;

const RAY_STEPS: u32 = 48u;

@fragment
fn fragment(
    in: VertexOutput,
    @builtin(front_facing) is_front: bool,
) -> @location(0) vec4<f32> {
    if !is_front {
        discard;
    }

    let ray_origin = view.world_position;
    let ray_direction = normalize(in.world_position.xyz - ray_origin);
    let bounds_min = volume_bounds_min.xyz;
    let bounds_max = bounds_min + volume_bounds_size.xyz;

    // Avoid undefined 0 * infinity intersections for rays parallel to a box face.
    let fallback_direction = select(
        vec3<f32>(-0.0001),
        vec3<f32>(0.0001),
        ray_direction >= vec3<f32>(0.0)
    );
    let safe_direction = select(
        fallback_direction,
        ray_direction,
        abs(ray_direction) > vec3<f32>(0.0001)
    );
    let t0 = (bounds_min - ray_origin) / safe_direction;
    let t1 = (bounds_max - ray_origin) / safe_direction;
    let near_axis = min(t0, t1);
    let far_axis = max(t0, t1);
    let t_enter = max(max(near_axis.x, near_axis.y), near_axis.z);
    let t_exit = min(min(far_axis.x, far_axis.y), far_axis.z);
    let ray_start = max(t_enter, 0.0);
    if t_exit <= ray_start {
        discard;
    }

    let step_length = (t_exit - ray_start) / f32(RAY_STEPS);
    var transmittance = 1.0;
    var accumulated_light = vec3<f32>(0.0);

    // Front-to-back Beer-Lambert integration through the solver's 3-D liquid
    // water field. Density is the cloud-water mixing ratio normalised on CPU.
    for (var step = 0u; step < RAY_STEPS; step += 1u) {
        let distance = ray_start + (f32(step) + 0.5) * step_length;
        let world_position = ray_origin + ray_direction * distance;
        let uv = (world_position - bounds_min) / volume_bounds_size.xyz;
        let density = textureSampleLevel(
            cloud_density_texture,
            cloud_density_sampler,
            uv,
            0.0
        ).r;
        let extinction = density * 0.80;
        let segment_alpha = 1.0 - exp(-extinction * step_length);
        let contribution = transmittance * segment_alpha;

        // Broad ambient fill and a restrained vertical lighting gradient give
        // the volume readable silver tops and cool, denser undersides.
        let height = clamp(uv.y, 0.0, 1.0);
        let rain = clamp(volume_weather.w, 0.0, 1.0);
        let underside = mix(
            vec3<f32>(0.47, 0.54, 0.63),
            vec3<f32>(0.34, 0.39, 0.48),
            rain * 0.52
        );
        let sunlit_top = mix(
            vec3<f32>(0.96, 0.98, 1.0),
            vec3<f32>(0.79, 0.84, 0.91),
            rain * 0.24
        );
        let daylight = clamp(volume_illumination.x, 0.0, 1.0);
        let sky_fill = clamp(volume_illumination.y, 0.0, 1.0);
        let daytime_colour = mix(underside, sunlit_top, smoothstep(0.05, 0.95, height));
        let night_colour = vec3<f32>(0.075, 0.105, 0.16);
        let cloud_colour = mix(night_colour, daytime_colour, daylight);
        let wind_strength = clamp(length(volume_weather.xy), 0.0, 1.4);
        let illumination = (0.18 + 0.82 * daylight)
            * (0.72 + 0.28 * height)
            * mix(0.35, 1.0, sky_fill)
            * (1.0 + wind_strength * 0.025);
        accumulated_light += cloud_colour * illumination * contribution;
        transmittance *= 1.0 - segment_alpha;

        if transmittance < 0.01 {
            break;
        }
    }

    let alpha = 1.0 - transmittance;
    if alpha < 0.008 {
        discard;
    }
    // Return un-premultiplied colour for Bevy's standard alpha blend mode.
    return vec4<f32>(accumulated_light / max(alpha, 0.001), alpha);
}
