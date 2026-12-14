use glam::Vec3;
use rand::{rngs::StdRng, SeedableRng};

use rayon::prelude::*;

use std::sync::Mutex;
use std::time::Instant;

use crate::sampling::{jittered_samples, stratified_lens_samples};

use crate::{
    camera::Camera,
    film::{Color, Film},
    ray::Ray,
    scene::Scene,
    shape::HitRecord,
};

// ======================================================
// RENDERING CONFIGURATION
// ======================================================

const EPSILON: f32 = 0.001;

const MAX_REFLECTION_DEPTH: u32 = 1;

// ======================================================
// COLOR CONVERSION
// ======================================================

fn to_color(color: Vec3) -> Color {
    let c = color.clamp(Vec3::ZERO, Vec3::ONE);

    [
        (c.x * 255.0).round() as u8,
        (c.y * 255.0).round() as u8,
        (c.z * 255.0).round() as u8,
    ]
}

fn from_color(color: Color) -> Vec3 {
    Vec3::new(
        color[0] as f32 / 255.0,
        color[1] as f32 / 255.0,
        color[2] as f32 / 255.0,
    )
}

// ======================================================
// SHADOW RAYS
// ======================================================

fn is_shadowed(hit: &HitRecord, light_position: Vec3, scene: &Scene) -> bool {
    let toward_light = light_position - hit.point;

    let distance = toward_light.length();

    if distance <= EPSILON {
        return false;
    }

    let direction = toward_light / distance;

    let normal = hit.normal.normalize();

    let sign = if normal.dot(direction) >= 0.0 {
        1.0
    } else {
        -1.0
    };

    let origin = hit.point + normal * (EPSILON * sign);

    let to_light = light_position - origin;

    let shadow_distance = to_light.length();

    if shadow_distance <= 2.0 * EPSILON {
        return false;
    }

    let shadow_ray = Ray::new(origin, to_light / shadow_distance);

    scene
        .hit(&shadow_ray, EPSILON, shadow_distance - EPSILON)
        .is_some()
}

// ======================================================
// LAMBERT AND BLINN-PHONG LIGHTING
// ======================================================

fn light_contribution(
    hit: &HitRecord,
    camera_position: Vec3,
    light_position: Vec3,
    light_color: Vec3,
    light_intensity: f32,
    scene: &Scene,
) -> Vec3 {
    let material = hit.material;

    let n = hit.normal.normalize();

    let v = (camera_position - hit.point).normalize();

    let to_light = light_position - hit.point;

    let distance = to_light.length();

    if distance <= EPSILON {
        return Vec3::ZERO;
    }

    let l = to_light / distance;

    let lambert = n.dot(l).max(0.0);

    if lambert <= 0.0 {
        return Vec3::ZERO;
    }

    if is_shadowed(hit, light_position, scene) {
        return Vec3::ZERO;
    }

    let diffuse = material.diffuse * lambert;

    let half_vector = l + v;

    let specular = if half_vector.length_squared() > 1e-12 {
        let h = half_vector.normalize();

        let specular_factor = n.dot(h).max(0.0).powf(material.shininess);

        material.specular * specular_factor
    } else {
        Vec3::ZERO
    };

    (diffuse + specular) * light_color * light_intensity
}

// ======================================================
// LOCAL SHADING AND EMISSION
// ======================================================

fn shade_pixel(hit: &HitRecord, camera_position: Vec3, scene: &Scene, rng: &mut StdRng) -> Vec3 {
    let material = hit.material;

    let mut color = material.diffuse * scene.ambient + material.emission;

    // POINT LIGHTS

    for light in &scene.lights {
        color += light_contribution(
            hit,
            camera_position,
            light.position,
            light.color,
            light.intensity,
            scene,
        );
    }

    // RECTANGULAR AREA LIGHTS

    for light in &scene.area_lights {
        let samples = jittered_samples(scene.area_light_grid.max(1), rng);

        let mut light_sum = Vec3::ZERO;

        for &(s, t) in &samples {
            let position = light.sample_position(s, t);

            light_sum += light_contribution(
                hit,
                camera_position,
                position,
                light.color,
                light.intensity,
                scene,
            );
        }

        color += light_sum / samples.len() as f32;
    }

    color.clamp(Vec3::ZERO, Vec3::ONE)
}

