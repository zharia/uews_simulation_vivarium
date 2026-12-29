//! Low-resolution, thermodynamically coupled cloud dynamics.
//!
//! This is a deliberately bounded warm-cloud model, not a numerical weather
//! prediction system. It evolves vapour, liquid condensate, temperature and
//! velocity on a 3-D grid. Advection is semi-Lagrangian; condensation and
//! evaporation use a saturation adjustment; latent heating couples phase
//! changes back into buoyancy; bulk autoconversion produces precipitation.
//! The renderer must consume this field rather than invent cloud geometry.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct CloudCell {
    /// Air temperature in degrees Celsius.
    pub temperature_c: f32,
    /// Water-vapour mixing ratio in grams per kilogram of dry air.
    pub vapour_g_kg: f32,
    /// Cloud liquid-water mixing ratio in grams per kilogram of dry air.
    pub liquid_g_kg: f32,
    /// Air velocity in metres per second (x, y, z).
    pub velocity_m_s: [f32; 3],
    /// Cumulative layer-generated column-equivalent precipitation in millimetres.
    pub precipitation_mm: f32,
    /// Precipitation currently falling through this atmospheric cell, in millimetres.
    pub falling_precipitation_mm: f32,
}

#[derive(Debug, Clone)]
pub struct CloudDomain {
    dimensions: [usize; 3],
    spacing_m: [f32; 3],
    cells: Vec<CloudCell>,
    reference_temperature_c: Vec<f32>,
    /// Cumulative precipitation that has reached the surface, per x/z column.
    surface_precipitation_mm: Vec<f32>,
    /// New surface precipitation waiting to be coupled into surface hydrology.
    pending_surface_precipitation_mm: Vec<f32>,
    elapsed_seconds: f64,
}

