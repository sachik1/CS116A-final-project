use glam::Vec3;

use crate::{
    material::Material,
    ray::Ray,
    shape::{HitRecord, Shape, Transform},
};

#[derive(Debug, Clone, Copy)]
pub struct Plane {
    pub transform: Transform,
    pub material: Material,
}

impl Plane {
    pub fn new(
        transform: Transform,
        material: Material,
    ) -> Self {
        Self {
            transform,
            material,
        }
    }
}

impl Shape for Plane {
    fn hit(
        &self,
        ray: &Ray,
        t_min: f32,
        t_max: f32,
    ) -> Option<HitRecord> {
        let model = self.transform.matrix();
        let inverse = model.inverse();

        let local = ray.transform(inverse);

        let denominator =
            local.direction().dot(Vec3::Y);

        // Parallel ray.
        if denominator.abs() < 1e-6 {
            return None;
        }

        let t = -local.origin().y / denominator;

        if t < t_min || t > t_max {
            return None;
        }

        let point = model.transform_point3(
            local.at(t)
        );

        let mut normal = inverse
            .transpose()
            .transform_vector3(Vec3::Y)
            .normalize();

        if normal.dot(ray.direction()) > 0.0 {
            normal = -normal;
        }

        Some(HitRecord {
            t,
            point,
            normal,
            material: self.material,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn horizontal_plane_hit() {
        let plane = Plane::new(
            Transform::default(),
            Material::new(
                Vec3::ONE,
                Vec3::ZERO,
                1.0,
            ),
        );

        let ray = Ray::new(
            Vec3::Y,
            -Vec3::Y,
        );

        let hit = plane
            .hit(&ray, 0.0001, f32::INFINITY)
            .unwrap();

        assert!((hit.t - 1.0).abs() < 1e-5);

        assert!(
            (hit.normal - Vec3::Y).length() < 1e-5
        );
    }
}
