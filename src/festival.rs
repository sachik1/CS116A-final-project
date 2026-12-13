use glam::Vec3;

use crate::{
    light::{PointLight, AreaLight},
    material::Material,
    plane::Plane,
    polymesh::{PolyMesh, Triangle},
    scene::Scene,
    shape::Transform,
};

fn box_mesh(
    center: Vec3,
    size: Vec3,
    material: Material,
) -> PolyMesh {
    let mut mesh = PolyMesh::new(material);

    let half = size * 0.5;

    // Eight corners of the rectangular box.
    mesh.vertices = vec![
        Vec3::new(-half.x, -half.y, -half.z),
        Vec3::new( half.x, -half.y, -half.z),
        Vec3::new( half.x,  half.y, -half.z),
        Vec3::new(-half.x,  half.y, -half.z),

        Vec3::new(-half.x, -half.y,  half.z),
        Vec3::new( half.x, -half.y,  half.z),
        Vec3::new( half.x,  half.y,  half.z),
        Vec3::new(-half.x,  half.y,  half.z),
    ];

    // Each rectangular face is split into two triangles.
    for indices in [
        [0, 2, 1], [0, 3, 2],
        [4, 5, 6], [4, 6, 7],
        [0, 4, 7], [0, 7, 3],
        [1, 2, 6], [1, 6, 5],
        [3, 7, 6], [3, 6, 2],
        [0, 1, 5], [0, 5, 4],
    ] {
        mesh.triangles.push(Triangle {
            vertices: indices,
            normals: [None; 3],
        });
    }

    mesh.transform.translation = center;

    mesh
}

fn add_lantern(
    scene: &mut Scene,
    position: Vec3,
    scale: f32,
) {
    let paper = Material::new(
        Vec3::new(1.0, 0.65, 0.20),
        Vec3::splat(0.05),
        12.0,
    );

    let frame = Material::new(
        Vec3::new(0.45, 0.20, 0.06),
        Vec3::splat(0.1),
        20.0,
    );

    // Main paper lantern body.
    scene.add_shape(box_mesh(
        position,
        Vec3::new(0.45, 0.65, 0.45) * scale,
        paper,
    ));

    // Upper frame.
    scene.add_shape(box_mesh(
        position + Vec3::Y * 0.34 * scale,
        Vec3::new(0.49, 0.04, 0.49) * scale,
        frame,
    ));

    // Lower frame.
    scene.add_shape(box_mesh(
        position - Vec3::Y * 0.34 * scale,
        Vec3::new(0.49, 0.04, 0.49) * scale,
        frame,
    ));
}

fn add_boat(scene: &mut Scene) {
    // Position, rotation, and scale of the entire boat.
    let boat_position = Vec3::new(0.6, 0.5, 4.0);
    let boat_rotation = Vec3::new(0.0, 0.16, 0.0);
    let boat_scale = Vec3::splat(1.0);

    // Dark brown wooden hull.
    let hull_material = Material::new(
        Vec3::new(0.42, 0.21, 0.09),
        Vec3::new(0.15, 0.10, 0.05),
        30.0,
    );

    // Lighter wooden benches.
    let bench_material = Material::new(
        Vec3::new(0.65, 0.38, 0.17),
        Vec3::new(0.15, 0.12, 0.08),
        25.0,
    );

    // Golden-brown decorative rim.
    let rim_material = Material::new(
        Vec3::new(0.58, 0.30, 0.10),
        Vec3::new(0.25, 0.18, 0.10),
        40.0,
    );

    let boat_parts = [
        ("assets/boat_hull.obj", hull_material),
        ("assets/boat_benches.obj", bench_material),
        ("assets/boat_rim.obj", rim_material),
    ];

    for (file, material) in boat_parts {
        let mut mesh = PolyMesh::from_obj(file, material)
            .unwrap_or_else(|error| {
                panic!("Failed to load {}: {}", file, error)
            });

        mesh.transform.translation = boat_position;
        mesh.transform.rotation = boat_rotation;
        mesh.transform.scale = boat_scale;

        println!(
            "Loaded {}: {} vertices, {} triangles",
            file,
            mesh.vertices.len(),
            mesh.triangles.len()
        );

        scene.add_shape(mesh);
    }
}