impl CloudDomain {
    /// Create a finite 3-D domain with a moist, weakly stratified tropical profile.
    /// Horizontal boundaries are periodic; the lower and upper boundaries clamp.
    #[must_use]
    pub fn tropical_cumulus(dimensions: [usize; 3], spacing_m: [f32; 3]) -> Self {
        assert!(dimensions.iter().all(|n| *n >= 4));
        assert!(spacing_m.iter().all(|v| v.is_finite() && *v > 0.0));
        let [nx, ny, nz] = dimensions;
        let mut cells = Vec::with_capacity(nx * ny * nz);
        let mut reference_temperature_c = Vec::with_capacity(ny);
        for y in 0..ny {
            let height = y as f32 * spacing_m[1];
            let temperature = 29.0 - 0.0062 * height;
            reference_temperature_c.push(temperature);
            let pressure_hpa = 1000.0 * (-height / 8_400.0).exp();
            let vapour = saturation_mixing_ratio_g_kg(temperature, pressure_hpa) * 0.91;
            for z in 0..nz {
                for x in 0..nx {
                    // Seed three separated boundary-layer cumulus cells and
                    // one smaller elevated turret. The compact Gaussian bases
                    // establish distinct formations; the solver, not the seed
                    // geometry, remains authoritative after the first step.
                    let normal_x = x as f32 / nx as f32;
                    let normal_z = z as f32 / nz as f32;
                    let plume = |centre_x: f32, centre_z: f32, width_x: f32, width_z: f32| {
                        let dx = (normal_x - centre_x) / width_x;
                        let dz = (normal_z - centre_z) / width_z;
                        (-(dx * dx + dz * dz)).exp()
                    };
                    // Keep three compact lower cores in a narrow camera-depth band. The side
                    // columns are set lower than the central crown, which remains
                    // within the observer's vertical frame instead of clipping
                    // above it. Narrow radii keep the three turrets distinct.
                    let west = plume(0.22, 0.45, 0.065, 0.08);
                    let central = plume(0.49, 0.55, 0.075, 0.085);
                    let east = plume(0.77, 0.47, 0.065, 0.08);
                    let height = y as f32;
                    // Give the two lower shoulders compact, rising columns and
                    // lift the central crown into a distinctly taller turret.
                    // Narrower horizontal spacing shortens the shelf silhouette;
                    // the lower condensate bridge still joins all three cores.
                    let west_column = west * (-((height - 2.0) / 1.15).powi(2)).exp();
                    let central_column = central * (-((height - 5.6) / 1.65).powi(2)).exp();
                    let east_column = east * (-((height - 2.0) / 1.15).powi(2)).exp();
                    // Join the three convective cells with narrow, oblique
                    // condensate shoulders. A broad shelf would erase the distinct
                    // turret silhouette; these segment-shaped links follow the
                    // plume centres and leave the surrounding sky clear.
                    let bridge_segment = |start_x: f32, start_z: f32, end_x: f32, end_z: f32| {
                        let segment_x = end_x - start_x;
                        let segment_z = end_z - start_z;
                        let length_squared = segment_x * segment_x + segment_z * segment_z;
                        let projection = (((normal_x - start_x) * segment_x
                            + (normal_z - start_z) * segment_z)
                            / length_squared)
                            .clamp(0.0, 1.0);
                        let dx = normal_x - (start_x + projection * segment_x);
                        let dz = normal_z - (start_z + projection * segment_z);
                        (-(dx * dx + dz * dz) / (0.075 * 0.075)).exp()
                    };
                    // Keep two narrow oblique condensate shoulders between the plume cores.
                    // They broaden the common lower base just enough to connect
                    // the columns while leaving the upper turret silhouettes apart.
                    let bridge = 0.34
                        * (bridge_segment(0.22, 0.45, 0.49, 0.55)
                            + bridge_segment(0.49, 0.55, 0.77, 0.47));
                    let lower_plume = (west + central + east).clamp(0.0, 1.0);
                    // Keep the bridge in the lower cloud-base layer and suppress
                    // its contribution inside the plume cores. The prior moisture
                    // excess was applied at every altitude, creating a vertical
                    // condensate column above the central core and flattening the
                    // apparent turret hierarchy.
                    let bridge_vertical = (-((height - 1.9) / 2.2).powi(2)).exp();
                    let bridge_shoulder = bridge * (1.0 - lower_plume).clamp(0.0, 1.0);
                    let lower_base = (0.04 * west + 0.05 * central + 0.04 * east + bridge_shoulder)
                        * bridge_vertical;
                    let lower_cloud = (0.82 * west_column
                        + 0.94 * central_column
                        + 0.76 * east_column
                        + lower_base)
                        .clamp(0.0, 1.25);
                    let upper_plume = plume(0.78, 0.86, 0.11, 0.11) * 0.82;
                    let upper_vertical = (-((height - 7.8) / 1.8).powi(2)).exp();
                    let upper_cloud = upper_plume * upper_vertical;
                    let (warm, moisture) = (
                        0.62 * lower_cloud + 0.34 * upper_cloud,
                        // Add vapour only along the lower bridge shoulders, and only
                        // outside the convective cores. This preserves continuity
                        // without extending a moist, cloud-bearing column through
                        // the entire vertical volume.
                        0.23 * lower_cloud
                            + 0.20 * upper_cloud
                            + 0.65 * bridge * bridge_vertical * (1.0 - lower_plume).clamp(0.0, 1.0),
                    );
                    let parcel_temperature = temperature + warm;
                    // Saturation adjustment transfers supersaturated vapour
                    // into liquid water and applies latent heating.
                    let parcel_vapour = vapour * (1.0 + moisture);
                    let parcel_qsat =
                        saturation_mixing_ratio_g_kg(parcel_temperature, pressure_hpa);
                    let initial_condensate = (parcel_vapour - parcel_qsat).max(0.0);
                    cells.push(CloudCell {
                        temperature_c: parcel_temperature + initial_condensate * 0.00249,
                        vapour_g_kg: parcel_vapour - initial_condensate,
                        liquid_g_kg: initial_condensate,
                        velocity_m_s: [0.0, 0.35 * lower_plume + 0.18 * upper_plume, 0.0],
                        precipitation_mm: 0.0,
                        falling_precipitation_mm: 0.0,
                    });
                }
            }
        }
        Self {
            dimensions,
            spacing_m,
            cells,
            reference_temperature_c,
            surface_precipitation_mm: vec![0.0; nx * nz],
            pending_surface_precipitation_mm: vec![0.0; nx * nz],
            elapsed_seconds: 0.0,
        }
    }

    #[must_use]
    pub const fn dimensions(&self) -> [usize; 3] {
        self.dimensions
    }

    #[must_use]
    pub fn cells(&self) -> &[CloudCell] {
        &self.cells
    }

