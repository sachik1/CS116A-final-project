use image::{Rgb, RgbImage};
use std::path::Path;

pub type Color = [u8; 3];

pub struct Film {
    width: u32,
    height: u32,
    pixels: RgbImage,
}

impl Film {
    pub fn new(
        width: u32,
        height: u32,
        background: Color,
    ) -> Self {
        let pixels = RgbImage::from_pixel(
            width,
            height,
            Rgb(background),
        );

        Self {
            width,
            height,
            pixels,
        }
    }

    pub fn width(&self) -> u32 {
        self.width
    }

    pub fn height(&self) -> u32 {
        self.height
    }

    pub fn set_pixel(
        &mut self,
        x: u32,
        y: u32,
        color: Color,
    ) {
        assert!(x < self.width);
        assert!(y < self.height);

        self.pixels.put_pixel(x, y, Rgb(color));
    }

    pub fn get_pixel(&self, x: u32, y: u32) -> Color {
        assert!(x < self.width);
        assert!(y < self.height);

        self.pixels.get_pixel(x, y).0
    }

    pub fn save_png<P: AsRef<Path>>(
        &self,
        path: P,
    ) -> image::ImageResult<()> {
        self.pixels.save(path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_set_and_get_pixel() {
        let mut film = Film::new(
            4,
            3,
            [0, 0, 0],
        );

        film.set_pixel(2, 1, [255, 50, 20]);

        assert_eq!(
            film.get_pixel(2, 1),
            [255, 50, 20]
        );
    }

    #[test]
    fn test_background_color() {
        let film = Film::new(
            4,
            3,
            [10, 20, 30],
        );

        assert_eq!(
            film.get_pixel(0, 0),
            [10, 20, 30]
        );
    }
}
