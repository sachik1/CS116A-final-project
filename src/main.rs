mod camera;
mod festival;
mod sampling;
mod film;
mod light;
mod material;
mod plane;
mod polymesh;
mod ray;
mod render;
mod scene;
mod shape;
mod sphere;
mod bloom;

use std::{
    env,
    error::Error,
    fs,
    sync::Arc,
};

use glam::Vec3;

use camera::Camera;
use light::PointLight;
use material::Material;
use polymesh::{PolyMesh, Triangle};
use bloom::{bloom_file, BloomSettings};

use render::{
    render,
    render_earth,
    render_sampled,
};

use scene::Scene;
use sphere::Sphere;

const WIDTH: u32 = 800;
const HEIGHT: u32 = 600;


// ======================================================
// MATERIAL HELPER
// ======================================================

fn material(
    diffuse: Vec3,
    shine: f32,
) -> Material {

    Material::new(
        diffuse,
        Vec3::splat(0.38),
        shine,
    )
}


// ======================================================
// ORIGINAL PYRAMID SCENE
// ======================================================

fn pyramid(material: Material) -> PolyMesh {

    let mut mesh = PolyMesh::new(material);

    mesh.vertices = vec![
        Vec3::new(-0.8, 0.0, -0.8),
        Vec3::new( 0.8, 0.0, -0.8),
        Vec3::new( 0.8, 0.0,  0.8),
        Vec3::new(-0.8, 0.0,  0.8),
        Vec3::new( 0.0, 1.6,  0.0),
    ];

    for idx in [
        [0, 1, 4],
        [1, 2, 4],
        [2, 3, 4],
        [3, 0, 4],
        [2, 1, 0],
        [3, 2, 0],
    ] {

        mesh.triangles.push(Triangle {
            vertices: idx,
            normals: [None; 3],
        });
    }

    mesh
}


// ======================================================
// ORIGINAL RAY TRACING SCENES
// ======================================================

fn scene_for_mode(
    mode: &str,
) -> Result<Scene, Box<dyn Error>> {

    let mut scene = Scene::new();

    scene.ambient = 0.18;

    if mode == "earth" {

        let texture = Arc::new(
            image::open(
                "assets/earth-map.jpg"
            )?.to_rgb8(),
        );

        scene.ambient = 0.10;

        scene.add_shape(
            Sphere::new(
                Vec3::ZERO,
                1.7,
                Material::new(
                    Vec3::ONE,
                    Vec3::splat(0.16),
                    75.0,
                ),
            )
            .with_texture(texture),
        );

        scene.add_light(PointLight {
            position: Vec3::new(
                -4.0, 3.5, 5.0
            ),
            color: Vec3::ONE,
            intensity: 1.2,
        });

        return Ok(scene);

    } else if mode == "pyramid" {

        scene.add_shape(
            pyramid(
                material(
                    Vec3::new(
                        0.78, 0.34, 0.18
                    ),
                    40.0,
                )
            )
        );

    } else if mode == "teapot" {

        let teapot = PolyMesh::from_obj(
            "assets/public_teapot.obj",
            material(
                Vec3::new(0.78, 0.55, 0.25),
                65.0,
            ),
        )
        .map_err(|e| {
            format!(
                "Teapot loading failed: {e}"
            )
        })?;

        println!(
            "Public domain teapot loaded: \
            {} vertices, {} triangles, {} normals",
            teapot.vertices.len(),
            teapot.triangles.len(),
            teapot.vertex_normals.len()
        );

        scene.add_shape(teapot);

    } else {

        for (file, color, shine) in [

            (
                "assets/vase.obj",
                Vec3::new(0.12, 0.48, 0.67),
                100.0,
            ),

            (
                "assets/table.obj",
                Vec3::new(0.56, 0.34, 0.20),
                28.0,
            ),

            (
                "assets/backdrop.obj",
                Vec3::new(0.42, 0.44, 0.52),
                12.0,
            ),

            (
                "assets/floor.obj",
                Vec3::new(0.26, 0.29, 0.35),
                10.0,
            ),

        ] {

            let mesh = PolyMesh::from_obj(
                file,
                material(color, shine),
            )
            .map_err(|e| {
                format!(
                    "Cannot load {file}: {e}"
                )
            })?;

            println!(
                "Loaded {file}: {} vertices, \
                {} triangles, {} normals",
                mesh.vertices.len(),
                mesh.triangles.len(),
                mesh.vertex_normals.len()
            );

            scene.add_shape(mesh);
        }
    }


    // Original scene lights.

    for (position, color, intensity) in [

        (
            Vec3::new(-3.0, 6.0, 4.0),
            Vec3::new(1.0, 0.91, 0.82),
            0.85,
        ),

        (
            Vec3::new(4.0, 4.0, 2.0),
            Vec3::new(0.78, 0.86, 1.0),
            0.65,
        ),

        (
            Vec3::new(1.0, 5.0, -3.0),
            Vec3::ONE,
            0.55,
        ),

    ] {

        scene.add_light(PointLight {
            position,
            color,
            intensity,
        });
    }

    Ok(scene)
}