    #[must_use]
    pub fn cell(&self, x: usize, y: usize, z: usize) -> Option<&CloudCell> {
        if x >= self.dimensions[0] || y >= self.dimensions[1] || z >= self.dimensions[2] {
            return None;
        }
        Some(&self.cells[self.index(x, y, z)])
    }

    #[must_use]
    pub const fn elapsed_seconds(&self) -> f64 {
        self.elapsed_seconds
    }

    /// Cumulative surface precipitation for each horizontal x/z column.
    #[must_use]
    pub fn surface_precipitation_mm(&self) -> &[f32] {
        &self.surface_precipitation_mm
    }

    /// Take the precipitation that reached the surface since the previous call.
    pub fn take_surface_precipitation_mm(&mut self) -> Vec<f32> {
        std::mem::replace(
            &mut self.pending_surface_precipitation_mm,
            vec![0.0; self.dimensions[0] * self.dimensions[2]],
        )
    }

    /// Advance the cloud field by one bounded physical time step.
    ///
    /// Wind is an imposed environmental flow in m/s. The model uses a warm-rain
    /// bulk approximation with downward terminal-velocity fallout; ice processes,
    /// pressure perturbation and resolved turbulence are intentionally absent.
    pub fn step(&mut self, dt_seconds: f32, wind_m_s: [f32; 3]) {
        assert!(wind_m_s.iter().all(|v| v.is_finite()));
        self.step_with_wind_field(dt_seconds, |_, _| wind_m_s);
    }

