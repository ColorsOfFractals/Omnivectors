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
    let t = g.time*0.35;
    let detail = clamp(g.craft_c.x,0.25,2.0);
    let glow = max(g.craft_c.y,0.0);
    var c = vec3<f32>(0.003,0.004,0.012);

let q = p*4.0;
let cell = floor(q);
for(var y=-1;y<=1;y=y+1) {
    for(var x=-1;x<=1;x=x+1) {
        let id = cell+vec2<f32>(f32(x),f32(y));
        let h = fract(sin(dot(id,
                vec2<f32>(127.1,311.7)))*43758.5453);
        let center = id+vec2<f32>(0.5)+
            vec2<f32>(sin(t+h*TAU),cos(t*0.7+h*TAU))*0.3;
        let v = q-center;
        let d = length(v);
        let shell = exp(-abs(d-0.17)*65.0);
        let tail = exp(-abs(v.x+sin(v.y*9.0+t)*0.08)*35.0)*
                   exp(-abs(v.y-0.2)*7.0);
        c += palette(h*0.35+0.35+t*0.03)*
             (shell+tail*0.45+exp(-d*8.0)*0.2*glow);
    }
}

    return tone(c);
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
