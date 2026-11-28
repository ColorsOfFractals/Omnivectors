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

const TAU: f32 = 6.28318530718;

@vertex
fn vs_main(
    @builtin(vertex_index) index: u32
) -> @builtin(position) vec4<f32> {
    let positions = array<vec2<f32>, 3>(
        vec2<f32>(-1.0, -1.0),
        vec2<f32>(3.0, -1.0),
        vec2<f32>(-1.0, 3.0)
    );
    return vec4<f32>(positions[index], 0.0, 1.0);
}

fn palette(x: f32) -> vec3<f32> {
    return 0.5 + 0.5 * cos(
        TAU * (vec3<f32>(x) + vec3<f32>(0.0, 0.33, 0.67))
    );
}

fn rot(p: vec2<f32>, a: f32) -> vec2<f32> {
    return vec2<f32>(
        p.x * cos(a) - p.y * sin(a),
        p.x * sin(a) + p.y * cos(a)
    );
}

fn hash(p: vec2<f32>) -> f32 {
    return fract(sin(dot(p, vec2<f32>(127.1, 311.7))) * 43758.5453);
}

fn tone(c: vec3<f32>) -> vec4<f32> {
    return vec4<f32>(
        vec3<f32>(1.0) - exp(-max(c, vec3<f32>(0.0))),
        1.0
    );
}

fn base_fragment(pos: vec4<f32>) -> vec4<f32> {
    let p = (pos.xy*2.0-g.resolution)/g.resolution.y;
    let t = g.time*0.28;
    let r = length(p);
    let n = max(4.0,round(9.0*g.craft_c.x));
    let a = atan2(p.y,p.x)+t*0.3;
    let u = fract(a*n/TAU);
    let fold = abs(u*2.0-1.0);
    let ridge = r*(0.8+fold*0.35);
    let wave = sin(ridge*18.0-t*2.0);
    let facets = floor(ridge*7.0+sin(t)*0.4);

    let tint = palette(
        facets*0.12+floor(a*n/TAU)*0.045
        +t*0.08+g.seed*0.04
    );

    let shade = 0.15+0.7*fold+wave*0.12;
    let edge = exp(-abs(wave)*28.0);
    let crease = exp(-abs(u-0.5)*100.0);

    let mask = 1.0-smoothstep(0.68,0.94,ridge);

    var c = tint*shade*mask;
    c += tint*(edge+crease)*0.24*g.craft_c.y*mask;

    return tone(c*1.8);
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