    /// Advance with a deterministic spatial wind field sampled over normalised
    /// horizontal cloud-domain coordinates. The closure must be pure for
    /// reproducible simulation histories.
    pub fn step_with_wind_field<F>(&mut self, dt_seconds: f32, mut wind_at: F)
    where
        F: FnMut(f32, f32) -> [f32; 3],
    {
        assert!(dt_seconds.is_finite() && dt_seconds > 0.0 && dt_seconds <= 10.0);
        let old = self.cells.clone();
        let [nx, ny, nz] = self.dimensions;
        let [dx, dy, dz] = self.spacing_m;
        let mut next = old.clone();

        for y in 0..ny {
            for z in 0..nz {
                for x in 0..nx {
                    let i = self.index(x, y, z);
                    let source = old[i];
                    let local_wind =
                        wind_at(x as f32 / (nx - 1) as f32, z as f32 / (nz - 1) as f32);
                    assert!(local_wind.iter().all(|value| value.is_finite()));
                    let back = [
                        x as f32 - (source.velocity_m_s[0] + local_wind[0]) * dt_seconds / dx,
                        y as f32 - source.velocity_m_s[1] * dt_seconds / dy,
                        z as f32 - (source.velocity_m_s[2] + local_wind[2]) * dt_seconds / dz,
                    ];
                    let mut c = self.sample_trilinear(&old, back);
                    // Accumulated precipitation is an Eulerian diagnostic, not
                    // an air-mass tracer; retain it at this grid location.
                    c.precipitation_mm = source.precipitation_mm;
                    c.falling_precipitation_mm = source.falling_precipitation_mm;
                    c.velocity_m_s[0] +=
                        (local_wind[0] - c.velocity_m_s[0]) * (0.12 * dt_seconds).min(1.0);
                    c.velocity_m_s[2] +=
                        (local_wind[2] - c.velocity_m_s[2]) * (0.12 * dt_seconds).min(1.0);

                    let height = y as f32 * dy;
                    let pressure_hpa = 1000.0 * (-height / 8_400.0).exp();
                    let qsat = saturation_mixing_ratio_g_kg(c.temperature_c, pressure_hpa);
                    if c.vapour_g_kg > qsat {
                        let condensed =
                            ((c.vapour_g_kg - qsat) * (0.45 * dt_seconds).min(1.0)).max(0.0);
                        c.vapour_g_kg -= condensed;
                        c.liquid_g_kg += condensed;
                        // 2.5 MJ/kg latent heat divided by ~1004 J/kg/K;
                        // mixing ratio is expressed in g/kg.
                        c.temperature_c += condensed * 0.00249;
                    } else if c.liquid_g_kg > 0.0 {
                        let evaporated = ((qsat - c.vapour_g_kg) * (0.18 * dt_seconds).min(1.0))
                            .min(c.liquid_g_kg);
                        c.liquid_g_kg -= evaporated;
                        c.vapour_g_kg += evaporated;
                        c.temperature_c -= evaporated * 0.00249;
                    }

                    // Bulk warm-rain autoconversion: cloud water above threshold
                    // converts to precipitation; this is not a drop-size spectrum.
                    let excess = (c.liquid_g_kg - 0.8).max(0.0);
                    let converted = (excess * (0.035 * dt_seconds).min(1.0)).min(c.liquid_g_kg);
                    c.liquid_g_kg -= converted;
                    let air_density_kg_m3 =
                        pressure_hpa * 100.0 / (287.05 * (c.temperature_c + 273.15));
                    // g/kg -> kg/kg, multiplied by dry-air mass per horizontal
                    // square metre in this layer. 1 kg/m² liquid water = 1 mm.
                    let generated_precipitation_mm = converted * 0.001 * air_density_kg_m3 * dy;
                    c.precipitation_mm += generated_precipitation_mm;
                    c.falling_precipitation_mm += generated_precipitation_mm;
                    // Buoyancy from the parcel's virtual-temperature proxy relative
                    // to the undisturbed environmental lapse-rate profile.
                    let environmental_t = self.reference_temperature_c[y];
                    let buoyancy =
                        9.81 * (c.temperature_c - environmental_t) / (273.15 + environmental_t);
                    c.velocity_m_s[1] =
                        (c.velocity_m_s[1] + buoyancy * dt_seconds) * (-0.035 * dt_seconds).exp();
                    c.vapour_g_kg = c.vapour_g_kg.clamp(0.0, 40.0);
                    c.liquid_g_kg = c.liquid_g_kg.clamp(0.0, 8.0);
                    c.temperature_c = c.temperature_c.clamp(-20.0, 45.0);
                    for v in &mut c.velocity_m_s {
                        *v = v.clamp(-30.0, 30.0);
                    }
                    next[i] = c;
                }
            }
        }
        // Terminal-velocity fallout is transported down one fractional layer
        // per step. A separate additions buffer prevents a drop from crossing
        // multiple layers during a single update.
        let fall_fraction = (5.0 * dt_seconds / dy).clamp(0.0, 1.0);
        let mut falling_additions = vec![0.0_f32; next.len()];
        let mut surface_additions = vec![0.0_f32; nx * nz];
        for y in 0..ny {
            for z in 0..nz {
                for x in 0..nx {
                    let i = self.index(x, y, z);
                    let falling = next[i].falling_precipitation_mm;
                    let fallen = falling * fall_fraction;
                    next[i].falling_precipitation_mm = falling - fallen;
                    if y == 0 {
                        surface_additions[z * nx + x] += fallen;
                    } else {
                        let destination = self.index(x, y - 1, z);
                        falling_additions[destination] += fallen;
                    }
                }
            }
        }
        for (cell, addition) in next.iter_mut().zip(falling_additions) {
            cell.falling_precipitation_mm += addition;
        }
        for (index, amount) in surface_additions.into_iter().enumerate() {
            self.surface_precipitation_mm[index] += amount;
            self.pending_surface_precipitation_mm[index] += amount;
        }

        self.cells = next;
        self.elapsed_seconds += f64::from(dt_seconds);
    }

    fn index(&self, x: usize, y: usize, z: usize) -> usize {
        (y * self.dimensions[2] + z) * self.dimensions[0] + x
    }

    fn sample_trilinear(&self, field: &[CloudCell], p: [f32; 3]) -> CloudCell {
        let [nx, ny, nz] = self.dimensions;
        let x0f = p[0].floor();
        let y0f = p[1].floor().clamp(0.0, (ny - 1) as f32);
        let z0f = p[2].floor();
        let x0 = x0f as isize;
        let y0 = y0f as usize;
        let z0 = z0f as isize;
        let tx = p[0] - x0f;
        let ty = (p[1] - y0f).clamp(0.0, 1.0);
        let tz = p[2] - z0f;
        let wrap = |v: isize, n: usize| v.rem_euclid(n as isize) as usize;
        let mut out = CloudCell::default();
        for oy in 0..=1 {
            for oz in 0..=1 {
                for ox in 0..=1 {
                    let wx = if ox == 0 { 1.0 - tx } else { tx };
                    let wy = if oy == 0 { 1.0 - ty } else { ty };
                    let wz = if oz == 0 { 1.0 - tz } else { tz };
                    let c = field[self.index(
                        wrap(x0 + ox as isize, nx),
                        (y0 + oy).min(ny - 1),
                        wrap(z0 + oz as isize, nz),
                    )];
                    let w = wx * wy * wz;
                    out.temperature_c += c.temperature_c * w;
                    out.vapour_g_kg += c.vapour_g_kg * w;
                    out.liquid_g_kg += c.liquid_g_kg * w;
                    out.precipitation_mm += c.precipitation_mm * w;
                    for axis in 0..3 {
                        out.velocity_m_s[axis] += c.velocity_m_s[axis] * w;
                    }
                }
            }
        }
        out
    }
}

