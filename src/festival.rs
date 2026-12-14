use glam::Vec3;
use rand::{rngs::StdRng, Rng, SeedableRng};

use crate::{
    light::{AreaLight, PointLight},
    material::Material,
    plane::Plane,
    polymesh::{PolyMesh, Triangle},
    scene::Scene,
    shape::Transform,
};

// ======================================================
// FINAL CINEMATIC CAMERA
// ======================================================

pub const CAMERA_EYE: Vec3 = Vec3::new(0.0, 1.95, 7.8);

pub const CAMERA_TARGET: Vec3 = Vec3::new(0.0, 1.35, 0.0);

pub const CAMERA_FOV: f32 = 38.0;

pub const BOAT_POSITION: Vec3 = Vec3::new(0.0, 0.42, 1.5);

pub const BOAT_FOCUS: Vec3 = Vec3::new(0.0, 0.65, 1.5);

// ======================================================
// DETAILED LANTERN GEOMETRY
// ======================================================

fn lantern_mesh(center: Vec3, scale: f32, yaw: f32, material: Material) -> PolyMesh {
    let mut mesh = PolyMesh::new(material);

    let outline = [
        (-0.72, -1.0),
        (0.72, -1.0),
        (1.0, -0.72),
        (1.0, 0.72),
        (0.72, 1.0),
        (-0.72, 1.0),
        (-1.0, 0.72),
        (-1.0, -0.72),
    ];

    for (height, taper) in [(-0.33, 0.84), (0.0, 1.0), (0.33, 0.90)] {
        for (x, z) in outline {
            mesh.vertices
                .push(Vec3::new(x * 0.235 * taper, height, z * 0.235 * taper));
        }
    }

    let mut tri = |a, b, c| {
        mesh.triangles.push(Triangle {
            vertices: [a, b, c],
            normals: [None; 3],
        });
    };

    // Connect the three lantern rings.

    for ring in 0..2 {
        for i in 0..8 {
            let a = ring * 8 + i;
            let b = ring * 8 + (i + 1) % 8;

            tri(a, a + 8, b);
            tri(b, a + 8, b + 8);
        }
    }

    // Close the top and bottom.

    for i in 1..7 {
        tri(0, i, i + 1);

        tri(16, 16 + i + 1, 16 + i);
    }

    mesh.transform.translation = center;

    mesh.transform.rotation = Vec3::new(0.0, yaw, 0.0);

    mesh.transform.scale = Vec3::splat(scale);

    mesh
}

// ======================================================
// SIMPLIFIED DISTANT LANTERN GEOMETRY
// ======================================================

fn distant_lantern(center: Vec3, scale: f32, yaw: f32, material: Material) -> PolyMesh {
    let mut mesh = PolyMesh::new(material);

    for (x, y, z) in [
        (-1., -1., -1.),
        (1., -1., -1.),
        (1., 1., -1.),
        (-1., 1., -1.),
        (-1., -1., 1.),
        (1., -1., 1.),
        (1., 1., 1.),
        (-1., 1., 1.),
    ] {
        mesh.vertices
            .push(Vec3::new(x * 0.225, y * 0.325, z * 0.225));
    }

    for vertices in [
        [0, 2, 1],
        [0, 3, 2],
        [4, 5, 6],
        [4, 6, 7],
        [0, 4, 7],
        [0, 7, 3],
        [1, 2, 6],
        [1, 6, 5],
        [3, 7, 6],
        [3, 6, 2],
        [0, 1, 5],
        [0, 5, 4],
    ] {
        mesh.triangles.push(Triangle {
            vertices,
            normals: [None; 3],
        });
    }

    mesh.transform.translation = center;

    mesh.transform.rotation = Vec3::new(0.0, yaw, 0.0);

    mesh.transform.scale = Vec3::splat(scale);

    mesh
}

// ======================================================
// EMISSIVE LANTERN MATERIALS
// ======================================================

fn add_lantern(scene: &mut Scene, center: Vec3, scale: f32, detailed: bool, rng: &mut StdRng) {
    let diffuse_colors = [
        Vec3::new(0.85, 0.42, 0.16),
        Vec3::new(0.90, 0.30, 0.12),
        Vec3::new(0.90, 0.58, 0.26),
        Vec3::new(0.85, 0.36, 0.22),
    ];

    let emission_colors = [
        Vec3::new(1.0, 0.58, 0.22),
        Vec3::new(1.0, 0.42, 0.15),
        Vec3::new(1.0, 0.75, 0.38),
        Vec3::new(1.0, 0.48, 0.25),
    ];

    let idx = rng.gen_range(0..diffuse_colors.len());

    let paper = Material::new(diffuse_colors[idx] * 0.45, Vec3::splat(0.015), 10.0)
        .with_emission(emission_colors[idx] * 0.65);

    let yaw = rng.gen_range(-0.55..0.55);

    if detailed {
        scene.add_shape(lantern_mesh(center, scale, yaw, paper));
    } else {
        scene.add_shape(distant_lantern(center, scale, yaw, paper));
    }
}

// ======================================================
// CUSTOM BLENDER BOAT
// ======================================================

