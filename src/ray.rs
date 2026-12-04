use glam::{Mat4, Vec3};
use std::fmt;

#[derive(Debug, Clone, Copy)]
pub struct Ray {
    origin: Vec3,
    direction: Vec3,
}

impl Ray {
    pub fn new(origin: Vec3, direction: Vec3) -> Self {
        Self {
            origin,
            direction,
        }
    }

    pub fn origin(&self) -> Vec3 {
        self.origin
    }

    pub fn direction(&self) -> Vec3 {
        self.direction
    }

    pub fn at(&self, t: f32) -> Vec3 {
        self.origin + t * self.direction
    }

    pub fn transform(&self, matrix: Mat4) -> Self {
        let new_origin =
            matrix.transform_point3(self.origin);

        let new_direction =
            matrix.transform_vector3(self.direction);

        Self::new(new_origin, new_direction)
    }
}

impl fmt::Display for Ray {
    fn fmt(
        &self,
        f: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        write!(
            f,
            "Ray(origin: ({}, {}, {}), direction: ({}, {}, {}))",
            self.origin.x,
            self.origin.y,
            self.origin.z,
            self.direction.x,
            self.direction.y,
            self.direction.z
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ray_new() {
        let origin = Vec3::new(1.0, 2.0, 3.0);
        let direction = Vec3::new(4.0, 5.0, 6.0);

        let ray = Ray::new(origin, direction);

        assert_eq!(ray.origin(), origin);
        assert_eq!(ray.direction(), direction);
    }

    #[test]
    fn test_ray_at() {
        let ray = Ray::new(
            Vec3::new(1.0, 2.0, 3.0),
            Vec3::new(2.0, 0.0, 0.0),
        );

        assert_eq!(
            ray.at(2.0),
            Vec3::new(5.0, 2.0, 3.0)
        );
    }

    #[test]
    fn test_ray_transform_translation() {
        let ray = Ray::new(
            Vec3::new(1.0, 2.0, 3.0),
            Vec3::X,
        );

        let matrix = Mat4::from_translation(
            Vec3::new(5.0, 0.0, 0.0)
        );

        let transformed = ray.transform(matrix);

        assert_eq!(
            transformed.origin(),
            Vec3::new(6.0, 2.0, 3.0)
        );

        assert_eq!(
            transformed.direction(),
            Vec3::X
        );
    }

    #[test]
    fn test_ray_transform_scale() {
        let ray = Ray::new(
            Vec3::new(1.0, 2.0, 3.0),
            Vec3::new(1.0, 2.0, 3.0),
        );

        let matrix = Mat4::from_scale(
            Vec3::new(2.0, 3.0, 4.0)
        );

        let transformed = ray.transform(matrix);

        assert_eq!(
            transformed.origin(),
            Vec3::new(2.0, 6.0, 12.0)
        );

        assert_eq!(
            transformed.direction(),
            Vec3::new(2.0, 6.0, 12.0)
        );
    }
}