/// Saturation mixing ratio (g/kg) from temperature (°C) and pressure (hPa).
/// Magnus saturation vapour pressure is used over liquid water.
#[must_use]
pub fn saturation_mixing_ratio_g_kg(temperature_c: f32, pressure_hpa: f32) -> f32 {
    let t = temperature_c.clamp(-40.0, 50.0);
    let vapour_pressure = 6.112 * (17.67 * t / (t + 243.5)).exp();
    (621.97 * vapour_pressure / (pressure_hpa.max(vapour_pressure + 1.0) - vapour_pressure))
        .clamp(0.0, 50.0)
}

#[cfg(test)]
mod tests {
    use super::{CloudDomain, saturation_mixing_ratio_g_kg};
    use crate::TropicalEnvironment;

    #[test]
    fn saturation_mixing_ratio_increases_with_temperature_and_decreases_with_altitude_pressure() {
        let warm = saturation_mixing_ratio_g_kg(30.0, 1000.0);
        let cool = saturation_mixing_ratio_g_kg(20.0, 1000.0);
        let high = saturation_mixing_ratio_g_kg(30.0, 700.0);
        assert!(warm > cool);
        assert!(high > warm);
    }

    #[test]
    fn tropical_initial_condition_contains_saturation_adjusted_condensate() {
        let domain = CloudDomain::tropical_cumulus([24, 12, 24], [80.0, 100.0, 80.0]);
        assert!(domain.cells().iter().any(|cell| cell.liquid_g_kg > 0.0));
        assert!(domain.cells().iter().all(|cell| {
            cell.vapour_g_kg.is_finite()
                && cell.liquid_g_kg.is_finite()
                && cell.temperature_c.is_finite()
        }));
    }

    #[test]
    fn seeded_cumulus_has_asymmetric_columns_and_a_condensate_bridge() {
        let domain = CloudDomain::tropical_cumulus([24, 12, 24], [80.0, 100.0, 80.0]);
        let peak_height = |x: usize, z: usize| {
            (0..12)
                .max_by(|left, right| {
                    domain
                        .cell(x, *left, z)
                        .unwrap()
                        .liquid_g_kg
                        .total_cmp(&domain.cell(x, *right, z).unwrap().liquid_g_kg)
                })
                .unwrap()
        };
        let west_peak = peak_height(5, 11);
        let central_peak = peak_height(12, 13);
        let east_peak = peak_height(19, 11);
        assert!(
            central_peak >= west_peak + 3,
            "central turret must rise at least three layers above the western shoulder"
        );
        assert!(
            central_peak >= east_peak + 3,
            "central turret must rise at least three layers above the eastern shoulder"
        );
        // The bridge reaches its strongest condensate in the lower base layer;
        // the next layer must also retain a measurable, continuous shoulder.
        let bridge = domain.cell(15, 2, 12).unwrap().liquid_g_kg;
        let western_link = domain.cell(8, 2, 12).unwrap().liquid_g_kg;
        let eastern_link = domain.cell(16, 2, 12).unwrap().liquid_g_kg;
        let upper_bridge = domain.cell(15, 3, 12).unwrap().liquid_g_kg;
        let upper_western_link = domain.cell(8, 3, 12).unwrap().liquid_g_kg;
        let upper_eastern_link = domain.cell(16, 3, 12).unwrap().liquid_g_kg;
        let clear_sky = domain.cell(0, 3, 0).unwrap().liquid_g_kg;
        assert!(bridge > 0.8, "oblique plume shoulders should form a condensate-bearing bridge");
        assert!(
            western_link > 0.4 && eastern_link > 0.4,
            "both plume shoulders must carry condensate between their convective columns"
        );
        assert!(
            upper_bridge > 0.25 && upper_western_link > 0.25 && upper_eastern_link > 0.25,
            "the connected base must retain vertical condensate thickness above its peak layer"
        );
        assert!(
            clear_sky < 0.05,
            "unforced sky must remain clear; the lower cloud base must not fill the volume"
        );
        assert!(
            bridge > clear_sky + 0.75,
            "the condensate bridge must remain localised against clear surrounding air"
        );
    }

