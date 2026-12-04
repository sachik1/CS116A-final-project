use glam::Vec3;
use image::RgbImage;
use std::{f32::consts::PI, sync::Arc};

use crate::{
    material::Material,
    ray::Ray,
    shape::{HitRecord, Shape, Transform},
};

#[derive(Debug, Clone)]
pub struct Sphere {
    pub radius: f32,
    pub transform: Transform,
    pub material: Material,
    pub texture: Option<Arc<RgbImage>>,
}

impl Sphere {
    pub fn new(
        center: Vec3,
        radius: f32,
        material: Material,
    ) -> Self {
        assert!(radius > 0.0);

        Self {
            radius,
            transform: Transform {
                translation: center,
                ..Transform::default()
            },
            material,
            texture: None,
        }
    }

    pub fn with_transform(
        radius: f32,
        transform: Transform,
        material: Material,
    ) -> Self {
        assert!(radius > 0.0);

        assert!(
            transform.scale.x.abs() > 1e-8
                && transform.scale.y.abs() > 1e-8
                && transform.scale.z.abs() > 1e-8
        );

        Self {
            radius,
            transform,
            material,
            texture: None,
        }
    }

    pub fn with_texture(
        mut self,
        texture: Arc<RgbImage>,
    ) -> Self {
        self.texture = Some(texture);
        self
    }

    pub fn intersect(&self, ray: &Ray) -> Option<f32> {
        self.hit(ray, 0.0001, f32::INFINITY)
            .map(|record| record.t)
    }
}

impl Shape for Sphere {
    fn hit(
        &self,
        ray: &Ray,
        t_min: f32,
        t_max: f32,
    ) -> Option<HitRecord> {
        let model = self.transform.matrix();
        let inverse = model.inverse();

        let local = ray.transform(inverse);

        let origin = local.origin();
        let direction = local.direction();

        let a = direction.dot(direction);
        let half_b = origin.dot(direction);

        let c = origin.length_squared()
            - self.radius * self.radius;

        let discriminant = half_b * half_b - a * c;

        if discriminant < 0.0 {
            return None;
        }

        let root = discriminant.sqrt();

        let mut t = (-half_b - root) / a;

        if t < t_min || t > t_max {
            t = (-half_b + root) / a;

            if t < t_min || t > t_max {
                return None;
            }
        }

        let local_point = local.at(t);

        let local_normal = local_point / self.radius;

        let point = model.transform_point3(local_point);

        let normal = inverse
            .transpose()
            .transform_vector3(local_normal)
            .normalize();

        let mut material = self.material;

        if let Some(texture) = &self.texture {
            let p = local_normal.normalize();

            let longitude = p.x.atan2(p.z);

            let u = (0.5 + longitude / (2.0 * PI))
                .rem_euclid(1.0);

            let v = p.y.clamp(-1.0, 1.0).acos() / PI;

            let x = ((u * texture.width() as f32) as u32)
                .min(texture.width() - 1);

            let y = ((v * texture.height() as f32) as u32)
                .min(texture.height() - 1);

            let pixel = texture.get_pixel(x, y).0;

            material.diffuse = Vec3::new(
                pixel[0] as f32 / 255.0,
                pixel[1] as f32 / 255.0,
                pixel[2] as f32 / 255.0,
            );
        }

        Some(HitRecord {
            t,
            point,
            normal,
            material,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn translated_sphere() {
        let sphere = Sphere::new(
            Vec3::new(0.0, 0.0, -5.0),
            1.0,
            Material::new(
                Vec3::ONE,
                Vec3::ZERO,
                1.0,
            ),
        );

        let ray = Ray::new(
            Vec3::ZERO,
            -Vec3::Z,
        );

        assert!(
            (sphere.intersect(&ray).unwrap() - 4.0).abs()
                < 1e-5
        );
    }

    #[test]
    fn scaled_sphere() {
        let sphere = Sphere::with_transform(
            1.0,
            Transform {
                translation: Vec3::new(0.0, 0.0, -5.0),
                scale: Vec3::splat(2.0),
                ..Transform::default()
            },
            Material::new(
                Vec3::ONE,
                Vec3::ZERO,
                1.0,
            ),
        );

        let ray = Ray::new(
            Vec3::ZERO,
            -Vec3::Z,
        );

        assert!(
            (sphere.intersect(&ray).unwrap() - 3.0).abs()
                < 1e-5
        );
    }
}