// ======================================================
// REFLECTION DIRECTION
// ======================================================

fn reflect_direction(incoming: Vec3, normal: Vec3) -> Vec3 {
    incoming - 2.0 * incoming.dot(normal) * normal
}

// ======================================================
// PROCEDURAL WATER RIPPLE NORMALS
// ======================================================

fn water_normal(position: Vec3, normal: Vec3, strength: f32) -> Vec3 {
    if strength <= 0.0 {
        return normal;
    }

    let x = position.x;
    let z = position.z;

    let wave_x = 0.35 * (x * 4.5 + z * 1.8).sin() + 0.15 * (x * 11.0 - z * 3.5).cos();

    let wave_z = 0.65 * (z * 5.5 + x * 0.8).sin() + 0.35 * (z * 13.0 + x * 2.5).cos();

    let ripple = Vec3::new(wave_x * strength, 0.0, wave_z * strength);

    (normal + ripple).normalize()
}

// ======================================================
// FRESNEL REFLECTIVITY
// ======================================================

fn fresnel_reflectivity(incoming: Vec3, normal: Vec3, base_reflectivity: f32) -> f32 {
    let cosine = (-incoming).dot(normal).clamp(0.0, 1.0);

    let fresnel = base_reflectivity + (1.0 - base_reflectivity) * (1.0 - cosine).powi(5);

    fresnel.clamp(0.0, 1.0)
}

// ======================================================
// ORIGINAL STARFIELD
// ======================================================

fn starfield(x: u32, y: u32) -> Color {
    let cell_x = x / 10;
    let cell_y = y / 10;

    let mut hash = cell_x.wrapping_mul(374_761_393) ^ cell_y.wrapping_mul(668_265_263);

    hash = (hash ^ (hash >> 13)).wrapping_mul(1_274_126_177);

    hash ^= hash >> 16;

    let star_x = (hash >> 8) % 10;

    let star_y = (hash >> 16) % 10;

    if hash % 6 == 0 && x % 10 == star_x && y % 10 == star_y {
        let brightness = 150 + (hash % 106) as u8;

        [brightness, brightness, brightness]
    } else {
        [0, 0, 0]
    }
}

// ======================================================
// FINAL CINEMATIC NIGHT SKY
// ======================================================

fn night_sky(direction: Vec3) -> Vec3 {
    let d = direction.normalize();

    // Warm purple atmosphere near the horizon.

    let horizon = Vec3::new(0.155, 0.095, 0.140);

    // Dark midnight blue higher in the sky.

    let upper_sky = Vec3::new(0.025, 0.030, 0.090);

    let height = d.y.clamp(0.0, 1.0);

    let blend = (height * 2.5).clamp(0.0, 1.0).powf(0.7);

    let base = horizon.lerp(upper_sky, blend);

    // Gentle atmospheric warmth toward
    // the center of the festival.

    let center_weight = (1.0 - d.x.abs()).clamp(0.0, 1.0).powi(4);

    let horizon_weight = (-height * 7.0).exp();

    let atmosphere = Vec3::new(0.045, 0.018, 0.005) * center_weight * horizon_weight;

    base + atmosphere
}

// ======================================================
// BACKGROUND COLOR
// ======================================================

fn background_color(
    ray: &Ray,
    background: Color,
    stars: bool,
    cinematic_sky: bool,
    x: u32,
    y: u32,
) -> Vec3 {
    if stars {
        from_color(starfield(x, y))
    } else if cinematic_sky {
        night_sky(ray.direction())
    } else {
        from_color(background)
    }
}

// ======================================================
// RECURSIVE RAY TRACING
// ======================================================

