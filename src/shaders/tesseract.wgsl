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

fn project4(v: vec4<f32>, t: f32) -> vec2<f32> {
    var q = v;
    q.x = v.x*cos(t)-v.w*sin(t);
    q.w = v.x*sin(t)+v.w*cos(t);
    let yz = rot(q.yz,t*0.71);
    q.y = yz.x;
    q.z = yz.y;

    let k = 2.8/(3.8-q.w);
    let p = q.xyz*k;
    let xz = rot(p.xz,t*0.43);
    return vec2<f32>(xz.x,p.y)*0.85/(2.7-xz.y);
}

fn vertex4(i: u32) -> vec4<f32> {
    return vec4<f32>(
        f32(i & 1u),
        f32((i>>1u)&1u),
        f32((i>>2u)&1u),
        f32((i>>3u)&1u)
    )*2.0-1.0;
}

fn segment_distance(p: vec2<f32>, a: vec2<f32>,
                    b: vec2<f32>) -> f32 {
    let v = b-a;
    let h = clamp(dot(p-a,v)/max(dot(v,v),0.00001),0.0,1.0);
    return length(p-a-v*h);
}

fn base_fragment(pos: vec4<f32>) -> vec4<f32> {
    let p = (pos.xy*2.0-g.resolution)/g.resolution.y;
    let t = g.time*0.34+g.seed*0.08;
    var c = vec3<f32>(0.004,0.006,0.018);

    for(var i=0u; i<16u; i=i+1u) {
        let a = project4(vertex4(i),t);
        for(var axis=0u; axis<4u; axis=axis+1u) {
            let bit = 1u<<axis;
            if (i & bit)==0u {
                let b = project4(vertex4(i|bit),t);
                let d = segment_distance(p,a,b);
                let tint = palette(f32(axis)*0.21+t*0.06);
                c += tint*(exp(-d*300.0)
                    + exp(-d*42.0)*0.12*g.craft_c.y);
            }
        }
        c += palette(f32(i)*0.06)*exp(-length(p-a)*100.0)*0.7;
    }
    return tone(c*1.5);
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