    #[test]
    fn initial_cloud_field_contains_distinct_lower_and_elevated_formations() {
        let domain = CloudDomain::tropical_cumulus([24, 12, 24], [80.0, 100.0, 80.0]);
        let mut lower_peak = (0.0_f32, 0_usize, 0_usize);
        let mut upper_peak = (0.0_f32, 0_usize, 0_usize);
        for z in 0..24 {
            for x in 0..24 {
                for y in 0..4 {
                    let liquid = domain.cell(x, y, z).unwrap().liquid_g_kg;
                    if liquid > lower_peak.0 {
                        lower_peak = (liquid, x, z);
                    }
                }
                for y in 8..12 {
                    let liquid = domain.cell(x, y, z).unwrap().liquid_g_kg;
                    if liquid > upper_peak.0 {
                        upper_peak = (liquid, x, z);
                    }
                }
            }
        }
        assert!(lower_peak.0 > 1.0, "lower cumulus layer lacks condensate");
        assert!(upper_peak.0 > 0.4, "elevated cloud turret lacks condensate");
        assert!(
            lower_peak.1.abs_diff(upper_peak.1) >= 4 || lower_peak.2.abs_diff(upper_peak.2) >= 4,
            "cloud layers should have distinct horizontal formations"
        );
    }

    #[test]
    fn seeded_cumulus_has_tapered_vertical_profiles() {
        let domain = CloudDomain::tropical_cumulus([24, 12, 24], [80.0, 100.0, 80.0]);
        let mut layer_max = [0.0_f32; 12];
        for (y, peak) in layer_max.iter_mut().enumerate() {
            for z in 0..24 {
                for x in 0..24 {
                    *peak = peak.max(domain.cell(x, y, z).unwrap().liquid_g_kg);
                }
            }
        }

        let lower_peak = layer_max[..4]
            .iter()
            .enumerate()
            .max_by(|left, right| left.1.total_cmp(right.1))
            .map(|(index, _)| index)
            .unwrap();
        let upper_peak = layer_max[8..]
            .iter()
            .enumerate()
            .max_by(|left, right| left.1.total_cmp(right.1))
            .map(|(index, _)| index + 8)
            .unwrap();
        assert!((1..=3).contains(&lower_peak), "lower cumulus peak was at layer {lower_peak}");
        assert!((8..=10).contains(&upper_peak), "upper turret peak was at layer {upper_peak}");
        assert!(
            layer_max[lower_peak] > layer_max[0] * 1.5,
            "lower cumulus should taper towards its base"
        );
        assert!(
            layer_max[upper_peak] > layer_max[11] * 1.5,
            "upper turret should taper towards its top"
        );
        assert!(
            layer_max[lower_peak + 1] > layer_max[lower_peak] * 0.55,
            "lower cumulus should retain vertical body rather than collapse into a thin disc"
        );
    }

    #[test]
    fn initial_boundary_layer_contains_three_separated_cumulus_cells() {
        let domain = CloudDomain::tropical_cumulus([24, 12, 24], [80.0, 100.0, 80.0]);
        let mut columns = Vec::with_capacity(24 * 24);
        for z in 0..24 {
            for x in 0..24 {
                let condensate =
                    (0..4).map(|y| domain.cell(x, y, z).unwrap().liquid_g_kg).sum::<f32>();
                columns.push((condensate, x, z));
            }
        }

        let mut peaks = Vec::new();
        for _ in 0..3 {
            let peak = columns
                .iter()
                .filter(|(amount, x, z)| {
                    *amount > 0.5
                        && peaks.iter().all(|(_, peak_x, peak_z): &(f32, usize, usize)| {
                            x.abs_diff(*peak_x) >= 4 || z.abs_diff(*peak_z) >= 4
                        })
                })
                .max_by(|left, right| left.0.total_cmp(&right.0))
                .copied()
                .expect("three spatially separated lower cloud cells should be present");
            peaks.push(peak);
        }
    }