fn trace_ray(
    ray: &Ray,
    scene: &Scene,
    background: Color,
    stars: bool,
    cinematic_sky: bool,
    x: u32,
    y: u32,
    depth: u32,
    rng: &mut StdRng,
) -> Vec3 {
    let hit = match scene.hit(ray, EPSILON, f32::INFINITY) {
        Some(hit) => hit,

        None => {
            return background_color(ray, background, stars, cinematic_sky, x, y);
        }
    };

    // Local direct illumination and emission.

    let local_color = shade_pixel(&hit, ray.origin(), scene, rng);

    let reflectivity = hit.material.reflectivity;

    if reflectivity <= 0.0 || depth == 0 {
        return local_color;
    }

    // Incoming ray direction.

    let incoming = ray.direction().normalize();

    let mut geometric_normal = hit.normal.normalize();

    // Orient surface normal against the ray.

    if incoming.dot(geometric_normal) > 0.0 {
        geometric_normal = -geometric_normal;
    }

    // Perturb the normal to simulate ripples.

    let surface_normal = water_normal(hit.point, geometric_normal, hit.material.ripple_strength);

    // Generate reflected direction.

    let mut reflected_direction = reflect_direction(incoming, surface_normal).normalize();

    // Prevent reflected rays from going
    // underneath the surface.

    if reflected_direction.dot(geometric_normal) <= 0.0 {
        reflected_direction = reflect_direction(incoming, geometric_normal).normalize();
    }

    // Offset the reflection origin.

    let reflected_origin = hit.point + geometric_normal * EPSILON;

    let reflection_ray = Ray::new(reflected_origin, reflected_direction);

    // Trace secondary reflection ray.

    let reflected_color = trace_ray(
        &reflection_ray,
        scene,
        background,
        stars,
        cinematic_sky,
        x,
        y,
        depth - 1,
        rng,
    );

    // Angle-dependent reflection strength.

    let reflection_amount = fresnel_reflectivity(incoming, geometric_normal, reflectivity);

    // Combine direct and reflected colors.

    local_color * (1.0 - reflection_amount) + reflected_color * reflection_amount
}

// ======================================================
// ORIGINAL EARTH MODE
// ======================================================

pub fn render_earth(camera: &Camera, scene: &Scene, width: u32, height: u32) -> Film {
    render_internal(camera, scene, width, height, [0, 0, 0], true, false, 1)
}

// ======================================================
// STANDARD RENDERING MODE
// ======================================================

pub fn render(camera: &Camera, scene: &Scene, width: u32, height: u32, background: Color) -> Film {
    render_internal(camera, scene, width, height, background, false, false, 1)
}

// ======================================================
// FESTIVAL SUPERSAMPLED MODE
// ======================================================

pub fn render_sampled(
    camera: &Camera,
    scene: &Scene,
    width: u32,
    height: u32,
    background: Color,
    grid_size: u32,
) -> Film {
    render_internal(
        camera, scene, width, height, background, false, true, grid_size,
    )
}

// ======================================================
// PARALLEL RENDERING AND PROGRESS TRACKING
// ======================================================

