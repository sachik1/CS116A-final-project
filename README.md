# Lantern Festival
### Cinematic Distributed Ray Tracing in Rust

**Author:** Sachi Kelkar  
**Course:** CS 116A — Computer Graphics  
**University:** San José State University  
**Semester:** Fall 2026  
**Project Option:** D — Distributed Ray Tracing  

---

## Final Render

![Final Lantern Festival](results/final/hero.png)

## 1. Project Overview

Lantern Festival is a cinematic computer graphics project
inspired by the floating lantern scene in Disney's Tangled.

The project extends a custom ray tracer developed in Rust
throughout CS 116A to render a nighttime environment
featuring a wooden boat, glowing paper lanterns, reflective
water and cinematic depth of field.

The primary objective is to investigate distributed ray
tracing techniques, including jittered supersampling,
rectangular area-light sampling and thin-lens depth of field.

Additional enhancements include emissive materials,
recursive reflections, procedural water ripples, Gaussian
bloom and parallel rendering.

The wooden boat was modeled in Blender and exported as
Wavefront OBJ files. The final image was rendered using
the custom Rust ray tracer rather than Blender.

## 2. Project Objectives

- Extend the existing course ray tracer.
- Implement stratified jittered supersampling.
- Reduce visible aliasing around geometry.
- Implement rectangular area lights and soft shadows.
- Implement an adjustable thin-lens camera.
- Investigate visual quality versus computational cost.
- Create a cohesive cinematic environment.
- Improve rendering performance through parallelism.

## Relevant Course Lectures

- **Sampling and Distributed Ray Tracing:** jittered pixel sampling, rectangular area lights and thin-lens sampling (`src/sampling.rs`, `src/light.rs`, `src/camera.rs`, `src/render.rs`).
- **Meshes and Mesh Rendering:** indexed triangles, OBJ loading and custom boat geometry (`src/polymesh.rs`, `src/festival.rs`).
- **Refraction and Fresnel:** angle-dependent reflectivity using an artistic Schlick-style approximation (`src/render.rs`, `src/material.rs`). The festival does not simulate water refraction.

## 3. Implemented Techniques

### 3.1 Stratified Jittered Supersampling

Each pixel is divided into a grid of sampling regions.

A randomly jittered camera ray is generated inside each
region. The resulting colors are averaged to determine
the final pixel color.

The renderer supports:

- 1 sample per pixel
- 4 samples per pixel
- 16 samples per pixel
- 64 samples per pixel
- 256 samples per pixel

The technique reduces visible aliasing around lanterns,
boat geometry and reflective surfaces.

### 3.2 Rectangular Area Lights

A rectangular area light is represented using a center
position and two spanning vectors.

Sample positions are calculated across its surface.

For every sampled position, a shadow ray determines
whether the light is visible from the intersection point.

The final illumination contribution is calculated by
averaging the individual light samples.

This produces partial shadows and approximates the
appearance of soft shadows from finite-sized light sources.

### 3.3 Thin-Lens Depth of Field

The camera supports a configurable aperture radius and
focal distance.

Instead of originating every camera ray at the same
position, rays are generated from sampled locations on
a circular lens.

The rays converge toward points on a common focal plane.

Objects near the focal plane remain sharp, while objects
at different distances appear blurred.

An aperture radius of zero produces a pinhole camera.

### 3.4 Polygonal Mesh Rendering

The wooden boat was designed in Blender and exported
using the Wavefront OBJ format.

The boat contains three separate mesh components:

| Component | Vertices | Triangles |
|---|---:|---:|
| Hull | 450 | 896 |
| Benches | 48 | 88 |
| Rim | 96 | 192 |
| Total | 594 | 1176 |

Lantern geometry is generated procedurally.

Foreground lanterns use detailed polygonal meshes, while
distant lanterns use simplified geometry.

The boat contains 1,176 triangles. Additional procedural
lantern geometry increases the total scene triangle count.

### 3.5 Emissive Materials

The material structure includes an emission component.

Emission contributes directly to the surface color,
allowing lanterns to appear luminous even when they
receive limited external illumination.

