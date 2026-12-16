// BodyParts3D: metres, +Y superior. One draw per visible system.
struct View {
    centre: vec4f, // xyz pivot, w half-height
    angles: vec4f, // yaw, pitch, aspect, clip position
    options: vec4f, // section axis, hover, selection, shading mode
    pan: vec4f,
}
@group(0) @binding(0) var<uniform> camera: View;
@group(0) @binding(1) var<storage, read> parts: array<u32>;
struct Vertex {
    @builtin(position) pos: vec4f,
    @location(0) normal: vec3f,
    @location(1) world: vec3f,
    @location(2) @interpolate(flat) id: u32,
}
fn rotate(v: vec3f) -> vec3f {
    let c = cos(camera.angles.x);
    let s = sin(camera.angles.x);
    let p = cos(camera.angles.y);
    let q = sin(camera.angles.y);
    let z = v.x*s + v.z*c;
    return vec3f(c*v.x-s*v.z, p*v.y-q*z, q*v.y+p*z);
}
@vertex fn model(@location(0) point: vec3f, @location(1) normal: vec4f, @location(2) id: u32) -> Vertex {
    let v = rotate(point-camera.centre.xyz);
    var xy = v.xy / (camera.centre.w * vec2f(camera.angles.z, 1.0)) + camera.pan.xy;
    if (parts[id] == 0u) { xy = vec2f(3.0); }
    return Vertex(vec4f(xy,0.5-v.z*0.22,1.0),rotate(normal.xyz),point,id);
}
struct GBuffer {
    @location(0) normal: vec4f,
    @location(1) id: u32,
}
@fragment fn geometry(v: Vertex) -> GBuffer {
    let plane = i32(camera.options.x);
    if (plane != 0 && v.world[abs(plane)-1] * sign(camera.options.x) > camera.angles.w * sign(camera.options.x)) { discard; }
    var n = normalize(v.normal);
    if (n.z < 0.0) { n = -n; }
    return GBuffer(vec4f(n*0.5+0.5, 1.0),v.id);
}
@group(0) @binding(2) var normals: texture_2d<f32>;
@group(0) @binding(3) var ids: texture_2d<u32>;
@group(0) @binding(4) var depths: texture_depth_2d;
@vertex fn screen(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
    return vec4f(f32(i&1u)*4.0-1.0, f32(i>>1u)*4.0-1.0, 0.0, 1.0);
}
fn grain(p: vec3f) -> f32 {
    var v = fract(p*vec3f(0.1031,0.1030,0.0973));
    v += dot(v,v.yzx+33.33);
    return fract((v.x+v.y)*v.z);
}
fn marble(p: vec3f) -> f32 {
    let b = floor(p);
    let f = smoothstep(vec3f(0.0),vec3f(1.0),fract(p));
    let i = vec3f(1,0,0);
    let j = vec3f(0,1,0);
    let k = vec3f(0,0,1);
    return mix(mix(mix(grain(b),grain(b+i),f.x),mix(grain(b+j),grain(b+i+j),f.x),f.y),
               mix(mix(grain(b+k),grain(b+i+k),f.x),mix(grain(b+j+k),grain(b+i+j+k),f.x),f.y),f.z);
}
@fragment fn studio(@builtin(position) pos: vec4f) -> @location(0) vec4f {
    let px = vec2i(pos.xy);
    let size = vec2f(textureDimensions(ids));
    let uv = (pos.xy/size-0.5)*2.0;
    let id = textureLoad(ids,px,0).x;
    let bg = vec3f(0.043,0.050,0.058)+vec3f(0.092,0.098,0.101)*exp(-1.32*dot(uv,uv));
    if (id == 0u) {
        let floor_y = camera.centre.y / camera.centre.w - camera.pan.y;
        let shadow_uv = vec2f((uv.x-camera.pan.x)*camera.angles.z*camera.centre.w/0.32,
            (uv.y-floor_y)*camera.centre.w/0.048);
        let contact = exp(-dot(shadow_uv, shadow_uv))*max(0.0,cos(camera.angles.y));
        return vec4f(bg*(1.0-0.60*contact),1.0);
    }
    let n = normalize(textureLoad(normals,px,0).xyz*2.0-1.0);
    let depth = textureLoad(depths,px,0);
    let scale = 2.0*camera.centre.w/size.y;
    // Contact shadows: sample the visible hemisphere in an expanding spiral.
    var ao = 0.0;
    let jitter = grain(vec3f(pos.xy,1.0));
    let count = select(12, 24, camera.pan.z > 0.5);
    for (var i = 0; i < count; i++) {
        let t = (f32(i)+jitter)/f32(count);
        let angle = f32(i)*2.39996 + jitter*6.28;
        let delta = vec2i(round(vec2f(cos(angle),sin(angle))*(1.0+t*t*min(42.0,0.045/scale))));
        let tap = clamp(px+delta,vec2i(0),vec2i(size)-1);
        let dz = (depth-textureLoad(depths,tap,0))/0.22;
        let dv = vec3f(vec2f(delta)*vec2f(scale,-scale),dz);
        let dist = max(length(dv),0.000001);
        ao += max(0.0,dot(n,dv)/dist-0.06)*(1.0-smoothstep(0.0,0.07,dist));
    }
    ao = clamp(1.0-ao*2.5/f32(count),0.26,1.0);
    let packed = parts[id];
    var base = vec3f(f32(packed>>16u),f32((packed>>8u)&255u),f32(packed&255u))/255.0;
    // Reconstruct model coordinates so pores and fibres remain attached during rotation.
    let projected = vec3f((uv*vec2f(1,-1)-camera.pan.xy)*camera.centre.w*vec2f(camera.angles.z,1.0),(0.5-depth)/0.22);
    let basis = mat3x3f(rotate(vec3f(1,0,0)),rotate(vec3f(0,1,0)),rotate(vec3f(0,0,1)));
    let world = camera.centre.xyz + projected*basis;
    if (camera.options.w == 0.0) {
        let detail = 1.0-smoothstep(0.0004,0.002,scale);
        if (packed == 0xf4deb5u) {
            let pores = smoothstep(0.69,0.92,marble(world*830.0))*detail;
            let mineral = marble(world*75.0)-0.5;
            base *= 0.98+0.12*mineral-0.18*pores;
            base.b -= 0.043*marble(world*180.0);
        } else if (packed == 0xd56855u) {
            let fibres = marble(world*vec3f(780,62,780));
            base *= 0.88+0.20*fibres;
            base += vec3f(0.12,0.13,0.11)*smoothstep(0.58,0.88,fibres)*detail;
        } else {
            base *= 0.965 + 0.07*marble(world*126.0);
        }
    }
    let key = normalize(vec3f(-0.55,0.78,0.65));
    let fill = normalize(vec3f(0.65,0.12,0.42));
    let rim = normalize(vec3f(0.65,0.55,-0.48));
    let light = vec3f(0.38,0.37,0.36) + vec3f(0.68,0.66,0.61)*max(0.0,dot(n,key))
        + vec3f(0.16,0.20,0.26)*max(0.0,dot(n,fill));
    let edge = pow(1.0-abs(n.z),2.0);
    let spec = pow(max(0.0,dot(n,normalize(key+vec3f(0,0,1)))),26.0);
    var color = (base*light*(0.992+0.016*jitter) + 0.074*spec)*ao
        + vec3f(0.30,0.35,0.42)*max(0.0,dot(n,rim))*edge;
    if (camera.options.w == 1.0) { color = base*(0.74+0.26*n.z)*ao; }
    if (camera.options.w == 2.0) { color = vec3f(0.98,0.94,0.84)*mix(0.16,1.0,smoothstep(0.0,0.72,n.z)*ao); }
    if (id == u32(camera.options.z)) { color = mix(color,vec3f(1.0,0.71,0.21),0.48+0.3*edge); }
    if (id == u32(camera.options.y)) { color += vec3f(0.21,0.17,0.09)+0.12*edge; }
    return vec4f(color,1.0);
}
