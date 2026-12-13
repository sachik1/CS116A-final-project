use crate::{
    light::{PointLight, AreaLight},
    ray::Ray,
    shape::{HitRecord, Shape},
};

pub struct Scene {
    pub shapes: Vec<Box<dyn Shape>>,
    pub lights: Vec<PointLight>,

    // NEW: rectangular area lights.
    pub area_lights: Vec<AreaLight>,

    // NEW: number of subdivisions per light axis.
    pub area_light_grid: u32,

    pub ambient: f32,
}

impl Scene {
    pub fn new() -> Self {
        Self {
            shapes: Vec::new(),
            lights: Vec::new(),
            area_lights: Vec::new(),
            area_light_grid: 2,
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

    pub fn add_area_light(
        &mut self,
        light: AreaLight,
    ) {
        self.area_lights.push(light);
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