Additional warm point lights and a rectangular area light
approximate the illumination of the boat and nearby water.

This is an artistic approximation rather than physically
based global illumination.

### 3.6 Recursive Water Reflections

When a camera ray intersects the reflective water plane,
a secondary reflection ray is generated.

The reflection direction is calculated using:

    R = D - 2(D dot N)N

where:

- D is the incoming ray direction.
- N is the surface normal.
- R is the reflected ray direction.

The reflected ray is traced through the scene to determine
the reflected color.

The reflected color is blended with the local water shading.

Reflection depth is limited to one secondary bounce to
control rendering cost.

### 3.7 Procedural Water Ripples

The water surface normal is perturbed using deterministic
sine and cosine functions.

These perturbations distort the reflection direction
and simulate the appearance of gently rippling water
without requiring additional mesh geometry.

An artistic Schlick-style Fresnel approximation increases
reflectivity at grazing viewing angles.

### 3.8 Gaussian Bloom

Bloom creates soft halos around bright lanterns.

The implementation uses four stages:

1. Extract bright pixels using a brightness threshold.
2. Apply horizontal Gaussian convolution.
3. Apply vertical Gaussian convolution.
4. Add the blurred highlights to the original image.

A separable Gaussian filter reduces the computational
cost compared with direct two-dimensional convolution.

Bloom is implemented as an LDR image-space effect.

It can also be applied independently to an existing PNG
without rerendering the scene.

### 3.9 Parallel Rendering

The renderer uses Rayon to distribute image rows across
multiple CPU worker threads.

Each pixel receives deterministic random seeds for camera,
lens and light sampling.

This allows reproducible rendering regardless of the
order in which worker threads complete their tasks.

The renderer reports:

- Number of worker threads
- Total primary camera rays
- Percentage completed
- Number of completed image rows
- Elapsed rendering time
- Estimated remaining time

### 3.10 Nighttime Environment

The nighttime sky is generated procedurally using a
direction-dependent color gradient.

Warm purple colors near the horizon transition into
deep midnight blue at higher viewing angles.

Reflection rays can sample the same sky environment.

## 4. Software and Tools

- Rust
- Cargo
- Blender
- Git and GitHub
- Visual Studio Code

Rust libraries:

- glam: vector mathematics
- rand: stochastic sampling
- image: image loading and PNG output
- rayon: parallel computation

## 5. Building the Project

Clone the repository and navigate to the project root.

Build the release version:

    cargo build --release

Run the unit tests:

    cargo test

## 6. Running the Renderer

Command-line format:

    cargo run --release -- festival SPP AREA APERTURE FOCUS WIDTH

| Argument | Description |
|---|---|
| SPP | Camera samples per pixel |
| AREA | Samples per rectangular area light |
| APERTURE | Thin-lens aperture radius |
| FOCUS | Focus distance or auto |
| WIDTH | Image width in pixels |

The image uses a 16:9 aspect ratio.

The width must be a multiple of 16 between 16 and 7680.

Supported camera sample counts:

    1, 4, 16, 64, 256

Supported area-light sample counts:

    1, 4, 16, 64

### Quick Preview

    cargo run --release -- festival 4 1 0.0 auto 320

### Cinematic Preview

    cargo run --release -- festival 16 1 0.06 auto 640

### HD Rendering

    cargo run --release -- festival 16 4 0.06 auto 1280

### High-Sample HD Rendering

    cargo run --release -- festival 64 4 0.06 auto 1280

High-resolution renders with large sample counts may
require substantial computation time.

Generated images are saved in the output directory.

Both the original rendered image and a bloom-enhanced
version are produced by festival mode.

### Standalone Bloom Mode

    cargo run --release -- bloom input.png output.png 0.45 0.65

The final two arguments represent bloom strength and
brightness threshold.

Replace input.png with the path to an existing image.

### Reproducing Comparisons on the Current Scene

Run from the repository root. Use the original (non-bloom) PNGs for technical comparisons. These commands reproduce the sampling configurations on the current scene, not the archived early scene or its recorded timings.

