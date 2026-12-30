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
@group(constants::MATERIAL_BIND_GROUP) @binding(6)
var<uniform> volume_motion: vec4<f32>;

const RAY_STEPS: u32 = 48u;

fn hash_noise(p: vec3<f32>) -> f32 {
    var q = fract(p * vec3<f32>(0.1031, 0.1030, 0.0973));
    q += dot(q, q.yxz + vec3<f32>(33.33, 33.33, 33.33));
    return fract((q.x + q.y) * q.z);
}

fn value_noise(p: vec3<f32>) -> f32 {
    let cell = floor(p);
    let f = fract(p);
    let u = f * f * (vec3<f32>(3.0) - 2.0 * f);
    let n000 = hash_noise(cell + vec3<f32>(0.0, 0.0, 0.0));
    let n100 = hash_noise(cell + vec3<f32>(1.0, 0.0, 0.0));
    let n010 = hash_noise(cell + vec3<f32>(0.0, 1.0, 0.0));
    let n110 = hash_noise(cell + vec3<f32>(1.0, 1.0, 0.0));
    let n001 = hash_noise(cell + vec3<f32>(0.0, 0.0, 1.0));
    let n101 = hash_noise(cell + vec3<f32>(1.0, 0.0, 1.0));
    let n011 = hash_noise(cell + vec3<f32>(0.0, 1.0, 1.0));
    let n111 = hash_noise(cell + vec3<f32>(1.0, 1.0, 1.0));
    let x00 = mix(n000, n100, u.x);
    let x10 = mix(n010, n110, u.x);
    let x01 = mix(n001, n101, u.x);
    let x11 = mix(n011, n111, u.x);
    return mix(mix(x00, x10, u.y), mix(x01, x11, u.y), u.z);
}

fn cloud_detail(p: vec3<f32>, elapsed: f32, wind: vec2<f32>) -> f32 {
    // One low-cost vector warp and two interpolated octaves retain organic
    // billow structure without multiplying software-renderer cost per ray step.
    let warp = vec3<f32>(
        hash_noise(p * 0.075 + vec3<f32>(13.1, 2.7, 8.4)),
        hash_noise(p * 0.075 + vec3<f32>(4.2, 17.3, 1.8)),
        hash_noise(p * 0.075 + vec3<f32>(9.7, 5.1, 19.2))
    ) - vec3<f32>(0.5);
    // Wind advects the billow field while low-amplitude, incommensurate
    // oscillations continuously reshape it between solver texture updates.
    let drift = vec3<f32>(wind.x, 0.0, wind.y) * elapsed * 0.055;
    let evolution = vec3<f32>(
        sin(elapsed * 0.31 + p.z * 0.13),
        sin(elapsed * 0.23 + p.x * 0.11),
        cos(elapsed * 0.27 + p.y * 0.12)
    ) * vec3<f32>(0.34, 0.20, 0.34);
    let q = p - drift + warp * 3.6 + evolution;
    let broad = value_noise(q * 0.26);
    let billow = value_noise(q * 0.72 + vec3<f32>(7.0, 3.0, 11.0));
    return broad * 0.48 + billow * 0.52;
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

        // Continuous 3-D value noise creates broad cauliflower lobes and
        // progressively finer edge breakup without the blocky cell-noise
        // erosion that made the previous volume resemble stacked discs.
        let detail = cloud_detail(world_position, volume_motion.z, volume_motion.xy);
        // Erosion is relative to the solver's condensate, not an absolute
        // density subtraction. An absolute noise offset can erase a physically
        // present low-density bridge merely because a noise octave is negative.
        // Scaling by raw_density retains weak condensate connectivity while
        // still breaking up the edges and lobes of dense cloud cores.
        let erosion = (detail - 0.5) * 0.42 * raw_density;
        let density = smoothstep(0.045, 0.36, raw_density + erosion)
            * mix(0.58, 1.32, detail);
        if density < 0.012 { continue; }

        let gx = textureSampleLevel(cloud_density_texture, cloud_density_sampler, uv + vec3<f32>(texel.x, 0.0, 0.0), 0.0).r
            - textureSampleLevel(cloud_density_texture, cloud_density_sampler, uv - vec3<f32>(texel.x, 0.0, 0.0), 0.0).r;
        let gy = textureSampleLevel(cloud_density_texture, cloud_density_sampler, uv + vec3<f32>(0.0, texel.y, 0.0), 0.0).r
            - textureSampleLevel(cloud_density_texture, cloud_density_sampler, uv - vec3<f32>(0.0, texel.y, 0.0), 0.0).r;
        let gz = textureSampleLevel(cloud_density_texture, cloud_density_sampler, uv + vec3<f32>(0.0, 0.0, texel.z), 0.0).r
            - textureSampleLevel(cloud_density_texture, cloud_density_sampler, uv - vec3<f32>(0.0, 0.0, texel.z), 0.0).r;
        let normal = normalize(vec3<f32>(-gx, -gy, -gz) + vec3<f32>(0.0001, 0.0001, 0.0001));
        let sun_direction = normalize(vec3<f32>(-0.42, 0.78, 0.46));
        let sun_cosine = dot(normal, sun_direction);
        let crown_light = max(sun_cosine, 0.0);
        let forward_scatter = pow(max(dot(-ray_direction, sun_direction), 0.0), 5.0);
        let height = clamp(uv.y, 0.0, 1.0);

        let cool_shadow = vec3<f32>(0.29, 0.37, 0.49);
        let warm_shadow = vec3<f32>(0.43, 0.43, 0.43);
        let underside = mix(cool_shadow, warm_shadow, daylight * 0.45);
        let sunlit_top = mix(vec3<f32>(0.98, 0.99, 1.0), vec3<f32>(1.0, 0.91, 0.78), (1.0 - sky_fill) * 0.28);
        let vertical_colour = mix(underside, sunlit_top, smoothstep(0.12, 0.88, height));
        let silver_lining = pow(crown_light, 2.4) * 0.34;
        let shaped_colour = vertical_colour * (0.70 + crown_light * 0.48 + forward_scatter * 0.32 + silver_lining);
        let storm_tint = vec3<f32>(0.48, 0.56, 0.68);
        let weather_colour = mix(shaped_colour, shaped_colour * storm_tint, rain * 0.52);
        let night_colour = vec3<f32>(0.045, 0.065, 0.105);
        let cloud_colour = mix(night_colour, weather_colour, daylight);
        let flash = clamp(volume_illumination.z, 0.0, 1.0);
        let flash_colour = mix(cloud_colour, vec3<f32>(0.92, 0.96, 1.0), flash);
        let illumination = (0.16 + 0.84 * daylight) * mix(0.42, 1.0, sky_fill) + flash * 1.8;
        let extinction = density * (0.92 + rain * 0.24);
        let segment_alpha = 1.0 - exp(-extinction * step_length * 0.78);
        let contribution = transmittance * segment_alpha;
        accumulated_light += flash_colour * illumination * contribution;
        transmittance *= 1.0 - segment_alpha;
        if transmittance < 0.01 { break; }
    }

    let alpha = 1.0 - transmittance;
    if alpha < 0.004 { discard; }
    return vec4<f32>(accumulated_light / max(alpha, 0.001), alpha);
}