pub fn build_scene() -> Scene {
    let mut scene = Scene::new();

    scene.ambient = 0.18;

    // Dark blue lake material.
    let water_material = Material::new(
        Vec3::new(0.035, 0.10, 0.22),
        Vec3::new(0.5, 0.6, 0.8),
        100.0,
    );

    // Horizontal water surface at Y = 0.
    scene.add_shape(
        Plane::new(
            Transform::default(),
            water_material,
        )
    );

    // Cool nighttime fill lighting.
    scene.add_light(PointLight {
        position: Vec3::new(-6.0, 8.0, 5.0),
        color: Vec3::new(0.45, 0.55, 1.0),
        intensity: 0.35,
    });

    // Main warm rectangular area light.
    scene.add_area_light(AreaLight::new(
        Vec3::new(2.0, 5.0, 3.0),

        // Width of rectangular light.
        Vec3::new(3.0, 0.0, 0.0),

        // Depth of rectangular light.
        Vec3::new(0.0, 0.0, 3.0),

        // Warm golden color.
        Vec3::new(1.0, 0.65, 0.25),

        // Intensity.
        0.8,
    ));

    let lantern_positions = [
        // ORIGINAL LANTERNS — retained
        (-2.4, 1.5, 3.0, 1.2),
        ( 2.8, 2.0, 2.2, 1.0),
        (-3.5, 2.8, -1.0, 1.0),
        ( 1.8, 3.5, -2.0, 0.9),
        (-0.8, 2.5, -3.5, 0.9),
        ( 4.0, 1.8, -3.0, 1.0),
        (-5.0, 3.5, -7.0, 1.0),
        (-2.0, 4.0, -8.0, 0.8),
        ( 0.5, 2.2, -9.0, 1.0),
        ( 3.5, 4.5, -8.0, 0.9),
        ( 5.5, 2.8, -10.0, 1.1),
        ( 5.0, 4.0, -15.0, 0.8),

        // NEW — upper sky lanterns
        (-10.88, 8.11,   0.81, 1.0),
        (-10.13, 9.52,  -5.38, 1.2),
        ( -4.25, 7.61,  -5.06, 1.3),
        ( -0.46, 9.62, -14.08, 1.5),
        (  7.32, 7.81, -13.66, 1.0),

        // NEW — middle sky lanterns
        ( -7.75, 4.08,   2.75, 0.9),
        (-10.84, 5.80,  -3.65, 1.0),
        (-10.37, 6.57,  -9.65, 1.0),
        ( -2.81, 7.07, -14.94, 1.1),
        (  8.49, 3.78,  -7.24, 1.2),
        (-11.26, 3.63,  -2.16, 1.0),

        // NEW — lanterns near the horizon
        ( -4.51, 2.11,   3.37, 0.9),
        (-10.25, 2.14,  -3.77, 1.1),
        ( -4.60, 1.37,  -1.11, 0.9),
        ( -4.78, 1.89,  -5.59, 1.2),
        (  2.48, 1.39,  -2.69, 0.8),
        (  2.72, 2.95, -13.17, 0.9),
        (  6.32, 1.70,  -8.22, 1.0),
        (  8.02, 2.20,  -4.61, 0.9),

        // NEW — foreground lanterns
        (-0.80, 1.48, 5.94, 0.8),
        ( 0.23, 0.94, 1.99, 1.0),
        ( 4.10, 1.28, 3.27, 1.0),
        ( 5.52, 0.80, 0.25, 0.7),
        ( 7.00, 1.47, 1.68, 1.0),
        ( 0.73, 0.82, 6.28, 0.7),
    ];

    for (x, y, z, scale) in lantern_positions {
        add_lantern(
            &mut scene,
            Vec3::new(x, y, z),
            scale,
        );
    }

    // Add the wooden boat.
    add_boat(&mut scene);

    scene
}