```bash
# Supersampling: vary camera samples only.
for spp in 1 4 16 64; do
  cargo run --release -- festival "$spp" 1 0.0 auto 640
done

# Area lighting: vary area samples only.
for area in 1 4 16 64; do
  cargo run --release -- festival 1 "$area" 0.0 auto 320
done

# Pinhole versus thin lens; same camera and sampling.
cargo run --release -- festival 16 1 0.0 auto 320
cargo run --release -- festival 16 1 0.20 auto 320

# Move the focus plane while holding aperture constant.
cargo run --release -- festival 16 1 0.20 5.0 320
cargo run --release -- festival 16 1 0.20 18.0 320

# Sampling-noise comparison; same aperture and focus.
cargo run --release -- festival 4 1 0.20 auto 320
cargo run --release -- festival 64 1 0.20 auto 320
```

Save any existing images with matching output filenames before running these commands because the renderer can overwrite them.

## 7. Source Code Organization

| File | Purpose |
|---|---|
| main.rs | Command-line interface and image output |
| festival.rs | Festival scene construction |
| render.rs | Shading, sampling, reflections and parallel rendering |
| camera.rs | Pinhole and thin-lens camera |
| sampling.rs | Stratified pixel and lens sampling |
| material.rs | Material properties |
| light.rs | Point and rectangular area lights |
| polymesh.rs | OBJ loading and polygonal mesh rendering |
| scene.rs | Scene objects and lighting |
| shape.rs | Shape interface and hit records |
| plane.rs | Plane intersections |
| sphere.rs | Sphere intersections |
| ray.rs | Ray representation |
| film.rs | Image storage and PNG output |
| bloom.rs | Gaussian bloom post-processing |

## 8. Experimental Results

The following measurements were recorded throughout
project development.

The early sampling experiments were conducted before
the final cinematic enhancements and parallel renderer.

Therefore, measurements across different development
stages should not be treated as controlled comparisons
of identical scenes.

### Experiment A: Anti-Aliasing

Resolution: 640 x 360

The camera sample count was varied to investigate
the relationship between image quality and rendering time.

| SPP | Sampling Grid | Rendering Time | Relative Cost |
|---:|---:|---:|---:|
| 1 | 1 x 1 | 17.53 s | 1.00x |
| 4 | 2 x 2 | 60.62 s | 3.46x |
| 16 | 4 x 4 | 225.32 s | 12.85x |
| 64 | 8 x 8 | 778.19 s | 44.39x |

#### Visual Comparison

| 1 SPP | 4 SPP |
|---|---|
| ![1 SPP](results/supersampling/1spp.png) | ![4 SPP](results/supersampling/4spp.png) |

| 16 SPP | 64 SPP |
|---|---|
| ![16 SPP](results/supersampling/16spp.png) | ![64 SPP](results/supersampling/64spp.png) |

#### Analysis

Increasing the sample count from 1 to 64 increased
rendering time from 17.53 seconds to 778.19 seconds.

This represents a 44.39-fold increase in rendering time.

Higher sample counts improve the approximation of pixel
colors by averaging additional camera rays, reducing
aliasing at increased computational cost.

The results demonstrate the importance of balancing
sampling density and rendering performance.

### Experiment B: Rectangular Area-Light Sampling

Timing benchmark resolution: 320 x 180

Archived visual comparison resolution: 640 x 360

Camera samples per pixel: 1

| Area-Light Samples | Rendering Time | Relative Cost |
|---:|---:|---:|
| 1 | 12.09 s | 1.00x |
| 4 | 21.26 s | 1.76x |
| 16 | 60.32 s | 4.99x |
| 64 | 208.45 s | 17.24x |

The timing log and the archived images have different resolutions. The recorded times are not the measured times of the displayed PNGs.

#### Noise-versus-Samples Comparison

| 1 Sample | 4 Samples |
|---|---|
| ![1 Area Sample](results/soft_shadows/1area.png) | ![4 Area Samples](results/soft_shadows/4area.png) |

| 16 Samples | 64 Samples |
|---|---|
| ![16 Area Samples](results/soft_shadows/16area.png) | ![64 Area Samples](results/soft_shadows/64area.png) |

#### Analysis

