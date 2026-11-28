#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EffectStatus {
    Planned,
    Experimental,
    Implemented,
    Verified,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EffectKind {
    Generator,
    Modifier,
    Simulation,
    Animation,
    Compositor,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RenderRequirement {
    FragmentShader,
    ComputeShader,
    MultiplePasses,
    PersistentState,
    DepthBuffer,
}

#[derive(Debug, Clone, Copy)]
pub struct Parameter {
    pub id: &'static str,
    pub label: &'static str,
    pub default: f32,
    pub min: f32,
    pub max: f32,
    pub step: f32,
}

#[derive(Debug, Clone, Copy)]
pub struct Effect {
    pub id: &'static str,
    pub name: &'static str,
    pub family: &'static str,
    pub status: EffectStatus,
    pub kind: Option<EffectKind>,
    pub parameters: &'static [Parameter],
    pub requirements: &'static [RenderRequirement],
}

impl Effect {
    pub const fn planned(id: &'static str, name: &'static str, family: &'static str) -> Self {
        Self {
            id,
            name,
            family,
            status: EffectStatus::Planned,
            kind: None,
            parameters: &[],
            requirements: &[],
        }
    }
}

pub static EFFECTS: &[Effect] = &[
    Effect::planned("geometry.circle", "Circle", "Geometry"),
    Effect::planned("geometry.polygon", "Polygon", "Geometry"),
    Effect::planned("geometry.star", "Star", "Geometry"),
    Effect::planned("geometry.spirograph", "Spirograph", "Geometry"),
    Effect::planned("geometry.lissajous_curve", "Lissajous Curve", "Geometry"),
    Effect::planned("geometry.rose_curve", "Rose Curve", "Geometry"),
    Effect::planned("geometry.voronoi", "Voronoi", "Geometry"),
    Effect::planned(
        "geometry.delaunay_triangulation",
        "Delaunay Triangulation",
        "Geometry",
    ),
    Effect::planned("geometry.sacred_geometry", "Sacred Geometry", "Geometry"),
    Effect::planned("geometry.tessellation", "Tessellation", "Geometry"),
    Effect::planned("transform.position", "Position", "Transform"),
    Effect::planned("transform.rotation", "Rotation", "Transform"),
    Effect::planned("transform.scale", "Scale", "Transform"),
    Effect::planned("transform.skew", "Skew", "Transform"),
    Effect::planned("transform.perspective", "Perspective", "Transform"),
    Effect::planned("transform.mirror", "Mirror", "Transform"),
    Effect::planned("transform.repeat", "Repeat", "Transform"),
    Effect::planned("transform.polar_transform", "Polar Transform", "Transform"),
    Effect::planned("transform.coordinate_warp", "Coordinate Warp", "Transform"),
    Effect::planned("transform.kaleidoscope", "Kaleidoscope", "Transform"),
    Effect::planned("distortion.wave_warp", "Wave Warp", "Distortion"),
    Effect::planned("distortion.ripple", "Ripple", "Distortion"),
    Effect::planned("distortion.twirl", "Twirl", "Distortion"),
    Effect::planned("distortion.bulge", "Bulge", "Distortion"),
    Effect::planned("distortion.pinch", "Pinch", "Distortion"),
    Effect::planned("distortion.displacement", "Displacement", "Distortion"),
    Effect::planned("distortion.turbulence", "Turbulence", "Distortion"),
    Effect::planned("distortion.liquify", "Liquify", "Distortion"),
    Effect::planned("distortion.mesh_warp", "Mesh Warp", "Distortion"),
    Effect::planned(
        "distortion.lens_distortion",
        "Lens Distortion",
        "Distortion",
    ),
    Effect::planned("color.hue_shift", "Hue Shift", "Color"),
    Effect::planned("color.saturation", "Saturation", "Color"),
    Effect::planned("color.gradient_map", "Gradient Map", "Color"),
    Effect::planned("color.color_cycling", "Color Cycling", "Color"),
    Effect::planned("color.posterize", "Posterize", "Color"),
    Effect::planned("color.threshold", "Threshold", "Color"),
    Effect::planned("color.invert", "Invert", "Color"),
    Effect::planned("color.duotone", "Duotone", "Color"),
    Effect::planned(
        "color.chromatic_aberration",
        "Chromatic Aberration",
        "Color",
    ),
    Effect::planned("color.palette_morph", "Palette Morph", "Color"),
    Effect::planned("lighting.glow", "Glow", "Lighting"),
    Effect::planned("lighting.bloom", "Bloom", "Lighting"),
    Effect::planned("lighting.lens_flare", "Lens Flare", "Lighting"),
    Effect::planned("lighting.light_rays", "Light Rays", "Lighting"),
    Effect::planned("lighting.spotlight", "Spotlight", "Lighting"),
    Effect::planned("lighting.ambient_lighting", "Ambient Lighting", "Lighting"),
    Effect::planned("lighting.rim_lighting", "Rim Lighting", "Lighting"),
    Effect::planned("lighting.volumetric_light", "Volumetric Light", "Lighting"),
    Effect::planned("lighting.caustics", "Caustics", "Lighting"),
    Effect::planned("lighting.neon", "Neon", "Lighting"),
    Effect::planned("blur_focus.gaussian_blur", "Gaussian Blur", "Blur & Focus"),
    Effect::planned("blur_focus.box_blur", "Box Blur", "Blur & Focus"),
    Effect::planned("blur_focus.radial_blur", "Radial Blur", "Blur & Focus"),
    Effect::planned("blur_focus.zoom_blur", "Zoom Blur", "Blur & Focus"),
    Effect::planned(
        "blur_focus.directional_blur",
        "Directional Blur",
        "Blur & Focus",
    ),
    Effect::planned("blur_focus.motion_blur", "Motion Blur", "Blur & Focus"),
    Effect::planned(
        "blur_focus.depth_of_field",
        "Depth of Field",
        "Blur & Focus",
    ),
    Effect::planned("blur_focus.bokeh", "Bokeh", "Blur & Focus"),
    Effect::planned("blur_focus.sharpen", "Sharpen", "Blur & Focus"),
    Effect::planned("blur_focus.tilt_shift", "Tilt Shift", "Blur & Focus"),
    Effect::planned("particles.emitter", "Emitter", "Particles"),
    Effect::planned("particles.fountain", "Fountain", "Particles"),
    Effect::planned("particles.explosion", "Explosion", "Particles"),
    Effect::planned("particles.swarm", "Swarm", "Particles"),
    Effect::planned("particles.attractor", "Attractor", "Particles"),
    Effect::planned("particles.repulsor", "Repulsor", "Particles"),
    Effect::planned("particles.orbit", "Orbit", "Particles"),
    Effect::planned("particles.particle_trails", "Particle Trails", "Particles"),
    Effect::planned(
        "particles.particle_collision",
        "Particle Collision",
        "Particles",
    ),
    Effect::planned("particles.particle_morph", "Particle Morph", "Particles"),
    Effect::planned(
        "noise_texture.white_noise",
        "White Noise",
        "Noise & Texture",
    ),
    Effect::planned(
        "noise_texture.perlin_noise",
        "Perlin Noise",
        "Noise & Texture",
    ),
    Effect::planned(
        "noise_texture.simplex_noise",
        "Simplex Noise",
        "Noise & Texture",
    ),
    Effect::planned(
        "noise_texture.worley_noise",
        "Worley Noise",
        "Noise & Texture",
    ),
    Effect::planned(
        "noise_texture.fractal_noise",
        "Fractal Noise",
        "Noise & Texture",
    ),
    Effect::planned("noise_texture.film_grain", "Film Grain", "Noise & Texture"),
    Effect::planned("noise_texture.marble", "Marble", "Noise & Texture"),
    Effect::planned("noise_texture.wood_grain", "Wood Grain", "Noise & Texture"),
    Effect::planned("noise_texture.clouds", "Clouds", "Noise & Texture"),
    Effect::planned(
        "noise_texture.procedural_terrain",
        "Procedural Terrain",
        "Noise & Texture",
    ),
    Effect::planned("fractals.mandelbrot", "Mandelbrot", "Fractals"),
    Effect::planned("fractals.julia_set", "Julia Set", "Fractals"),
    Effect::planned("fractals.burning_ship", "Burning Ship", "Fractals"),
    Effect::planned(
        "fractals.sierpinski_triangle",
        "Sierpinski Triangle",
        "Fractals",
    ),
    Effect::planned("fractals.koch_snowflake", "Koch Snowflake", "Fractals"),
    Effect::planned("fractals.dragon_curve", "Dragon Curve", "Fractals"),
    Effect::planned("fractals.fractal_tree", "Fractal Tree", "Fractals"),
    Effect::planned(
        "fractals.apollonian_gasket",
        "Apollonian Gasket",
        "Fractals",
    ),
    Effect::planned("fractals.mandelbulb", "Mandelbulb", "Fractals"),
    Effect::planned("fractals.recursive_tunnel", "Recursive Tunnel", "Fractals"),
    Effect::planned(
        "physics_simulation.gravity",
        "Gravity",
        "Physics & Simulation",
    ),
    Effect::planned(
        "physics_simulation.spring_dynamics",
        "Spring Dynamics",
        "Physics & Simulation",
    ),
    Effect::planned(
        "physics_simulation.pendulum",
        "Pendulum",
        "Physics & Simulation",
    ),
    Effect::planned(
        "physics_simulation.fluid_simulation",
        "Fluid Simulation",
        "Physics & Simulation",
    ),
    Effect::planned(
        "physics_simulation.cloth_simulation",
        "Cloth Simulation",
        "Physics & Simulation",
    ),
    Effect::planned(
        "physics_simulation.soft_body",
        "Soft Body",
        "Physics & Simulation",
    ),
    Effect::planned(
        "physics_simulation.rigid_body",
        "Rigid Body",
        "Physics & Simulation",
    ),
    Effect::planned(
        "physics_simulation.reaction_diffusion",
        "Reaction Diffusion",
        "Physics & Simulation",
    ),
    Effect::planned("physics_simulation.boids", "Boids", "Physics & Simulation"),
    Effect::planned(
        "physics_simulation.cellular_automata",
        "Cellular Automata",
        "Physics & Simulation",
    ),
    Effect::planned(
        "painting_illustration.brushstroke",
        "Brushstroke",
        "Painting & Illustration",
    ),
    Effect::planned(
        "painting_illustration.watercolor",
        "Watercolor",
        "Painting & Illustration",
    ),
    Effect::planned(
        "painting_illustration.oil_paint",
        "Oil Paint",
        "Painting & Illustration",
    ),
    Effect::planned(
        "painting_illustration.ink_bleed",
        "Ink Bleed",
        "Painting & Illustration",
    ),
    Effect::planned(
        "painting_illustration.pencil_sketch",
        "Pencil Sketch",
        "Painting & Illustration",
    ),
    Effect::planned(
        "painting_illustration.charcoal",
        "Charcoal",
        "Painting & Illustration",
    ),
    Effect::planned(
        "painting_illustration.stippling",
        "Stippling",
        "Painting & Illustration",
    ),
    Effect::planned(
        "painting_illustration.crosshatching",
        "Crosshatching",
        "Painting & Illustration",
    ),
    Effect::planned(
        "painting_illustration.pointillism",
        "Pointillism",
        "Painting & Illustration",
    ),
    Effect::planned(
        "painting_illustration.pixel_art",
        "Pixel Art",
        "Painting & Illustration",
    ),
    Effect::planned("temporal_feedback.echo", "Echo", "Temporal & Feedback"),
    Effect::planned(
        "temporal_feedback.frame_feedback",
        "Frame Feedback",
        "Temporal & Feedback",
    ),
    Effect::planned(
        "temporal_feedback.time_displacement",
        "Time Displacement",
        "Temporal & Feedback",
    ),
    Effect::planned(
        "temporal_feedback.frame_blending",
        "Frame Blending",
        "Temporal & Feedback",
    ),
    Effect::planned("temporal_feedback.decay", "Decay", "Temporal & Feedback"),
    Effect::planned(
        "temporal_feedback.afterimage",
        "Afterimage",
        "Temporal & Feedback",
    ),
    Effect::planned(
        "temporal_feedback.freeze_frame",
        "Freeze Frame",
        "Temporal & Feedback",
    ),
    Effect::planned(
        "temporal_feedback.motion_trails",
        "Motion Trails",
        "Temporal & Feedback",
    ),
    Effect::planned(
        "temporal_feedback.temporal_noise",
        "Temporal Noise",
        "Temporal & Feedback",
    ),
    Effect::planned(
        "temporal_feedback.time_loop",
        "Time Loop",
        "Temporal & Feedback",
    ),
    Effect::planned("digital_retro.scanlines", "Scanlines", "Digital & Retro"),
    Effect::planned(
        "digital_retro.crt_curvature",
        "CRT Curvature",
        "Digital & Retro",
    ),
    Effect::planned("digital_retro.pixelation", "Pixelation", "Digital & Retro"),
    Effect::planned("digital_retro.dithering", "Dithering", "Digital & Retro"),
    Effect::planned("digital_retro.glitch", "Glitch", "Digital & Retro"),
    Effect::planned("digital_retro.rgb_split", "RGB Split", "Digital & Retro"),
    Effect::planned(
        "digital_retro.datamosh_simulation",
        "Datamosh Simulation",
        "Digital & Retro",
    ),
    Effect::planned("digital_retro.vhs_noise", "VHS Noise", "Digital & Retro"),
    Effect::planned(
        "digital_retro.ascii_rendering",
        "ASCII Rendering",
        "Digital & Retro",
    ),
    Effect::planned("digital_retro.halftone", "Halftone", "Digital & Retro"),
    Effect::planned("3d_spatial.extrusion", "Extrusion", "3D & Spatial"),
    Effect::planned("3d_spatial.wireframe", "Wireframe", "3D & Spatial"),
    Effect::planned("3d_spatial.ray_marching", "Ray Marching", "3D & Spatial"),
    Effect::planned("3d_spatial.ray_tracing", "Ray Tracing", "3D & Spatial"),
    Effect::planned("3d_spatial.metaballs", "Metaballs", "3D & Spatial"),
    Effect::planned("3d_spatial.voxelization", "Voxelization", "3D & Spatial"),
    Effect::planned("3d_spatial.depth_fog", "Depth Fog", "3D & Spatial"),
    Effect::planned("3d_spatial.reflection", "Reflection", "3D & Spatial"),
    Effect::planned("3d_spatial.refraction", "Refraction", "3D & Spatial"),
    Effect::planned("3d_spatial.camera_orbit", "Camera Orbit", "3D & Spatial"),
    Effect::planned(
        "animation_motion.linear_motion",
        "Linear Motion",
        "Animation & Motion",
    ),
    Effect::planned(
        "animation_motion.sine_oscillation",
        "Sine Oscillation",
        "Animation & Motion",
    ),
    Effect::planned(
        "animation_motion.ease_in_out",
        "Ease In Out",
        "Animation & Motion",
    ),
    Effect::planned("animation_motion.bounce", "Bounce", "Animation & Motion"),
    Effect::planned(
        "animation_motion.elastic_motion",
        "Elastic Motion",
        "Animation & Motion",
    ),
    Effect::planned(
        "animation_motion.path_following",
        "Path Following",
        "Animation & Motion",
    ),
    Effect::planned(
        "animation_motion.procedural_morph",
        "Procedural Morph",
        "Animation & Motion",
    ),
    Effect::planned(
        "animation_motion.noise_motion",
        "Noise Motion",
        "Animation & Motion",
    ),
    Effect::planned("animation_motion.stagger", "Stagger", "Animation & Motion"),
    Effect::planned(
        "animation_motion.spring_animation",
        "Spring Animation",
        "Animation & Motion",
    ),
    Effect::planned("compositing.additive", "Additive", "Compositing"),
    Effect::planned("compositing.multiply", "Multiply", "Compositing"),
    Effect::planned("compositing.screen", "Screen", "Compositing"),
    Effect::planned("compositing.overlay", "Overlay", "Compositing"),
    Effect::planned("compositing.difference", "Difference", "Compositing"),
    Effect::planned("compositing.exclusion", "Exclusion", "Compositing"),
    Effect::planned("compositing.alpha_mask", "Alpha Mask", "Compositing"),
    Effect::planned("compositing.luma_mask", "Luma Mask", "Compositing"),
    Effect::planned("compositing.crossfade", "Crossfade", "Compositing"),
    Effect::planned(
        "compositing.layer_feedback",
        "Layer Feedback",
        "Compositing",
    ),
];

pub fn find(id: &str) -> Option<&'static Effect> {
    EFFECTS.iter().find(|effect| effect.id == id)
}