// ======================================================
// MAIN PROGRAM
// ======================================================

fn main() -> Result<(), Box<dyn Error>> {

    let mode = env::args()
        .nth(1)
        .unwrap_or_else(|| "final".into());


    // ==================================================
    // FINAL PROJECT: CINEMATIC LANTERN FESTIVAL
    // ==================================================

    // ==================================================
    // STANDALONE BLOOM POST-PROCESSING MODE
    // ==================================================

    if mode == "bloom" {
        let input = env::args()
            .nth(2)
            .ok_or("Provide an input image filename.")?;

        let output = env::args()
            .nth(3)
            .unwrap_or_else(|| {
                "output/bloom_result.png".to_string()
            });

        let strength: f32 = env::args()
            .nth(4)
            .unwrap_or_else(|| "0.65".to_string())
            .parse()?;

        let threshold: f32 = env::args()
            .nth(5)
            .unwrap_or_else(|| "0.50".to_string())
            .parse()?;

        if !strength.is_finite()
            || strength < 0.0
        {
            return Err(
                "Bloom strength must be nonnegative."
                    .into()
            );
        }

        if !threshold.is_finite()
            || threshold < 0.0
            || threshold >= 1.0
        {
            return Err(
                "Bloom threshold must be between 0 and 1."
                    .into()
            );
        }

        fs::create_dir_all("output")?;

        bloom_file(
            &input,
            &output,
            BloomSettings {
                threshold,
                strength,
                ..BloomSettings::default()
            },
        )?;

        println!("Applied bloom to {input}");
        println!("Saved {output}");

        return Ok(());
    }

    if mode == "festival" {

        let mut scene =
            festival::build_scene();


        // ==============================================
        // IMAGE RESOLUTION
        // ==============================================

        // Optional sixth argument controls image width.
        // Maintain a cinematic 16:9 aspect ratio.

        let width: u32 = env::args()
            .nth(6)
            .unwrap_or_else(|| "640".into())
            .parse()?;

        if width < 16
            || width % 16 != 0
            || width > 7680
        {

            return Err(
                "Width must be a multiple of 16 \
                 between 16 and 7680."
                    .into()
            );
        }

        let height = width / 16 * 9;


        // ==============================================
        // CINEMATIC CAMERA
        // ==============================================

        let mut camera = Camera::new(

            festival::CAMERA_EYE,

            festival::CAMERA_TARGET,

            Vec3::Y,

            width as f32 / height as f32,

            festival::CAMERA_FOV,
        );


        // ==============================================
        // CHUNK 3: JITTERED SUPERSAMPLING
        // ==============================================

        let spp: u32 = env::args()
            .nth(2)
            .unwrap_or_else(|| "16".into())
            .parse()?;

        let grid_size = match spp {

            1 => 1,

            4 => 2,

            16 => 4,

            64 => 8,

            256 => 16,

            _ => {

                return Err(
                    "Use 1, 4, 16, 64 or 256 SPP."
                        .into()
                );
            }
        };


        // ==============================================
        // CHUNK 4: AREA LIGHTS AND SOFT SHADOWS
        // ==============================================

        let area_samples: u32 = env::args()
            .nth(3)
            .unwrap_or_else(|| "1".into())
            .parse()?;

        scene.area_light_grid =
            match area_samples {

                1 => 1,

                4 => 2,

                16 => 4,

                64 => 8,

                _ => {

                    return Err(
                        "Use 1, 4, 16 or 64 \
                         area-light samples."
                            .into()
                    );
                }
            };


        // ==============================================
        // CHUNK 5: THIN-LENS CAMERA
        // ==============================================

        // Smaller aperture for gentle,
        // photographic depth of field.

        let aperture: f32 = env::args()
            .nth(4)
            .unwrap_or_else(|| "0.12".into())
            .parse()?;


        // Automatically focus on the boat.

        let auto_focus =
            (
                festival::BOAT_FOCUS
                - camera.eye()
            )
            .dot(camera.forward());


        // The user can specify a numeric focus
        // distance or use "auto".

        let focus_arg = env::args()
            .nth(5)
            .unwrap_or_else(|| "auto".into());

        let focus: f32 =
            if focus_arg == "auto" {

                auto_focus

            } else {

                focus_arg.parse()?
            };


        // Validate the camera settings.

        if !aperture.is_finite()
            || aperture < 0.0
            || !focus.is_finite()
            || focus <= 0.0
        {

            return Err(
                "Aperture must be finite and \
                 nonnegative; focus must be \
                 finite and positive."
                    .into()
            );
        }

        camera.set_depth_of_field(
            aperture,
            focus,
        );


        // ==============================================
        // RENDER THE FESTIVAL
        // ==============================================

        fs::create_dir_all("output")?;

        println!("");
        println!("Rendering cinematic lantern festival");
        println!("-----------------------------------");
        println!("Resolution: {width} x {height}");
        println!("Camera samples: {spp}");
        println!("Area samples: {area_samples}");
        println!("Aperture radius: {aperture:.2}");
        println!("Focus distance: {focus:.2}");
        println!("-----------------------------------");


        let start =
            std::time::Instant::now();

        let film = render_sampled(

            &camera,

            &scene,

            width,

            height,

            // Deep purple nighttime background.
            [30, 22, 42],

            grid_size,
        );

        let elapsed = start.elapsed();


        // ==============================================
        // SAVE THE IMAGE
        // ==============================================

        let filename = format!(
            "output/festival_cinematic_\
             {width}w_{spp}spp_\
             {area_samples}area_\
             ap{aperture:.2}_focus{focus:.2}.png"
        );

        // Save the original ray-traced image.
        film.save_png(&filename)?;

        println!("Saved {filename}");

        // Generate the cinematic bloom version.
        let bloom_filename = filename.replace(
            ".png",
            "_bloom.png",
        );

        bloom_file(
            &filename,
            &bloom_filename,
            BloomSettings::default(),
        )?;

        println!(
            "Saved cinematic image: {}",
            bloom_filename
        );

        println!(
            "Rendering time: {:.2} seconds",
            elapsed.as_secs_f64()
        );

        return Ok(());
    }


    // ==================================================
    // ORIGINAL ASSIGNMENT RENDERING MODES
    // ==================================================

    let scene =
        scene_for_mode(&mode)?;

    fs::create_dir_all("output")?;

    let views: Vec<(&str, Vec3, Vec3)> =

        if mode == "earth" {

            vec![
                (
                    "earth_final.png",
                    Vec3::new(0.0, 0.2, 5.4),
                    Vec3::ZERO,
                ),
            ]

        } else if mode == "pyramid" {

            vec![
                (
                    "pyramid_test.png",
                    Vec3::new(3.0, 2.5, 5.5),
                    Vec3::new(0.0, 0.7, 0.0),
                ),
            ]

        } else if mode == "teapot" {

            vec![
                (
                    "public_teapot_test.png",
                    Vec3::new(5.0, 3.5, 8.0),
                    Vec3::new(0.0, 1.2, 0.0),
                ),
            ]

        } else {

            vec![

                (
                    "vase_front.png",
                    Vec3::new(0.0, 2.6, 7.2),
                    Vec3::new(0.0, 1.35, 0.0),
                ),

                (
                    "vase_left.png",
                    Vec3::new(-5.6, 3.2, 5.4),
                    Vec3::new(0.0, 1.35, 0.0),
                ),

                (
                    "vase_high.png",
                    Vec3::new(4.7, 5.2, 5.0),
                    Vec3::new(0.0, 1.2, 0.0),
                ),

            ]
        };


    for (name, eye, target) in views {

        let camera = Camera::new(

            eye,

            target,

            Vec3::Y,

            WIDTH as f32 / HEIGHT as f32,

            if mode == "earth" {
                41.0
            } else {
                43.0
            },
        );

        println!("Rendering {name}...");

        let film = if mode == "earth" {

            render_earth(
                &camera,
                &scene,
                WIDTH,
                HEIGHT,
            )

        } else {

            render(
                &camera,
                &scene,
                WIDTH,
                HEIGHT,
                [22, 25, 34],
            )
        };

        film.save_png(
            format!("output/{name}")
        )?;

        println!("Saved output/{name}");
    }

    Ok(())
}
