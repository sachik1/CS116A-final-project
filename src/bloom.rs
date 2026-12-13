use glam::Vec3;
use image::{Rgb, RgbImage};
use std::path::Path;

// ======================================================
// BLOOM CONFIGURATION
// ======================================================

#[derive(Debug, Clone, Copy)]
pub struct BloomSettings {
    pub threshold: f32,
    pub strength: f32,
    pub radius: usize,
    pub sigma: f32,
}

impl Default for BloomSettings {
    fn default() -> Self {
        Self {
            threshold: 0.50,
            strength: 0.65,
            radius: 12,
            sigma: 5.0,
        }
    }
}

// ======================================================
// GAUSSIAN KERNEL
// ======================================================

fn gaussian_kernel(
    radius: usize,
    sigma: f32,
) -> Vec<f32> {
    let mut kernel = Vec::new();
    let mut total = 0.0;

    for i in 0..=(radius * 2) {
        let x = i as f32 - radius as f32;

        let weight =
            (-x * x / (2.0 * sigma * sigma))
                .exp();

        kernel.push(weight);
        total += weight;
    }

    // Normalize so brightness is preserved.
    for weight in &mut kernel {
        *weight /= total;
    }

    kernel
}

// ======================================================
// SEPARABLE GAUSSIAN BLUR
// ======================================================

fn gaussian_blur(
    pixels: &[Vec3],
    width: usize,
    height: usize,
    radius: usize,
    sigma: f32,
) -> Vec<Vec3> {
    let kernel = gaussian_kernel(radius, sigma);

    let mut horizontal =
        vec![Vec3::ZERO; width * height];

    let mut vertical =
        vec![Vec3::ZERO; width * height];

    // Horizontal blur pass.
    for y in 0..height {
        for x in 0..width {
            let mut color = Vec3::ZERO;

            for (i, &weight) in
                kernel.iter().enumerate()
            {
                let offset =
                    i as isize - radius as isize;

                let sx =
                    (x as isize + offset)
                        .clamp(
                            0,
                            width as isize - 1,
                        ) as usize;

                color +=
                    pixels[y * width + sx]
                    * weight;
            }

            horizontal[y * width + x] = color;
        }
    }

    // Vertical blur pass.
    for y in 0..height {
        for x in 0..width {
            let mut color = Vec3::ZERO;

            for (i, &weight) in
                kernel.iter().enumerate()
            {
                let offset =
                    i as isize - radius as isize;

                let sy =
                    (y as isize + offset)
                        .clamp(
                            0,
                            height as isize - 1,
                        ) as usize;

                color +=
                    horizontal[sy * width + x]
                    * weight;
            }

            vertical[y * width + x] = color;
        }
    }

    vertical
}

// ======================================================
// APPLY BLOOM
// ======================================================

pub fn apply_bloom(
    image: &RgbImage,
    settings: BloomSettings,
) -> RgbImage {
    let width = image.width() as usize;
    let height = image.height() as usize;

    let mut original =
        Vec::with_capacity(width * height);

    let mut bright =
        Vec::with_capacity(width * height);

    // Step 1: Extract bright pixels.
    for pixel in image.pixels() {
        let color = Vec3::new(
            pixel[0] as f32 / 255.0,
            pixel[1] as f32 / 255.0,
            pixel[2] as f32 / 255.0,
        );

        original.push(color);

        let brightness =
            color.x.max(color.y).max(color.z);

        // Smooth brightness threshold.
        let weight = (
            (brightness - settings.threshold)
            / (1.0 - settings.threshold)
        )
        .clamp(0.0, 1.0);

        bright.push(color * weight * weight);
    }

    // Scale the glow with image resolution.
    let scale = width as f32 / 640.0;

    let radius = (
        settings.radius as f32 * scale
    )
    .round()
    .max(1.0) as usize;

    let sigma =
        (settings.sigma * scale).max(0.5);

    // Step 2: Generate a close, concentrated glow.
    let near_glow = gaussian_blur(
        &bright,
        width,
        height,
        radius,
        sigma,
    );

    // Step 3: Generate a wider atmospheric glow.
    let wide_glow = gaussian_blur(
        &bright,
        width,
        height,
        radius * 2,
        sigma * 2.0,
    );

    let mut output = RgbImage::new(
        width as u32,
        height as u32,
    );

    // Step 4: Combine original image and glow.
    for y in 0..height {
        for x in 0..width {
            let i = y * width + x;

            let glow =
                near_glow[i] * 0.70
                + wide_glow[i] * 0.30;

            let color = (
                original[i]
                + glow * settings.strength
            )
            .clamp(Vec3::ZERO, Vec3::ONE);

            output.put_pixel(
                x as u32,
                y as u32,
                Rgb([
                    (color.x * 255.0).round() as u8,
                    (color.y * 255.0).round() as u8,
                    (color.z * 255.0).round() as u8,
                ]),
            );
        }
    }

    output
}

// ======================================================
// APPLY BLOOM TO AN EXISTING PNG
// ======================================================

pub fn bloom_file(
    input: impl AsRef<Path>,
    output: impl AsRef<Path>,
    settings: BloomSettings,
) -> image::ImageResult<()> {
    let original =
        image::open(input)?.to_rgb8();

    let result =
        apply_bloom(&original, settings);

    result.save(output)?;

    Ok(())
}

// ======================================================
// UNIT TESTS
// ======================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gaussian_kernel_is_normalized() {
        let kernel = gaussian_kernel(12, 5.0);

        let sum: f32 = kernel.iter().sum();

        assert!((sum - 1.0).abs() < 0.0001);
    }

    #[test]
    fn black_image_remains_black() {
        let image = RgbImage::new(16, 16);

        let result = apply_bloom(
            &image,
            BloomSettings::default(),
        );

        for pixel in result.pixels() {
            assert_eq!(*pixel, Rgb([0, 0, 0]));
        }
    }

    #[test]
    fn bright_pixel_produces_glow() {
        let mut image = RgbImage::new(32, 32);

        image.put_pixel(
            16,
            16,
            Rgb([255, 200, 100]),
        );

        let result = apply_bloom(
            &image,
            BloomSettings::default(),
        );

        assert!(result.get_pixel(17, 16)[0] > 0);
    }
}
