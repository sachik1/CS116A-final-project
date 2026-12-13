use rand::Rng;

/// Generate stratified jittered samples inside a pixel.
///
/// Each sample contains an X and Y offset between 0 and 1.
pub fn jittered_samples<R: Rng + ?Sized>(
    grid_size: u32,
    rng: &mut R,
) -> Vec<(f32, f32)> {
    assert!(grid_size > 0);

    // Preserve the original center sample for 1 SPP.
    if grid_size == 1 {
        return vec![(0.5, 0.5)];
    }

    let mut samples = Vec::with_capacity(
        (grid_size * grid_size) as usize
    );

    for row in 0..grid_size {
        for col in 0..grid_size {
            let jitter_x = rng.gen::<f32>();
            let jitter_y = rng.gen::<f32>();

            let sample_x =
                (col as f32 + jitter_x)
                / grid_size as f32;

            let sample_y =
                (row as f32 + jitter_y)
                / grid_size as f32;

            samples.push((sample_x, sample_y));
        }
    }

    samples
}

/// Convert a uniformly distributed square sample
/// into a uniformly distributed circular lens sample.
pub fn sample_disk(
    u: f32,
    v: f32,
) -> (f32, f32) {
    let radius = u.sqrt();

    let theta =
        2.0 * std::f32::consts::PI * v;

    let x = radius * theta.cos();
    let y = radius * theta.sin();

    (x, y)
}

/// Generate stratified samples across the camera lens.
pub fn stratified_lens_samples<R: Rng + ?Sized>(
    grid_size: u32,
    rng: &mut R,
) -> Vec<(f32, f32)> {

    let square_samples =
        jittered_samples(grid_size, rng);

    let mut lens_samples: Vec<(f32, f32)> =
        square_samples
            .into_iter()
            .map(|(u, v)| sample_disk(u, v))
            .collect();

    // Shuffle to avoid correlations between
    // pixel sampling and lens sampling.
    use rand::seq::SliceRandom;

    lens_samples.shuffle(rng);

    lens_samples
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::{rngs::StdRng, SeedableRng};

    #[test]
    fn test_sample_count() {
        let mut rng = StdRng::seed_from_u64(42);
        let samples = jittered_samples(4, &mut rng);

        assert_eq!(samples.len(), 16);
    }

    #[test]
    fn test_sample_bounds() {
        let mut rng = StdRng::seed_from_u64(42);

        for (x, y) in jittered_samples(4, &mut rng) {
            assert!(x >= 0.0 && x < 1.0);
            assert!(y >= 0.0 && y < 1.0);
        }
    }

    #[test]
    fn test_center_sample() {
        let mut rng = StdRng::seed_from_u64(42);

        assert_eq!(
            jittered_samples(1, &mut rng),
            vec![(0.5, 0.5)]
        );
    }

    #[test]
    fn test_one_sample_per_cell() {
        let mut rng = StdRng::seed_from_u64(42);
        let samples = jittered_samples(4, &mut rng);

        for (i, (x, y)) in samples.iter().enumerate() {
            let col = (i % 4) as f32;
            let row = (i / 4) as f32;

            assert!(*x >= col / 4.0);
            assert!(*x < (col + 1.0) / 4.0);

            assert!(*y >= row / 4.0);
            assert!(*y < (row + 1.0) / 4.0);
        }
    }

    #[test]
    fn test_stratified_lens_samples() {
        let mut rng = StdRng::seed_from_u64(42);

        let samples =
            stratified_lens_samples(8, &mut rng);

        assert_eq!(samples.len(), 64);

        for (x, y) in samples {
            assert!(
                x * x + y * y <= 1.00001
            );
        }
    }
}