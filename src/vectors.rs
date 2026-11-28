pub struct Vector {
    pub name: &'static str,
    pub description: &'static str,
    pub shader: &'static str,
}

pub static VECTORS: &[Vector] = &[
    Vector {
        name: "Genesis",
        description: "001 / Harmonic geometry",
        shader: include_str!("genesis.wgsl"),
    },
    Vector {
        name: "Hyperspace",
        description: "002 / Infinite spatial tunnel",
        shader: include_str!("shaders/hyperspace.wgsl"),
    },
    Vector {
        name: "Primordial",
        description: "003 / Organic flowing plasma",
        shader: include_str!("shaders/primordial.wgsl"),
    },
    Vector {
        name: "The Painter",
        description: "004 / Procedural liquid color",
        shader: include_str!("shaders/painter.wgsl"),
    },
    Vector {
        name: "Fireflies",
        description: "005 / Luminous particle field",
        shader: include_str!("shaders/fireflies.wgsl"),
    },
    Vector {
        name: "Sacred Machinery",
        description: "006 / Interlocking geometric systems",
        shader: include_str!("shaders/sacred_machinery.wgsl"),
    },
    Vector {
        name: "Kaleidoscope",
        description: "007 / Radial reflections",
        shader: include_str!("shaders/kaleidoscope.wgsl"),
    },
    Vector {
        name: "Tesseract",
        description: "008 / Projected dimensional geometry",
        shader: include_str!("shaders/tesseract.wgsl"),
    },
    Vector {
        name: "Metatron",
        description: "009 / Sacred geometric networks",
        shader: include_str!("shaders/metatron.wgsl"),
    },
    Vector {
        name: "Origami",
        description: "010 / Crystalline folding",
        shader: include_str!("shaders/origami.wgsl"),
    },
    Vector {
        name: "Spirograph",
        description: "011 / Harmonic curve synthesis",
        shader: include_str!("shaders/spirograph.wgsl"),
    },
    Vector {
        name: "Event Horizon",
        description: "012 / Gravitationally distorted light",
        shader: include_str!("shaders/event_horizon.wgsl"),
    },
    Vector {
        name: "Nebula",
        description: "013 / Flowing interstellar clouds",
        shader: include_str!("shaders/nebula.wgsl"),
    },
    Vector {
        name: "Pulsar",
        description: "014 / Rotating stellar energy beams",
        shader: include_str!("shaders/pulsar.wgsl"),
    },
    Vector {
        name: "Andromeda",
        description: "015 / Spiraling galactic structures",
        shader: include_str!("shaders/andromeda.wgsl"),
    },
    Vector {
        name: "Wormhole",
        description: "016 / Twisting dimensional passageways",
        shader: include_str!("shaders/wormhole.wgsl"),
    },
    Vector {
        name: "Bioluminescence",
        description: "017 / Living underwater light",
        shader: include_str!("shaders/bioluminescence.wgsl"),
    },
    Vector {
        name: "Mycelium",
        description: "018 / Branching organic networks",
        shader: include_str!("shaders/mycelium.wgsl"),
    },
    Vector {
        name: "Liquid Mercury",
        description: "019 / Flowing metallic surfaces",
        shader: include_str!("shaders/liquid_mercury.wgsl"),
    },
    Vector {
        name: "Bloom",
        description: "020 / Continuously unfolding petals",
        shader: include_str!("shaders/bloom.wgsl"),
    },
    Vector {
        name: "Synapse",
        description: "021 / Electrical neural pathways",
        shader: include_str!("shaders/synapse.wgsl"),
    },
    Vector {
        name: "Cybergrid",
        description: "022 / Infinite neon terrain",
        shader: include_str!("shaders/cybergrid.wgsl"),
    },
    Vector {
        name: "Phosphor",
        description: "023 / Retro oscilloscope patterns",
        shader: include_str!("shaders/phosphor.wgsl"),
    },
    Vector {
        name: "Chladni",
        description: "024 / Geometric standing-wave patterns",
        shader: include_str!("shaders/chladni.wgsl"),
    },
    Vector {
        name: "Lissajous",
        description: "025 / Interlocking harmonic frequencies",
        shader: include_str!("shaders/lissajous.wgsl"),
    },
    Vector {
        name: "Datastream",
        description: "026 / Cascading digital particles",
        shader: include_str!("shaders/datastream.wgsl"),
    },
    Vector {
        name: "Glitch Dimension",
        description: "027 / Fragmented electronic geometry",
        shader: include_str!("shaders/glitch_dimension.wgsl"),
    },
    Vector {
        name: "Circuit City",
        description: "028 / Procedural electronic pathways",
        shader: include_str!("shaders/circuit_city.wgsl"),
    },
    Vector {
        name: "Mandelbrot",
        description: "029 / Explorable fractal landscapes",
        shader: include_str!("shaders/mandelbrot.wgsl"),
    },
    Vector {
        name: "Strange Attractor",
        description: "030 / Chaotic orbital trajectories",
        shader: include_str!("shaders/strange_attractor.wgsl"),
    },
    Vector {
        name: "Penrose",
        description: "031 / Fivefold quasiperiodic geometry",
        shader: include_str!("shaders/penrose.wgsl"),
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thirty_one_vectors_registered() {
        assert_eq!(VECTORS.len(), 31);
    }

    #[test]
    fn shaders_have_required_entry_points() {
        for vector in VECTORS {
            assert!(vector.shader.contains("fn vs_main"));
            assert!(vector.shader.contains("fn fs_main"));
        }
    }

    #[test]
    fn genesis_remains_default() {
        assert_eq!(VECTORS[0].name, "Genesis");
    }
}
