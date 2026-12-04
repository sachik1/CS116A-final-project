use crate::{
    light::PointLight,
    ray::Ray,
    shape::{HitRecord, Shape},
};

pub struct Scene {
    pub shapes: Vec<Box<dyn Shape>>,
    pub lights: Vec<PointLight>,
    pub ambient: f32,
}

impl Scene {
    pub fn new() -> Self {
        Self {
            shapes: Vec::new(),
            lights: Vec::new(),
            ambient: 0.08,
        }
    }

    pub fn add_shape<T: Shape + 'static>(
        &mut self,
        shape: T,
    ) {
        self.shapes.push(Box::new(shape));
    }

    pub fn add_light(&mut self, light: PointLight) {
        self.lights.push(light);
    }

    pub fn hit(
        &self,
        ray: &Ray,
        t_min: f32,
        t_max: f32,
    ) -> Option<HitRecord> {
        let mut nearest = t_max;
        let mut result = None;

        for shape in &self.shapes {
            if let Some(hit) =
                shape.hit(ray, t_min, nearest)
            {
                nearest = hit.t;
                result = Some(hit);
            }
        }

        result
    }
}