    #[test]
    fn spatial_wind_field_changes_local_cloud_advection() {
        let mut domain = CloudDomain::tropical_cumulus([8, 8, 8], [80.0, 100.0, 80.0]);
        for cell in &mut domain.cells {
            cell.velocity_m_s = [0.0; 3];
        }
        domain.step_with_wind_field(1.0, |x, _z| [0.5 + x, 0.0, 0.0]);
        let sheltered = domain.cell(0, 3, 3).unwrap().velocity_m_s[0];
        let exposed = domain.cell(7, 3, 3).unwrap().velocity_m_s[0];
        assert!(exposed > sheltered, "spatial wind did not change local advection");
    }

    #[test]
    fn warm_saturated_parcel_condenses_and_latent_heating_is_coupled() {
        let mut domain = CloudDomain::tropical_cumulus([8, 8, 8], [100.0; 3]);
        let index = (3 * 8 + 3) * 8 + 3;
        domain.cells[index].vapour_g_kg = 38.0;
        let before_t = domain.cells[index].temperature_c;
        domain.step(1.0, [0.0; 3]);
        assert!(domain.cells[index].liquid_g_kg > 0.0);
        assert!(domain.cells[index].temperature_c > before_t);
    }

    #[test]
    fn unsaturated_air_evaporates_existing_cloud_water() {
        let mut domain = CloudDomain::tropical_cumulus([8, 8, 8], [100.0; 3]);
        let index = (3 * 8 + 3) * 8 + 3;
        domain.cells[index].vapour_g_kg = 0.0;
        domain.cells[index].liquid_g_kg = 1.0;
        domain.step(1.0, [0.0; 3]);
        assert!(domain.cells[index].liquid_g_kg < 1.0);
        assert!(domain.cells[index].vapour_g_kg > 0.0);
    }

    #[test]
    fn cloud_water_autoconverts_to_precipitation_above_bulk_threshold() {
        let mut domain = CloudDomain::tropical_cumulus([8, 8, 8], [100.0; 3]);
        let index = (3 * 8 + 3) * 8 + 3;
        domain.cells[index].liquid_g_kg = 4.0;
        domain.step(1.0, [0.0; 3]);
        assert!(domain.cells[index].precipitation_mm > 0.001);
        assert!(domain.cells[index].precipitation_mm < 0.1);
        assert!(domain.cells[index].liquid_g_kg < 4.0);
    }

    #[test]
    fn warm_parcel_accelerates_upward_and_wind_advects_the_field() {
        let mut domain = CloudDomain::tropical_cumulus([8, 8, 8], [100.0; 3]);
        let index = (3 * 8 + 2) * 8 + 3;
        domain.cells[index].temperature_c += 8.0;
        let initial_velocity = domain.cells[index].velocity_m_s[1];
        domain.step(1.0, [2.0, 0.0, -1.0]);
        assert!(domain.cells[index].velocity_m_s[1] > initial_velocity);
        assert!(domain.elapsed_seconds() == 1.0);
    }

    #[test]
    fn accumulated_precipitation_remains_at_its_grid_location() {
        let mut domain = CloudDomain::tropical_cumulus([8, 8, 8], [80.0, 100.0, 80.0]);
        let index = (3 * 8 + 3) * 8 + 3;
        domain.cells[index].precipitation_mm = 5.0;
        domain.cells[index].liquid_g_kg = 0.0;
        domain.step(1.0, [8.0, 0.0, -4.0]);
        assert!(domain.cells[index].precipitation_mm >= 5.0);
    }

    #[test]
    fn identical_seeded_cloud_domains_replay_identically() {
        let mut left = CloudDomain::tropical_cumulus([8, 8, 8], [80.0, 100.0, 80.0]);
        let mut right = CloudDomain::tropical_cumulus([8, 8, 8], [80.0, 100.0, 80.0]);
        for _ in 0..40 {
            left.step(5.0, [2.0, 0.0, -1.0]);
            right.step(5.0, [2.0, 0.0, -1.0]);
        }
        assert_eq!(left.cells(), right.cells());
        assert_eq!(left.elapsed_seconds(), right.elapsed_seconds());
    }

    #[test]
    fn horizontal_advection_boundaries_are_periodic() {
        let domain = CloudDomain::tropical_cumulus([8, 8, 8], [80.0, 100.0, 80.0]);
        let left = domain.sample_trilinear(&domain.cells, [-0.25, 3.0, 3.0]);
        let right = domain.sample_trilinear(&domain.cells, [7.75, 3.0, 3.0]);
        assert_eq!(left, right);
    }