pub fn family(name: &str) -> impl Iterator<Item = &'static Effect> + '_ {
    EFFECTS.iter().filter(move |effect| effect.family == name)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::{HashMap, HashSet};

    #[test]
    fn catalog_contains_160_effects() {
        assert_eq!(EFFECTS.len(), 160);
    }

    #[test]
    fn identifiers_are_unique() {
        let mut ids = HashSet::new();

        for effect in EFFECTS {
            assert!(ids.insert(effect.id), "Duplicate: {}", effect.id);
        }
    }

    #[test]
    fn catalog_contains_16_families() {
        let mut families = HashMap::new();

        for effect in EFFECTS {
            *families.entry(effect.family).or_insert(0) += 1;
        }

        assert_eq!(families.len(), 16);

        for count in families.values() {
            assert_eq!(*count, 10);
        }
    }

    #[test]
    fn lookup_works() {
        assert!(find("lighting.glow").is_some());
        assert!(find("geometry.circle").is_some());
        assert!(find("missing.effect").is_none());
        assert_eq!(family("Geometry").count(), 10);
    }

    #[test]
    fn parameters_have_valid_ranges() {
        for effect in EFFECTS {
            for parameter in effect.parameters {
                assert!(parameter.min <= parameter.default);
                assert!(parameter.default <= parameter.max);
                assert!(parameter.step > 0.0);
            }
        }
    }
}
