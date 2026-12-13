use glam::Vec3;
use rand::{rngs::StdRng, SeedableRng};

use crate::sampling::{
    jittered_samples,
    stratified_lens_samples,
};

use crate::{
    camera::Camera,
    film::{Color, Film},
    ray::Ray,
    scene::Scene,
    shape::HitRecord,
};

const EPSILON: f32 = 0.001;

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

fn is_shadowed(
    hit: &HitRecord,
    light_position: Vec3,
    scene: &Scene,
) -> bool {
    let toward_light = light_position - hit.point;
    let distance = toward_light.length();

    if distance <= EPSILON {
        return false;
    }

    let direction = toward_light / distance;

    let sign = if hit.normal.dot(direction) >= 0.0 {
        1.0
    } else {
        -1.0
    };

    let origin =
        hit.point + hit.normal * (EPSILON * sign);

    let shadow_ray = Ray::new(origin, direction);

    scene
        .hit(
            &shadow_ray,
            EPSILON,
            distance - EPSILON,
        )
        .is_some()
}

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

    let specular =
        if half_vector.length_squared() > 1e-12 {
            let h = half_vector.normalize();

            let specular_factor = n
                .dot(h)
                .max(0.0)
                .powf(material.shininess);

            material.specular * specular_factor
        } else {
            Vec3::ZERO
        };

    (diffuse + specular)
        * light_color
        * light_intensity
}

/// Calculate total illumination at an intersection.
fn shade_pixel(
    hit: &HitRecord,
    camera_position: Vec3,
    scene: &Scene,
    rng: &mut StdRng,
) -> Vec3 {
    let material = hit.material;

    // NEW: start with ambient + emission
    let mut color =
        material.diffuse * scene.ambient
        + material.emission;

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

    for light in &scene.area_lights {
        let samples = jittered_samples(
            scene.area_light_grid.max(1),
            rng,
        );

        let mut light_sum = Vec3::ZERO;

        for &(s, t) in &samples {
            let position =
                light.sample_position(s, t);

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

fn starfield(x: u32, y: u32) -> Color {
    let cell_x = x / 10;
    let cell_y = y / 10;

    let mut hash = cell_x.wrapping_mul(374_761_393)
        ^ cell_y.wrapping_mul(668_265_263);

    hash = (hash ^ (hash >> 13))
        .wrapping_mul(1_274_126_177);

    hash ^= hash >> 16;

    let star_x = (hash >> 8) % 10;
    let star_y = (hash >> 16) % 10;

    if hash % 6 == 0
        && x % 10 == star_x
        && y % 10 == star_y
    {
        let brightness = 150 + (hash % 106) as u8;
        [brightness, brightness, brightness]
    } else {
        [0, 0, 0]
    }
}

pub fn render_earth(
    camera: &Camera,
    scene: &Scene,
    width: u32,
    height: u32,
) -> Film {
    render_internal(
        camera,
        scene,
        width,
        height,
        [0, 0, 0],
        true,
        1,
    )
}

pub fn render(
    camera: &Camera,
    scene: &Scene,
    width: u32,
    height: u32,
    background: Color,
) -> Film {
    render_internal(
        camera,
        scene,
        width,
        height,
        background,
        false,
        1,
    )
}

pub fn render_sampled(
    camera: &Camera,
    scene: &Scene,
    width: u32,
    height: u32,
    background: Color,
    grid_size: u32,
) -> Film {
    render_internal(
        camera,
        scene,
        width,
        height,
        background,
        false,
        grid_size,
    )
}

fn render_internal(
    camera: &Camera,
    scene: &Scene,
    width: u32,
    height: u32,
    background: Color,
    stars: bool,
    grid_size: u32,
) -> Film {
    let mut film = Film::new(
        width,
        height,
        background,
    );

    let mut rng = StdRng::seed_from_u64(42);
    let mut lens_rng = StdRng::seed_from_u64(123);
    let mut light_rng = StdRng::seed_from_u64(456);

    for y in 0..height {
        for x in 0..width {
            let samples = jittered_samples(
                grid_size,
                &mut rng,
            );

            let lens_samples =
                if camera.aperture_radius() > 0.0 {
                    stratified_lens_samples(
                        grid_size,
                        &mut lens_rng,
                    )
                } else {
                    Vec::new()
                };

            let mut accumulated_color = Vec3::ZERO;

            for (sample_index, &(offset_x, offset_y))
                in samples.iter().enumerate()
            {
                let s = (x as f32 + offset_x)
                    / width as f32;

                let t = 1.0
                    - (y as f32 + offset_y)
                    / height as f32;

                let ray =
                    if camera.aperture_radius() > 0.0 {
                        let (lens_x, lens_y) =
                            lens_samples[sample_index];

                        camera.ray_with_lens(
                            s,
                            t,
                            lens_x,
                            lens_y,
                        )
                    } else {
                        camera.ray(s, t)
                    };

                let sample_color =
                    if let Some(hit) = scene.hit(
                        &ray,
                        EPSILON,
                        f32::INFINITY,
                    ) {
                        shade_pixel(
                            &hit,
                            ray.origin(),
                            scene,
                            &mut light_rng,
                        )
                    } else if stars {
                        from_color(starfield(x, y))
                    } else {
                        from_color(background)
                    };

                accumulated_color += sample_color;
            }

            let averaged_color =
                accumulated_color / samples.len() as f32;

            film.set_pixel(
                x,
                y,
                to_color(averaged_color),
            );
        }
    }

    film
}