fn render_internal(
    camera: &Camera,
    scene: &Scene,
    width: u32,
    height: u32,
    background: Color,
    stars: bool,
    cinematic_sky: bool,
    grid_size: u32,
) -> Film {
    let mut film = Film::new(width, height, background);

    let start_time = Instant::now();

    let total_rows = height as usize;

    let progress = Mutex::new((0usize, 0usize));

    println!(
        "Parallel rendering enabled: {} threads",
        rayon::current_num_threads()
    );

    println!(
        "Total camera rays: {}",
        width as u64 * height as u64 * grid_size as u64 * grid_size as u64
    );

    println!("Starting render...\n");

    // Render rows in parallel.

    let rows: Vec<Vec<Color>> = (0..height)
        .into_par_iter()
        .map(|y| {
            let mut row = Vec::with_capacity(width as usize);

            for x in 0..width {
                // Reproducible pixel-specific seeds.

                let pixel_id = y as u64 * width as u64 + x as u64;

                let seed = pixel_id.wrapping_mul(0x9E3779B97F4A7C15);

                let mut rng = StdRng::seed_from_u64(seed ^ 42);

                let mut lens_rng = StdRng::seed_from_u64(seed ^ 123);

                let mut light_rng = StdRng::seed_from_u64(seed ^ 456);

                // Stratified jittered pixel samples.

                let samples = jittered_samples(grid_size, &mut rng);

                // Stratified thin-lens samples.

                let lens_samples = if camera.aperture_radius() > 0.0 {
                    stratified_lens_samples(grid_size, &mut lens_rng)
                } else {
                    Vec::new()
                };

                let mut accumulated_color = Vec3::ZERO;

                for (sample_index, &(offset_x, offset_y)) in samples.iter().enumerate() {
                    let s = (x as f32 + offset_x) / width as f32;

                    let t = 1.0 - (y as f32 + offset_y) / height as f32;

                    // Pinhole or thin-lens camera.

                    let ray = if camera.aperture_radius() > 0.0 {
                        let (lens_x, lens_y) = lens_samples[sample_index];

                        camera.ray_with_lens(s, t, lens_x, lens_y)
                    } else {
                        camera.ray(s, t)
                    };

                    let sample_color = trace_ray(
                        &ray,
                        scene,
                        background,
                        stars,
                        cinematic_sky,
                        x,
                        y,
                        MAX_REFLECTION_DEPTH,
                        &mut light_rng,
                    );

                    accumulated_color += sample_color;
                }

                // Average camera samples.

                let averaged_color = accumulated_color / samples.len() as f32;

                row.push(to_color(averaged_color));
            }

            // Report progress every 5%.

            {
                let mut state = progress.lock().unwrap();

                state.0 += 1;

                let completed = state.0;

                let percent = completed * 100 / total_rows;

                if percent >= state.1 + 5 || completed == total_rows {
                    state.1 = percent;

                    let elapsed = start_time.elapsed().as_secs_f64();

                    let remaining = elapsed / completed as f64 * (total_rows - completed) as f64;

                    let elapsed_seconds = elapsed as u64;

                    let remaining_seconds = remaining as u64;

                    let bar_width = 30;

                    let filled = percent * bar_width / 100;

                    let bar = format!("{}{}", "=".repeat(filled), "-".repeat(bar_width - filled),);

                    println!(
                        "[{}] {:>3}% | \
                             {}/{} rows | \
                             Elapsed: {}m {:02}s | \
                             ETA: {}m {:02}s",
                        bar,
                        percent,
                        completed,
                        total_rows,
                        elapsed_seconds / 60,
                        elapsed_seconds % 60,
                        remaining_seconds / 60,
                        remaining_seconds % 60,
                    );
                }
            }

            row
        })
        .collect();

    // Copy completed rows into the film.

    for (y, row) in rows.into_iter().enumerate() {
        for (x, color) in row.into_iter().enumerate() {
            film.set_pixel(x as u32, y as u32, color);
        }
    }

    let total_time = start_time.elapsed().as_secs_f64();

    println!("\nRendering complete!");

    println!("Total rendering time: {:.2} seconds", total_time);

    println!("Total rendering time: {:.2} minutes", total_time / 60.0);

    film
}

// ======================================================
// UNIT TESTS
// ======================================================

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn reflection_off_horizontal_surface() {
        let incoming = Vec3::new(1.0, -1.0, 0.0).normalize();

        let reflected = reflect_direction(incoming, Vec3::Y);

        let expected = Vec3::new(1.0, 1.0, 0.0).normalize();

        assert!((reflected - expected).length() < 0.00001);
    }

    #[test]
    fn reflection_preserves_direction_length() {
        let incoming = Vec3::new(0.3, -0.8, 0.5).normalize();

        let reflected = reflect_direction(incoming, Vec3::Y);

        assert!((reflected.length() - 1.0).abs() < 0.00001);
    }

    #[test]
    fn zero_ripples_preserve_surface_normal() {
        let normal = water_normal(Vec3::new(2.0, 0.0, 3.0), Vec3::Y, 0.0);

        assert_eq!(normal, Vec3::Y);
    }

    #[test]
    fn ripple_normal_is_normalized() {
        let normal = water_normal(Vec3::new(2.0, 0.0, 3.0), Vec3::Y, 0.035);

        assert!((normal.length() - 1.0).abs() < 0.00001);
    }

    #[test]
    fn fresnel_increases_at_grazing_angle() {
        let direct = fresnel_reflectivity(-Vec3::Y, Vec3::Y, 0.5);

        let grazing = fresnel_reflectivity(Vec3::new(1.0, -0.01, 0.0).normalize(), Vec3::Y, 0.5);

        assert!(grazing > direct);
    }
}