Increasing the number of area-light samples from 1 to 64
increased rendering time from 12.09 seconds to 208.45
seconds.

This represents a 17.24-fold increase in rendering time.

Additional area-light samples require additional shadow
rays, increasing computational cost.

However, higher sampling densities improve the estimation
of partial light visibility and reduce noise within
soft-shadow boundaries.

### Experiment C: Depth of Field

Timing benchmark resolution: 320 x 180

Archived visual comparison resolution: 640 x 360

Camera samples per pixel: 4

Area-light samples: 1

| Focus Configuration | Rendering Time |
|---|---:|
| Pinhole | 47.33 s |
| Foreground | 47.60 s |
| Boat | 47.50 s |
| Background | 47.48 s |

#### Analysis

The average rendering time was approximately 47.48 seconds.

The maximum difference between any two configurations
was 0.27 seconds.

Compared with the pinhole camera, the largest observed
rendering-time increase was approximately 0.57%.

These results indicate that adjusting the camera's
focal configuration introduced relatively little
additional computation at a fixed sample count.

The thin-lens camera changes the origin and direction
of each sampled ray without necessarily increasing
the total number of primary rays.

Additional sampling may still be necessary to reduce
visible noise in strongly blurred regions.

The timing log and the archived images have different resolutions. The recorded times are not attributed to the displayed PNGs.

| Pinhole (aperture 0, focus 10) | Foreground (aperture 0.60, focus 5) |
|---|---|
| ![Pinhole](results/depth_of_field/festival_4spp_1area_ap0.00_focus10.00.png) | ![Foreground](results/depth_of_field/festival_4spp_1area_ap0.60_focus5.00.png) |

| Boat focus (aperture 0.60, focus 10) | Background (aperture 0.60, focus 23) |
|---|---|
| ![Boat focus](results/depth_of_field/festival_4spp_1area_ap0.60_focus10.00.png) | ![Background](results/depth_of_field/festival_4spp_1area_ap0.60_focus23.00.png) |

The archived images use 4 SPP and one area-light sample according to their filenames.

### Experiment D: Parallel Rendering

The later cinematic renderer was tested using eight
Rayon worker threads.

| Parameter | Quick Preview | Cinematic Preview |
|---|---:|---:|
| Resolution | 320 x 180 | 640 x 360 |
| Camera SPP | 4 | 16 |
| Area Samples | 1 | 1 |
| Aperture Radius | 0.00 | 0.06 |
| Focus Distance | 6.35 | 6.35 |
| Worker Threads | 8 | 8 |
| Primary Rays | 230400 | 3686400 |
| Boat Triangles | 1176 | 1176 |
| Rendering Time | 7.70 s | 111.04 s |

#### Analysis

The parallel renderer completed a 320 x 180 preview
with four samples per pixel in 7.70 seconds.

The higher-quality 640 x 360 preview with sixteen
samples per pixel completed in 111.04 seconds.

The cinematic preview generated sixteen times as many
primary camera rays as the quick preview.

The rendering time increased by approximately 14.42 times.

An earlier pinhole rendering experiment at 320 x 180,
four camera samples and one area-light sample took
47.33 seconds.

A later parallel rendering configuration using the
same resolution and sample counts took 7.70 seconds.

This represents an observed rendering-time reduction
of approximately 83.73 percent across development
versions.

Because the scene and renderer were modified between
these experiments, this comparison is not a controlled
measurement of parallel speedup alone.

A controlled parallel benchmark can be reproduced using:

    RAYON_NUM_THREADS=1 cargo run --release -- festival 4 1 0.0 auto 320

    RAYON_NUM_THREADS=8 cargo run --release -- festival 4 1 0.0 auto 320

### Benchmark Environment

- Computer: Apple MacBook Air
- Processor model and memory: not recorded in archived logs
- Operating system: macOS
- Parallel worker threads: 8
- Boat mesh triangles: 1176
- Additional geometry: procedural lantern meshes and an analytical water plane
- Total scene triangle count: not recorded in archived benchmark logs
- Earlier benchmark thread counts: not recorded in the supplied timing summaries
- Build configuration: Rust release mode

