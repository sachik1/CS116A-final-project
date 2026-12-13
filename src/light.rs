use glam::Vec3;

#[derive(Debug, Clone, Copy)]
pub struct PointLight {
    pub position: Vec3,
    pub color: Vec3,
    pub intensity: f32,
}

#[derive(Debug, Clone, Copy)]
pub struct AreaLight {
    pub center: Vec3,
    pub u: Vec3,
    pub v: Vec3,
    pub color: Vec3,
    pub intensity: f32,
}

impl AreaLight {
    pub fn new(
        center: Vec3,
        u: Vec3,
        v: Vec3,
        color: Vec3,
        intensity: f32,
    ) -> Self {
        Self {
            center,
            u,
            v,
            color,
            intensity,
        }
    }

    /// Return a position on the rectangular light.
    pub fn sample_position(
        &self,
        s: f32,
        t: f32,
    ) -> Vec3 {
        self.center
            + (s - 0.5) * self.u
            + (t - 0.5) * self.v
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn area_light_center() {
        let light = AreaLight::new(
            Vec3::new(0.0, 5.0, 0.0),
            Vec3::new(2.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 2.0),
            Vec3::ONE,
            1.0,
        );

        assert_eq!(
            light.sample_position(0.5, 0.5),
            light.center
        );
    }

    #[test]
    fn area_light_corner() {
        let light = AreaLight::new(
            Vec3::new(0.0, 5.0, 0.0),
            Vec3::new(2.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 2.0),
            Vec3::ONE,
            1.0,
        );

        assert_eq!(
            light.sample_position(0.0, 0.0),
            Vec3::new(-1.0, 5.0, -1.0)
        );
    }
}