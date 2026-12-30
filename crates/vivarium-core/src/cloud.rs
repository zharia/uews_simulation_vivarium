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
            let vapour = saturation_mixing_ratio_g_kg(temperature, pressure_hpa) * 0.92;
            for z in 0..nz {
                for x in 0..nx {
                    // Seed a weakly perturbed, moist tropical boundary layer rather
                    // than authored cloud columns. Smooth overlapping horizontal
                    // modes create local thermodynamic variation; buoyancy,
                    // condensation and advection determine the formations.
                    let normal_x = x as f32 / nx as f32;
                    let normal_z = z as f32 / nz as f32;
                    let broad = ((normal_x * std::f32::consts::TAU * 1.7
                        + (normal_z * std::f32::consts::TAU * 1.3).cos())
                    .sin()
                        + (normal_z * std::f32::consts::TAU * 1.9
                            - normal_x * std::f32::consts::TAU * 0.7)
                            .cos())
                        * 0.25;
                    let fine = ((normal_x * 3.1 + normal_z * 2.7) * std::f32::consts::TAU
                        + (normal_z * std::f32::consts::TAU * 2.3).cos())
                    .sin()
                        * 0.5;
                    let perturbation = (broad * 0.72 + fine * 0.28).clamp(-1.0, 1.0);
                    let convective_potential = (0.5 + perturbation * 0.5).clamp(0.0, 1.0);
                    let boundary_layer = (-((height - 260.0) / 360.0).powi(2)).exp();
                    let thermal_buoyancy = boundary_layer * (0.08 + 0.26 * convective_potential);
                    let moisture_anomaly = boundary_layer * (0.01 + 0.20 * convective_potential);
                    let parcel_temperature = temperature + thermal_buoyancy;
                    let parcel_vapour = vapour * (1.0 + moisture_anomaly);
                    let parcel_qsat =
                        saturation_mixing_ratio_g_kg(parcel_temperature, pressure_hpa);
                    let initial_condensate = (parcel_vapour - parcel_qsat).max(0.0);
                    cells.push(CloudCell {
                        temperature_c: parcel_temperature + initial_condensate * 0.00249,
                        vapour_g_kg: parcel_vapour - initial_condensate,
                        liquid_g_kg: initial_condensate,
                        velocity_m_s: [
                            0.0,
                            0.06 + 0.45 * convective_potential * boundary_layer,
                            0.0,
                        ],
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
        // Bounded turbulent scalar mixing softens sharp condensate/moisture
        // gradients between advective solver steps. Pairwise diffusion is
        // conservative (periodic horizontal boundaries, no-flux vertical
        // boundaries) and deliberately remains sub-grid rather than resolving
        // turbulence.
        diffuse_cloud_scalars(&mut next, self.dimensions, self.spacing_m, dt_seconds);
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


/// Apply a stable, conservative low-resolution turbulent-mixing approximation
/// to thermodynamic scalars and momentum. Precipitation diagnostics are not
/// diffused: they are Eulerian accumulators/fallout state, not air tracers.
fn diffuse_cloud_scalars(
    cells: &mut [CloudCell],
    dimensions: [usize; 3],
    spacing_m: [f32; 3],
    dt_seconds: f32,
) {
    const EFFECTIVE_DIFFUSIVITY_M2_S: f32 = 12.0;
    let [nx, ny, nz] = dimensions;
    let [dx, dy, dz] = spacing_m;
    let coefficients = [
        EFFECTIVE_DIFFUSIVITY_M2_S * dt_seconds / (dx * dx),
        EFFECTIVE_DIFFUSIVITY_M2_S * dt_seconds / (dy * dy),
        EFFECTIVE_DIFFUSIVITY_M2_S * dt_seconds / (dz * dz),
    ];
    // The explicit six-neighbour stencil is stable for the bounded 10 s step
    // and current 80–100 m cells (sum of directional coefficients < 0.05).
    let source = cells.to_vec();
    let index = |x: usize, y: usize, z: usize| (y * nz + z) * nx + x;
    let wrap = |v: isize, n: usize| v.rem_euclid(n as isize) as usize;
    for y in 0..ny {
        for z in 0..nz {
            for x in 0..nx {
                let i = index(x, y, z);
                let centre = source[i];
                let neighbours = [
                    source[index(wrap(x as isize - 1, nx), y, z)],
                    source[index(wrap(x as isize + 1, nx), y, z)],
                    source[index(x, y.saturating_sub(1), z)],
                    source[index(x, (y + 1).min(ny - 1), z)],
                    source[index(x, y, wrap(z as isize - 1, nz))],
                    source[index(x, y, wrap(z as isize + 1, nz))],
                ];
                let diffuse = |value: f32, low_x: f32, high_x: f32, low_y: f32,
                               high_y: f32, low_z: f32, high_z: f32| {
                    value
                        + coefficients[0] * (low_x + high_x - 2.0 * value)
                        + coefficients[1] * (low_y + high_y - 2.0 * value)
                        + coefficients[2] * (low_z + high_z - 2.0 * value)
                };
                let target = &mut cells[i];
                target.vapour_g_kg = diffuse(
                    centre.vapour_g_kg,
                    neighbours[0].vapour_g_kg,
                    neighbours[1].vapour_g_kg,
                    neighbours[2].vapour_g_kg,
                    neighbours[3].vapour_g_kg,
                    neighbours[4].vapour_g_kg,
                    neighbours[5].vapour_g_kg,
                ).max(0.0);
                target.liquid_g_kg = diffuse(
                    centre.liquid_g_kg,
                    neighbours[0].liquid_g_kg,
                    neighbours[1].liquid_g_kg,
                    neighbours[2].liquid_g_kg,
                    neighbours[3].liquid_g_kg,
                    neighbours[4].liquid_g_kg,
                    neighbours[5].liquid_g_kg,
                ).max(0.0);
                target.temperature_c = diffuse(
                    centre.temperature_c,
                    neighbours[0].temperature_c,
                    neighbours[1].temperature_c,
                    neighbours[2].temperature_c,
                    neighbours[3].temperature_c,
                    neighbours[4].temperature_c,
                    neighbours[5].temperature_c,
                );
                for axis in 0..3 {
                    target.velocity_m_s[axis] = diffuse(
                        centre.velocity_m_s[axis],
                        neighbours[0].velocity_m_s[axis],
                        neighbours[1].velocity_m_s[axis],
                        neighbours[2].velocity_m_s[axis],
                        neighbours[3].velocity_m_s[axis],
                        neighbours[4].velocity_m_s[axis],
                        neighbours[5].velocity_m_s[axis],
                    );
                }
            }
        }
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
    fn turbulent_mixing_smooths_cloud_edges_without_losing_column_water() {
        use super::{CloudCell, diffuse_cloud_scalars};

        let dimensions = [6, 5, 6];
        let mut cells = vec![CloudCell::default(); dimensions.iter().product()];
        let index = |x: usize, y: usize, z: usize| {
            (y * dimensions[2] + z) * dimensions[0] + x
        };
        cells[index(3, 2, 3)].liquid_g_kg = 1.0;
        cells[index(3, 2, 3)].vapour_g_kg = 8.0;
        let initial_liquid: f32 = cells.iter().map(|cell| cell.liquid_g_kg).sum();
        let initial_vapour: f32 = cells.iter().map(|cell| cell.vapour_g_kg).sum();

        diffuse_cloud_scalars(&mut cells, dimensions, [80.0, 100.0, 80.0], 10.0);

        assert!(cells[index(2, 2, 3)].liquid_g_kg > 0.0);
        assert!(cells[index(3, 2, 3)].liquid_g_kg < 1.0);
        let final_liquid: f32 = cells.iter().map(|cell| cell.liquid_g_kg).sum();
        let final_vapour: f32 = cells.iter().map(|cell| cell.vapour_g_kg).sum();
        assert!((final_liquid - initial_liquid).abs() < 1.0e-5);
        assert!((final_vapour - initial_vapour).abs() < 1.0e-4);
    }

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
    fn initial_condensate_is_irregular_and_spatially_localised() {
        let domain = CloudDomain::tropical_cumulus([24, 12, 24], [80.0, 100.0, 80.0]);
        let [nx, ny, nz] = domain.dimensions();
        let mut column_water = vec![0.0_f32; nx * nz];
        for z in 0..nz {
            for x in 0..nx {
                for y in 0..ny {
                    column_water[z * nx + x] += domain.cell(x, y, z).unwrap().liquid_g_kg;
                }
            }
        }
        let maximum = column_water.iter().copied().fold(0.0_f32, f32::max);
        let minimum = column_water.iter().copied().fold(f32::INFINITY, f32::min);
        let cloudy_columns = column_water.iter().filter(|value| **value > 0.1).count();
        assert!(maximum > 0.5, "moist boundary-layer perturbations must produce condensate");
        assert!(minimum < 0.01, "the initial atmosphere must retain clear-air columns");
        assert!(
            cloudy_columns > nx * nz / 12 && cloudy_columns < nx * nz * 3 / 4,
            "initial condensate should be spatially varied, not a uniform cloud sheet: {cloudy_columns}"
        );
    }

    #[test]
    fn initial_condensate_is_concentrated_in_the_boundary_layer() {
        let domain = CloudDomain::tropical_cumulus([24, 12, 24], [80.0, 100.0, 80.0]);
        let [nx, ny, nz] = domain.dimensions();
        let mut layer_max = vec![0.0_f32; ny];
        for (y, peak) in layer_max.iter_mut().enumerate() {
            for z in 0..nz {
                for x in 0..nx {
                    *peak = peak.max(domain.cell(x, y, z).unwrap().liquid_g_kg);
                }
            }
        }
        let lower_peak = layer_max[..6].iter().copied().fold(0.0_f32, f32::max);
        let upper_peak = layer_max[8..].iter().copied().fold(0.0_f32, f32::max);
        assert!(lower_peak > 0.5, "boundary layer must contain cloud condensate");
        assert!(
            upper_peak < lower_peak * 0.1,
            "upper cloud must emerge through evolution, not be pre-authored: lower={lower_peak}, upper={upper_peak}"
        );
    }

    #[test]
    fn cloud_condensate_evolves_under_buoyancy_and_shared_wind() {
        let mut domain = CloudDomain::tropical_cumulus([24, 12, 24], [80.0, 100.0, 80.0]);
        let before: Vec<f32> = domain.cells().iter().map(|cell| cell.liquid_g_kg).collect();
        for _ in 0..6 {
            domain.step(10.0, [1.8, 0.0, 0.6]);
        }
        let after: Vec<f32> = domain.cells().iter().map(|cell| cell.liquid_g_kg).collect();
        assert_ne!(
            before, after,
            "cloud condensate must evolve, not remain a static authored volume"
        );
        assert!(after.iter().all(|value| value.is_finite() && *value >= 0.0));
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