Raw benchmark logs:

- [Anti-aliasing](results/benchmarks/benchmarkTestsForSceneRender.txt)
- [Area lights](results/benchmarks/benchmarkForShadows.txt)
- [Depth of field](results/benchmarks/DepthOfFieldBenchmark.txt)
- [Parallel preview logs](results/benchmarks/finalRenderingsComparisons.txt)

## 9. Bloom Comparison

The Gaussian bloom implementation supports adjustable
strength and brightness threshold values.

Three artistic configurations were evaluated.

| Subtle | Balanced | Dreamy |
|---|---|---|
| ![Subtle](results/bloom/bloom_subtle.png) | ![Balanced](results/bloom/bloom_balanced.png) | ![Dreamy](results/bloom/bloom_dreamy.png) |

Bloom was introduced to create smooth halos around
luminous lanterns without relying on excessive optical
blur.

Unlike thin-lens depth of field, bloom spreads bright
image regions into neighboring pixels as a post-processing
effect.

## Technique Before-and-After Comparison

The archived original-scene images compare a pinhole camera with a thin-lens camera. Both are 640 x 360, with 4 SPP, one area-light sample and a nominal focus distance of 10. The aperture changes from 0 to 0.60.

| Before: Pinhole | After: Thin lens |
|---|---|
| ![Before](results/depth_of_field/festival_4spp_1area_ap0.00_focus10.00.png) | ![After](results/depth_of_field/festival_4spp_1area_ap0.60_focus10.00.png) |

The supersampling and area-light comparisons above provide additional evidence of the other two core techniques.

## 10. Rendering Artifacts and Solutions

### Artifact 1: Depth-of-Field Sampling Noise

During development, large aperture values caused visible
grain around bright, out-of-focus lanterns.

A finite number of lens samples produced substantial
variation between rays intersecting emissive lanterns
and rays intersecting the dark nighttime background.

The issue was investigated by disabling depth of field.

The resulting reduction in grain indicated that lens
sampling was a significant contributor.

The solution included:

- Reducing the aperture radius.
- Increasing camera sampling density.
- Increasing image resolution.
- Controlling lantern emission.
- Applying Gaussian bloom.

These adjustments preserved the cinematic appearance
while reducing unwanted visual noise.

#### Visual Comparison: Increasing Camera Samples

| Before: 4 SPP | After: 16 SPP |
|---|---|
| ![Noisy depth of field](results/depth_of_field/festival_4spp_1area_ap0.60_focus10.00.png) | ![Higher sampling density](results/depth_of_field/festival_16spp_1area_ap0.60_focus10.00.png) |

Both archived images are 640 x 360 and their filenames indicate aperture 0.60, focus distance 10 and one area-light sample. Increasing camera samples is intended to reduce lens-sampling noise while retaining depth of field. The archive does not record the exact source revision for each image.

Other development images are available in [results/artifacts/](results/artifacts/).

### Artifact 2: Excessive Rendering Time

High-resolution renders with large sample counts were
computationally expensive in the original sequential
renderer.

The renderer performs linear intersection tests across
polygonal mesh triangles, increasing the cost of complex
scenes.

Parallel row rendering was implemented using Rayon.

Progress reporting was also added to make rendering
easier to monitor.

### Artifact 3: Boat and Water Intersection

During scene development, portions of the wooden boat
appeared submerged underneath the water plane.

The boat's vertical translation was adjusted to improve
its positioning relative to the water surface.

The camera framing and autofocus target were also
adjusted to keep the boat visible and in focus.

## 11. Development Process

The project was developed incrementally through the
following stages:

1. Initial scene setup.
2. Blender boat modeling and procedural lanterns.
3. Jittered supersampling.
4. Rectangular area lights and soft shadows.
5. Thin-lens depth of field.
6. Emissive lanterns and Gaussian bloom.
7. Recursive water reflections and procedural ripples.
8. Parallel rendering and final artistic refinements.

Development images are available in:

    results/development/

## 12. Limitations

The renderer currently uses linear polygonal mesh
intersection tests rather than a bounding volume hierarchy.