fn add_boat(scene: &mut Scene) {
    let parts = [
        (
            "assets/boat_hull.obj",
            Material::new(
                Vec3::new(0.42, 0.25, 0.14),
                Vec3::new(0.13, 0.11, 0.08),
                42.0,
            ),
        ),
        (
            "assets/boat_benches.obj",
            Material::new(
                Vec3::new(0.62, 0.40, 0.23),
                Vec3::new(0.12, 0.10, 0.08),
                32.0,
            ),
        ),
        (
            "assets/boat_rim.obj",
            Material::new(
                Vec3::new(0.56, 0.34, 0.17),
                Vec3::new(0.20, 0.17, 0.12),
                48.0,
            ),
        ),
    ];

    for (file, material) in parts {
        let mut mesh = PolyMesh::from_obj(file, material)
            .unwrap_or_else(|err| panic!("Failed to load {}: {}", file, err));

        mesh.transform.translation = BOAT_POSITION;

        mesh.transform.rotation = Vec3::new(0.0, -0.10, 0.0);

        mesh.transform.scale = Vec3::ONE;

        println!(
            "Loaded {}: {} vertices, {} triangles",
            file,
            mesh.vertices.len(),
            mesh.triangles.len()
        );

        scene.add_shape(mesh);
    }
}

// ======================================================
// SCREEN-SPACE COMPOSITION HELPER
// ======================================================

fn screen_position(x: f32, y: f32, depth: f32) -> Vec3 {
    let forward = (CAMERA_TARGET - CAMERA_EYE).normalize();

    let right = forward.cross(Vec3::Y).normalize();

    let up = right.cross(forward).normalize();

    let half_height = depth * (CAMERA_FOV.to_radians() * 0.5).tan();

    let half_width = half_height * (16.0 / 9.0);

    CAMERA_EYE
        + forward * depth
        + right * ((2.0 * x - 1.0) * half_width)
        + up * ((1.0 - 2.0 * y) * half_height)
}

// ======================================================
// FINAL FESTIVAL SCENE
// ======================================================

pub fn build_scene() -> Scene {
    let mut scene = Scene::new();

    scene.ambient = 0.25;

    // ==================================================
    // REFLECTIVE WATER
    // ==================================================

    let water = Material::new(
        Vec3::new(0.025, 0.035, 0.080),
        Vec3::new(0.15, 0.12, 0.18),
        120.0,
    )
    .with_reflectivity(0.55)
    .with_ripples(0.018);

    scene.add_shape(Plane::new(Transform::default(), water));

    // ==================================================
    // MAIN CINEMATIC AREA LIGHT
    // ==================================================

    scene.add_area_light(AreaLight::new(
        Vec3::new(-1.7, 5.0, 5.0),
        Vec3::new(3.2, 0.0, 0.0),
        Vec3::new(0.0, 0.0, 2.2),
        Vec3::new(1.0, 0.82, 0.60),
        0.78,
    ));

    // ==================================================
    // WARM LANTERN FILL LIGHTS
    // ==================================================

    scene.add_light(PointLight {
        position: Vec3::new(-1.8, 2.8, 2.9),

        color: Vec3::new(1.0, 0.70, 0.40),

        intensity: 0.38,
    });

    scene.add_light(PointLight {
        position: Vec3::new(1.8, 2.5, 2.8),

        color: Vec3::new(1.0, 0.68, 0.38),

        intensity: 0.32,
    });

    scene.add_light(PointLight {
        position: Vec3::new(0.2, 2.1, 1.2),

        color: Vec3::new(1.0, 0.62, 0.32),

        intensity: 0.22,
    });

    // ==================================================
    // ADD THE BOAT
    // ==================================================

    add_boat(&mut scene);

    // ==================================================
    // PROCEDURAL BACKGROUND LANTERNS
    // ==================================================

    let mut rng = StdRng::seed_from_u64(116);

    for row in 0..5 {
        for col in 0..12 {
            let x = (col as f32 + rng.gen_range(0.12..0.88)) / 12.0;

            let y = 0.025 + (row as f32 + rng.gen_range(0.10..0.90)) * 0.098;

            let depth = rng.gen_range(16.0..33.0);

            let scale = rng.gen_range(0.55..1.15);

            let p = screen_position(x, y, depth);

            if p.y > 0.36 * scale {
                add_lantern(&mut scene, p, scale, false, &mut rng);
            }
        }
    }

    // ==================================================
    // MIDGROUND AND FOREGROUND LANTERNS
    // ==================================================

    for (x, y, depth, scale) in [
        (0.06, 0.16, 7.5, 0.95),
        (0.18, 0.09, 9.0, 1.10),
        (0.31, 0.23, 11.0, 0.95),
        (0.42, 0.10, 13.0, 1.20),
        (0.55, 0.31, 9.0, 0.90),
        (0.68, 0.14, 11.5, 1.10),
        (0.82, 0.27, 8.0, 1.15),
        (0.93, 0.08, 7.2, 1.05),
        (0.10, 0.43, 8.0, 0.90),
        (0.24, 0.38, 10.0, 0.85),
        (0.39, 0.44, 11.0, 0.75),
        (0.72, 0.43, 9.5, 0.95),
        (0.88, 0.46, 8.0, 1.00),
        (0.98, 0.34, 5.5, 0.95),
        (0.035, 0.56, 4.6, 0.90),
        (0.965, 0.64, 4.9, 0.85),
        (0.86, 0.69, 6.3, 0.72),
    ] {
        let p = screen_position(x, y, depth);

        if p.y > 0.36 * scale {
            add_lantern(&mut scene, p, scale, true, &mut rng);
        }
    }

    // ==================================================
    // EXTRA DISTANT LANTERNS FOR ATMOSPHERIC DEPTH
    // ==================================================

    let mut distant_rng = StdRng::seed_from_u64(2026);

    for _ in 0..24 {
        let x = distant_rng.gen_range(0.04..0.96);

        let y = distant_rng.gen_range(0.02..0.36);

        let depth = distant_rng.gen_range(34.0..50.0);

        let scale = distant_rng.gen_range(0.45..0.85);

        let p = screen_position(x, y, depth);

        if p.y > 0.36 * scale {
            add_lantern(&mut scene, p, scale, false, &mut distant_rng);
        }
    }

    scene
}
