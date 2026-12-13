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

    // NEW: Thin-lens camera settings.
    aperture_radius: f32,
    focus_distance: f32,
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
            2.0 * (theta / 2.0).tan()
            * focal_distance;

        let viewport_width =
            aspect * viewport_height;

        let horizontal = viewport_width * right;
        let vertical = viewport_height * up;

        let view_center =
            eye + focal_distance * forward;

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

            // Default: original pinhole behavior.
            aperture_radius: 0.0,
            focus_distance: (target - eye).length(),
        }
    }

    // Original pinhole camera.
    pub fn ray(&self, s: f32, t: f32) -> Ray {
        let point_on_plane = self.lower_left
            + s * self.horizontal
            + t * self.vertical;

        let direction =
            (point_on_plane - self.eye).normalize();

        Ray::new(self.eye, direction)
    }

    // NEW: Configure depth of field.
    pub fn set_depth_of_field(
        &mut self,
        aperture_radius: f32,
        focus_distance: f32,
    ) {
        assert!(
            aperture_radius.is_finite()
                && aperture_radius >= 0.0
        );

        assert!(
            focus_distance.is_finite()
                && focus_distance > 0.0
        );

        self.aperture_radius = aperture_radius;
        self.focus_distance = focus_distance;
    }

    // NEW: Generate a thin-lens camera ray.
    pub fn ray_with_lens(
        &self,
        s: f32,
        t: f32,
        lens_x: f32,
        lens_y: f32,
    ) -> Ray {
        let pinhole_ray = self.ray(s, t);

        // Zero aperture reproduces the original camera.
        if self.aperture_radius == 0.0 {
            return pinhole_ray;
        }

        let direction = pinhole_ray.direction();

        // Intersect the original ray with the focus plane.
        let focus_t = self.focus_distance
            / direction.dot(self.forward);

        let focus_point =
            self.eye + direction * focus_t;

        // Move the ray origin across the lens.
        let lens_offset =
            self.right * lens_x * self.aperture_radius
            + self.up * lens_y * self.aperture_radius;

        let new_origin = self.eye + lens_offset;

        // Aim the new ray toward the focus point.
        let new_direction =
            (focus_point - new_origin).normalize();

        Ray::new(new_origin, new_direction)
    }

    pub fn aperture_radius(&self) -> f32 {
        self.aperture_radius
    }

    pub fn focus_distance(&self) -> f32 {
        self.focus_distance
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

        assert!(
            camera.forward().dot(camera.right()).abs()
                < 0.00001
        );

        assert!(
            camera.forward().dot(camera.up()).abs()
                < 0.00001
        );

        assert!(
            camera.right().dot(camera.up()).abs()
                < 0.00001
        );
    }

    #[test]
    fn test_zero_aperture_matches_pinhole() {
        let camera = Camera::new(
            Vec3::ZERO,
            -Vec3::Z,
            Vec3::Y,
            1.0,
            60.0,
        );

        let original = camera.ray(0.3, 0.7);

        let lens_ray = camera.ray_with_lens(
            0.3, 0.7, 0.5, -0.4,
        );

        assert_eq!(
            original.origin(),
            lens_ray.origin()
        );

        assert_eq!(
            original.direction(),
            lens_ray.direction()
        );
    }

    #[test]
    fn test_lens_rays_converge_at_focus_plane() {
        let mut camera = Camera::new(
            Vec3::ZERO,
            -Vec3::Z,
            Vec3::Y,
            1.0,
            60.0,
        );

        camera.set_depth_of_field(0.5, 5.0);

        let ray_a = camera.ray_with_lens(
            0.3, 0.7, -0.8, 0.0,
        );

        let ray_b = camera.ray_with_lens(
            0.3, 0.7, 0.8, 0.0,
        );

        // Find where both rays intersect the focus plane.
        let plane_point = camera.eye()
            + camera.forward()
                * camera.focus_distance();

        let normal = camera.forward();

        let ta = (plane_point - ray_a.origin())
            .dot(normal)
            / ray_a.direction().dot(normal);

        let tb = (plane_point - ray_b.origin())
            .dot(normal)
            / ray_b.direction().dot(normal);

        let point_a = ray_a.at(ta);
        let point_b = ray_b.at(tb);

        assert!(
            (point_a - point_b).length() < 0.0001
        );
    }
}