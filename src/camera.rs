
use glam::Vec3;
use crate::ray::Ray;

#[derive(Debug, Clone, Copy)]
pub struct Camera {
    eye: Vec3,
    target: Vec3,
    aspect: f32,
    fov_y_degrees: f32,
    forward: Vec3,
    right: Vec3,
    up: Vec3,
    lower_left: Vec3,
    horizontal: Vec3,
    vertical: Vec3,
}

impl Camera {
    pub fn new(
        eye: Vec3,
        target: Vec3,
        world_up: Vec3,
        aspect: f32,
        fov_y_degrees: f32,
    ) -> Self {
        assert!(aspect > 0.0);

        assert!(
            fov_y_degrees > 0.0
                && fov_y_degrees < 180.0
        );

        let forward = (target - eye).normalize();

        let right = forward
            .cross(world_up)
            .normalize();

        let up = right.cross(forward).normalize();

        let focal_distance = 1.0_f32;
        let theta = fov_y_degrees.to_radians();

        let viewport_height =
            2.0 * (theta / 2.0).tan() * focal_distance;

        let viewport_width = aspect * viewport_height;

        let horizontal = viewport_width * right;
        let vertical = viewport_height * up;

        let view_center = eye + focal_distance * forward;

        let lower_left = view_center
            - horizontal / 2.0
            - vertical / 2.0;

        Self {
            eye,
            target,
            aspect,
            fov_y_degrees,
            forward,
            right,
            up,
            lower_left,
            horizontal,
            vertical,
        }
    }

    pub fn ray(&self, s: f32, t: f32) -> Ray {
        let point_on_plane = self.lower_left
            + s * self.horizontal
            + t * self.vertical;

        let direction =
            (point_on_plane - self.eye).normalize();

        Ray::new(self.eye, direction)
    }

    pub fn eye(&self) -> Vec3 {
        self.eye
    }

    pub fn target(&self) -> Vec3 {
        self.target
    }

    pub fn forward(&self) -> Vec3 {
        self.forward
    }

    pub fn right(&self) -> Vec3 {
        self.right
    }

    pub fn up(&self) -> Vec3 {
        self.up
    }

    pub fn aspect(&self) -> f32 {
        self.aspect
    }

    pub fn fov_y_degrees(&self) -> f32 {
        self.fov_y_degrees
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_center_ray_points_forward() {
        let camera = Camera::new(
            Vec3::ZERO,
            Vec3::new(0.0, 0.0, -1.0),
            Vec3::Y,
            1.0,
            90.0,
        );

        let ray = camera.ray(0.5, 0.5);

        assert!(
            (ray.direction() - (-Vec3::Z)).length()
                < 0.00001
        );
    }

    #[test]
    fn test_camera_basis_is_perpendicular() {
        let camera = Camera::new(
            Vec3::new(1.0, 2.0, 3.0),
            Vec3::ZERO,
            Vec3::Y,
            16.0 / 9.0,
            60.0,
        );

        assert!(camera.forward().dot(camera.right()).abs() < 0.00001);
        assert!(camera.forward().dot(camera.up()).abs() < 0.00001);
        assert!(camera.right().dot(camera.up()).abs() < 0.00001);
    }
}