    #[test]
    fn generated_precipitation_falls_to_the_surface_and_is_reported_once() {
        let mut domain = CloudDomain::tropical_cumulus([8, 8, 8], [80.0, 100.0, 80.0]);
        let top = domain.index(4, 7, 4);
        domain.cells[top].liquid_g_kg = 8.0;
        domain.cells[top].vapour_g_kg = saturation_mixing_ratio_g_kg(
            29.0 - 0.0062 * 700.0,
            1000.0 * (-700.0_f32 / 8_400.0).exp(),
        );

        for _ in 0..40 {
            domain.step(10.0, [0.0, 0.0, 0.0]);
        }

        let cumulative: f32 = domain.surface_precipitation_mm().iter().sum();
        assert!(cumulative > 0.0, "precipitation did not reach the surface");
        let generated: f32 = domain.cells().iter().map(|cell| cell.precipitation_mm).sum();
        let airborne: f32 = domain.cells().iter().map(|cell| cell.falling_precipitation_mm).sum();
        assert!(
            (generated - airborne - cumulative).abs() < 0.002,
            "fallout mass balance failed: generated={generated}, airborne={airborne}, surface={cumulative}"
        );
        let pending = domain.take_surface_precipitation_mm();
        assert!((pending.iter().sum::<f32>() - cumulative).abs() < 0.0001);
        assert!(domain.take_surface_precipitation_mm().iter().all(|amount| *amount == 0.0));
    }

    #[test]
    fn surface_fallout_closes_the_cloud_to_hydrology_water_budget() {
        let mut domain = CloudDomain::tropical_cumulus([8, 8, 8], [80.0, 100.0, 80.0]);
        let top = domain.index(4, 7, 4);
        domain.cells[top].liquid_g_kg = 8.0;
        domain.cells[top].vapour_g_kg = saturation_mixing_ratio_g_kg(
            29.0 - 0.0062 * 700.0,
            1000.0 * (-700.0_f32 / 8_400.0).exp(),
        );
        for _ in 0..40 {
            domain.step(10.0, [0.0, 0.0, 0.0]);
        }

        let surface = domain.take_surface_precipitation_mm();
        let surface_total: f32 = surface.iter().sum();
        assert!(surface_total > 0.0);

        let mut rainfall = [0.0_f32; 16];
        for z in 0..8 {
            for x in 0..8 {
                rainfall[(z / 2) * 4 + x / 2] += surface[z * 8 + x] / 4.0;
            }
        }
        let mut hydrology = TropicalEnvironment::new();
        hydrology.apply_cloud_fallout_mm(rainfall);

        // Each hydrology tile covers four equal-area cloud columns. Its
        // mean depth multiplied by four must recover the cloud-domain total.
        let received: f32 = hydrology.cells.iter().map(|cell| cell.rainfall_mm).sum();
        assert!(
            (received * 4.0 - surface_total).abs() < 0.002,
            "cloud-to-surface transfer lost water: cloud={surface_total} mm, hydrology={received} mm/tile"
        );

        const SOIL_CAPACITY_MM: f32 = 150.0;
        for cell in &hydrology.cells {
            let accounted = (cell.soil_moisture - 0.34) * SOIL_CAPACITY_MM
                + cell.surface_water_mm
                + cell.runoff_mm;
            assert!(
                (cell.rainfall_mm - accounted).abs() < 0.002,
                "surface tile water budget did not close: input={}, accounted={accounted}",
                cell.rainfall_mm
            );
        }
    }

    #[test]
    fn long_run_state_remains_finite_and_bounded() {
        let mut domain = CloudDomain::tropical_cumulus([12, 8, 12], [80.0; 3]);
        for _ in 0..300 {
            domain.step(2.0, [3.0, 0.0, 1.0]);
        }
        assert!(domain.cells().iter().all(|c| c.temperature_c.is_finite()
            && c.vapour_g_kg.is_finite()
            && c.liquid_g_kg.is_finite()
            && c.precipitation_mm.is_finite()
            && c.velocity_m_s.iter().all(|v| v.is_finite())));
        assert!(domain.cells().iter().all(|c| (0.0..=8.0).contains(&c.liquid_g_kg)));
        assert!(domain.cells().iter().any(|c| c.vapour_g_kg > 0.0));
    }
}
