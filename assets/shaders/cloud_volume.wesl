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

fn hash_noise(p: vec3<f32>) -> f32 {
    return fract(sin(dot(p, vec3<f32>(127.1, 311.7, 74.7))) * 43758.5453);
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let ray_origin = view.world_position;
    let ray_direction = normalize(in.world_position.xyz - ray_origin);
    let bounds_min = volume_bounds_min.xyz;
    let bounds_max = bounds_min + volume_bounds_size.xyz;
    let fallback_direction = select(vec3<f32>(-0.0001), vec3<f32>(0.0001), ray_direction >= vec3<f32>(0.0));
    let safe_direction = select(fallback_direction, ray_direction, abs(ray_direction) > vec3<f32>(0.0001));
    let t0 = (bounds_min - ray_origin) / safe_direction;
    let t1 = (bounds_max - ray_origin) / safe_direction;
    let near_axis = min(t0, t1);
    let far_axis = max(t0, t1);
    let t_enter = max(max(near_axis.x, near_axis.y), near_axis.z);
    let t_exit = min(min(far_axis.x, far_axis.y), far_axis.z);
    let ray_start = max(t_enter, 0.0);
    if t_exit <= ray_start { discard; }

    let step_length = (t_exit - ray_start) / f32(RAY_STEPS);
    var transmittance = 1.0;
    var accumulated_light = vec3<f32>(0.0);
    let texel = vec3<f32>(1.0 / 24.0, 1.0 / 12.0, 1.0 / 24.0);
    let rain = clamp(volume_weather.w, 0.0, 1.0);
    let daylight = clamp(volume_illumination.x, 0.0, 1.0);
    let sky_fill = clamp(volume_illumination.y, 0.0, 1.0);

    for (var step = 0u; step < RAY_STEPS; step += 1u) {
        let distance = ray_start + (f32(step) + 0.5) * step_length;
        let world_position = ray_origin + ray_direction * distance;
        let uv = (world_position - bounds_min) / volume_bounds_size.xyz;
        let raw_density = textureSampleLevel(cloud_density_texture, cloud_density_sampler, uv, 0.0).r;

        // Preserve the solver's condensate silhouette while sharpening its
        // optical boundary and eroding it with deterministic multi-scale detail.
        let coarse_detail = hash_noise(floor(world_position * 0.42));
        let fine_detail = hash_noise(floor(world_position * 1.35));
        let erosion = (coarse_detail - 0.5) * 0.075 + (fine_detail - 0.5) * 0.045;
        let density = smoothstep(0.055, 0.34, raw_density + erosion);
        if density < 0.015 { continue; }

        // Estimate the condensate boundary normal from the actual 3-D solver
        // texture. This gives each turret a lit crown and a shaded underside,
        // rather than the former uniform, height-only disc illumination.
        let gx = textureSampleLevel(cloud_density_texture, cloud_density_sampler, uv + vec3<f32>(texel.x, 0.0, 0.0), 0.0).r
            - textureSampleLevel(cloud_density_texture, cloud_density_sampler, uv - vec3<f32>(texel.x, 0.0, 0.0), 0.0).r;
        let gy = textureSampleLevel(cloud_density_texture, cloud_density_sampler, uv + vec3<f32>(0.0, texel.y, 0.0), 0.0).r
            - textureSampleLevel(cloud_density_texture, cloud_density_sampler, uv - vec3<f32>(0.0, texel.y, 0.0), 0.0).r;
        let gz = textureSampleLevel(cloud_density_texture, cloud_density_sampler, uv + vec3<f32>(0.0, 0.0, texel.z), 0.0).r
            - textureSampleLevel(cloud_density_texture, cloud_density_sampler, uv - vec3<f32>(0.0, 0.0, texel.z), 0.0).r;
        let normal = normalize(vec3<f32>(-gx, -gy, -gz) + vec3<f32>(0.0001, 0.0001, 0.0001));
        let sun_direction = normalize(vec3<f32>(-0.42, 0.78, 0.46));
        let crown_light = max(dot(normal, sun_direction), 0.0);
        let height = clamp(uv.y, 0.0, 1.0);
        let underside = mix(vec3<f32>(0.40, 0.47, 0.57), vec3<f32>(0.27, 0.32, 0.41), rain * 0.58);
        let sunlit_top = mix(vec3<f32>(0.98, 0.99, 1.0), vec3<f32>(0.78, 0.83, 0.90), rain * 0.25);
        let vertical_colour = mix(underside, sunlit_top, smoothstep(0.05, 0.95, height));
        let shaped_colour = mix(vertical_colour * 0.72, vertical_colour * 1.12, crown_light);
        let night_colour = vec3<f32>(0.065, 0.09, 0.14);
        let cloud_colour = mix(night_colour, shaped_colour, daylight);
        let wind_strength = clamp(length(volume_weather.xy), 0.0, 1.4);
        let illumination = (0.18 + 0.82 * daylight) * (0.72 + 0.28 * height)
            * mix(0.35, 1.0, sky_fill) * (1.0 + wind_strength * 0.025);
        let extinction = density * 0.78;
        let segment_alpha = 1.0 - exp(-extinction * step_length);
        let contribution = transmittance * segment_alpha;
        accumulated_light += cloud_colour * illumination * contribution;
        transmittance *= 1.0 - segment_alpha;
        if transmittance < 0.01 { break; }
    }

    let alpha = 1.0 - transmittance;
    if alpha < 0.004 { discard; }
    return vec4<f32>(accumulated_light / max(alpha, 0.001), alpha);
}
