use glam::Vec3;

#[derive(Debug, Clone, Copy)]
pub struct Material {
    pub diffuse: Vec3,
    pub specular: Vec3,
    pub shininess: f32,

    // Chunk 6: Emissive materials.
    pub emission: Vec3,

    // Chunk 7: Surface reflectivity.
    pub reflectivity: f32,

    // Chunk 7: Water ripple strength.
    pub ripple_strength: f32,
}

impl Material {
    pub fn new(diffuse: Vec3, specular: Vec3, shininess: f32) -> Self {
        Self {
            diffuse,
            specular,
            shininess,

            emission: Vec3::ZERO,

            reflectivity: 0.0,

            ripple_strength: 0.0,
        }
    }

    // Make a material emit light visually.
    pub fn with_emission(mut self, emission: Vec3) -> Self {
        self.emission = emission;
        self
    }

    // Control how much of the scene is reflected.
    pub fn with_reflectivity(mut self, reflectivity: f32) -> Self {
        self.reflectivity = reflectivity.clamp(0.0, 1.0);

        self
    }

    // Add procedural water ripples.
    pub fn with_ripples(mut self, strength: f32) -> Self {
        self.ripple_strength = strength.clamp(0.0, 0.2);

        self
    }
}
