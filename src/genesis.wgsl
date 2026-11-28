struct Globals {
    resolution: vec2<f32>,
    time: f32,
    seed: f32,
    craft_a: vec4<f32>,
    craft_b: vec4<f32>,
    craft_c: vec4<f32>,
};

@group(0) @binding(0)
var<uniform> g: Globals;

const PI: f32 = 3.14159265359;
const TAU: f32 = 6.28318530718;

@vertex
fn vs_main(
    @builtin(vertex_index) index: u32
) -> @builtin(position) vec4<f32> {
    let positions = array<vec2<f32>, 3>(
        vec2<f32>(-1.0, -1.0),
        vec2<f32>( 3.0, -1.0),
        vec2<f32>(-1.0,  3.0)
    );

    return vec4<f32>(positions[index], 0.0, 1.0);
}

fn palette(x: f32) -> vec3<f32> {
    return 0.5 + 0.5 * cos(
        TAU * (
            vec3<f32>(x)
            + vec3<f32>(0.0, 0.33, 0.67)
        )
    );
}

fn rotate(p: vec2<f32>, angle: f32) -> vec2<f32> {
    let c = cos(angle);
    let s = sin(angle);

    return vec2<f32>(
        c * p.x - s * p.y,
        s * p.x + c * p.y
    );
}

fn base_fragment(position: vec4<f32>) -> vec4<f32> {

    let uv = (
        position.xy * 2.0 - g.resolution
    ) / g.resolution.y;

    let t = g.time * 0.22;
    let seed = g.seed;

    let p = rotate(uv, t * 0.15);

    let r = length(p);
    let a = atan2(p.y, p.x);

    let petals = 6.0 + floor(seed % 7.0) * 2.0;

    var color = vec3<f32>(0.004, 0.007, 0.018);

    // Nested harmonic curves.
    for (var i: i32 = 0; i < i32(round(12.0 * g.craft_c.x)); i = i + 1) {
        let f = f32(i) / g.craft_c.x;

        let radius = 0.10 + f * 0.061;

        let harmonic =
            sin(a * petals + t + f * 0.35)
            * (0.045 + f * 0.003);

        let secondary =
            cos(a * petals * 2.0 - t * 0.7)
            * 0.014;

        let d = abs(
            r - radius - harmonic - secondary
        );

        let core = exp(-d * 280.0);
        let halo = exp(-d * 48.0) * 0.14 * g.craft_c.y;

        let tint = palette(
            f * 0.042
            + t * 0.07
            + seed * 0.137
            + r * 0.12
        );

        color += tint * (core * 0.65 + halo);
    }

    // Radial lattice.
    let spokes = abs(
        sin(a * petals * 0.5 + t * 0.3)
    );

    let lattice = exp(-spokes * 38.0)
        * exp(-r * 2.5)
        * 0.12;

    color += palette(seed * 0.137 + 0.4) * lattice;

    // Central light.
    color += vec3<f32>(0.35, 0.65, 0.9)
        * exp(-r * 18.0);

    // Atmospheric vignette.
    color *= exp(-r * r * 0.45);

    // Soft tone mapping.
    color = vec3<f32>(1.0) - exp(-color * 1.7);

    return vec4<f32>(color, 1.0);
}
fn craft_position(pos: vec4<f32>) -> vec4<f32> {
    var p = (pos.xy * 2.0 - g.resolution) / g.resolution.y;
    p /= g.craft_b.x;
    let a = g.craft_b.y * 0.01745329252;
    p = vec2<f32>(p.x*cos(a)-p.y*sin(a), p.x*sin(a)+p.y*cos(a));
    if g.craft_b.z > 1.0 {
        let sector = 6.28318530718 / g.craft_b.z;
        let angle = abs(fract(atan2(p.y,p.x)/sector + 0.5)-0.5)*sector;
        p = length(p)*vec2<f32>(cos(angle),sin(angle));
    }
    p += g.craft_a.w * 0.2 * vec2<f32>(sin(p.y*5.0+g.time),cos(p.x*5.0-g.time));
    return vec4<f32>((p*g.resolution.y+g.resolution)*0.5,pos.zw);
}
fn craft_color(c: vec4<f32>) -> vec4<f32> {
    var rgb = c.rgb;
    let l = dot(rgb,vec3<f32>(0.2126,0.7152,0.0722));
    let pal = g.craft_b.w;
    if pal == 1.0 { rgb = l*vec3<f32>(1.5,0.65,0.2); }
    if pal == 2.0 { rgb = l*vec3<f32>(0.3,1.0,1.5); }
    if pal == 3.0 { rgb = mix(rgb,l*vec3<f32>(0.35,1.4,0.85),0.65); }
    if pal == 4.0 { rgb = mix(rgb,l*vec3<f32>(1.4,0.5,1.3),0.65); }
    if pal == 5.0 { rgb = vec3<f32>(l); }
    let a = g.craft_a.y * 0.01745329252;
    let axis = vec3<f32>(0.577350269);
    rgb = rgb*cos(a)+cross(axis,rgb)*sin(a)+axis*dot(axis,rgb)*(1.0-cos(a));
    let gray = dot(rgb,vec3<f32>(0.2126,0.7152,0.0722));
    rgb = mix(vec3<f32>(gray),rgb,g.craft_a.z)*g.craft_a.x;
    return vec4<f32>(clamp(rgb,vec3<f32>(0.0),vec3<f32>(1.0)),c.a);
}
@fragment
fn fs_main(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    if all(g.craft_a == vec4<f32>(1.0,0.0,1.0,0.0)) && all(g.craft_b == vec4<f32>(1.0,0.0,1.0,0.0)) {
        return base_fragment(pos);
    }
    return craft_color(base_fragment(craft_position(pos)));
}