This limits performance when rendering complex scenes
with high sampling densities.

Water ripples are simulated through normal perturbation
rather than physical wave geometry.

Lantern illumination uses emissive materials and helper
lights rather than full global illumination.

Bloom is applied to an LDR image rather than an HDR
radiance buffer.

The water reflection model uses a deterministic reflected
ray and procedural normal perturbation. It does not
implement a full importance-sampled glossy BRDF.

## 13. Future Improvements

Potential extensions include:

- Bounding volume hierarchy acceleration.
- Physically based material models.
- Importance-sampled glossy reflections.
- Procedural wooden textures.
- HDR rendering and tone mapping.
- Physically based water simulation.
- Volumetric atmospheric effects.
- Animated lanterns and water.
- GPU-accelerated rendering.

## 14. Academic References

### Distributed Ray Tracing

Cook, R. L., Porter, T., and Carpenter, L. (1984).
Distributed Ray Tracing.
ACM SIGGRAPH, 18(3), 137-145.

https://graphics.pixar.com/library/DistributedRayTracing/paper.pdf

This paper provides the theoretical foundation for
distributed ray sampling across camera lenses and light
sources.

It directly relates to the project's implementation
of depth of field and soft shadows.

### Stochastic Sampling in Computer Graphics

Cook, R. L. (1986).
Stochastic Sampling in Computer Graphics.
ACM Transactions on Graphics, 5(1), 51-72.

https://doi.org/10.1145/7529.8927

This paper provides academic grounding for stochastic
sampling and the relationship between sampling,
aliasing and image noise.

It relates to the implementation of stratified jittered
supersampling.

### Generating Antialiased Images at Low Sampling Densities

Mitchell, D. P. (1987).
Generating Antialiased Images at Low Sampling Densities.
ACM SIGGRAPH, 21(4), 65-72.

https://doi.org/10.1145/37402.37410

This paper provides additional context for the
relationship between sampling density and antialiased
image quality.

It relates to the project's comparison of rendering
quality at different camera sample counts.

## 15. Asset Credits

- Wooden boat: modeled in Blender for this project.
- Lanterns: procedurally generated geometry.
- Water: procedural reflective plane.
- Sky: procedural color gradient.
- Artistic inspiration: Tangled (2010),
  Walt Disney Animation Studios.

The final festival scene does not use extracted Disney
character models or film imagery.

The project extends the ray tracer developed through
previous CS 116A course assignments. The inherited Earth texture and vase, table, floor, backdrop and teapot assets are retained for legacy rendering modes; their original source credits are not recorded in the supplied archive. They are not used by the festival scene.

## 16. AI Assistance

ChatGPT was used during project development for
implementation guidance, code generation, debugging,
technical explanations, artistic refinement and
documentation assistance.

The scene was developed incrementally and tested
through rendering experiments on the local computer.

The experimental timing measurements were obtained
from actual renderer executions.

## 17. Conclusion

This project demonstrates how distributed ray tracing
techniques can improve the visual quality of a
computer-generated scene.

Stratified jittered supersampling reduces aliasing,
rectangular area-light sampling approximates soft shadows,
and a thin-lens camera produces optical depth of field.

Additional techniques, including emissive materials,
recursive reflections, procedural water ripples and
Gaussian bloom, contribute to the cinematic appearance.

The experiments demonstrate the trade-off between
sampling quality and computational cost.

Parallel rendering improves the practicality of producing
higher-quality images while maintaining the custom
ray tracer's rendering features.

The final scene combines technical computer graphics
concepts with artistic scene design to recreate the
atmosphere of a nighttime lantern festival.

## 18. Submission Materials

- [Final hero image](results/final/hero.png)
- [Experiment images and benchmark logs](results/benchmarks)
- [Original Blender boat model](assets/boat.blend)
- Poster PDF and PowerPoint source: https://drive.google.com/file/d/1R1FZV35fbYt2rfuco5PfFC-6_nuE6tta/view?usp=sharing
- Five-minute narrated demonstration video: https://drive.google.com/file/d/15L9qyD4mFgjqmwtDhnbFpW04Nh_NPnw2/view?usp=sharing
