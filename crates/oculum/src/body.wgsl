// BodyParts3D and Z-Anatomy: metres, +Y superior.
struct View {
    centre: vec4f, // xyz pivot, w half-height
    angles: vec4f, // yaw, pitch, aspect, clip position
    options: vec4f, // section axis, hover, selection, shading mode
    pan: vec4f,
    motion: vec4f, // preset, phase, angle in radians, reserved
}
@group(0) @binding(0) var<uniform> camera: View;
@group(0) @binding(1) var<storage, read> parts: array<u32>;
struct FascicleFrame { origin: vec4f, axis: vec4f }
@group(0) @binding(5) var<storage, read> frames: array<FascicleFrame>;
struct Vertex {
    @builtin(position) pos: vec4f,
    @location(0) normal: vec3f,
    @location(1) world: vec3f,
    @location(2) @interpolate(flat) id: u32,
    @location(3) tendon: f32,
    @location(4) fibre: vec3f,
}
fn rotate(v: vec3f) -> vec3f {
    let c = cos(camera.angles.x);
    let s = sin(camera.angles.x);
    let p = cos(camera.angles.y);
    let q = sin(camera.angles.y);
    let z = v.x*s + v.z*c;
    return vec3f(c*v.x-s*v.z, p*v.y-q*z, q*v.y+p*z);
}
fn joint(p:vec3f,centre:vec3f,axis:vec3f,a:f32)->vec3f{
    let d=p-centre;
    return centre+d*cos(a)+cross(axis,d)*sin(a)+axis*dot(axis,d)*(1.0-cos(a));
}
// Distal-to-proximal pose chain. Right side is negative X. Smooth envelopes
// across joints avoid separating the soft tissues at the pivot.
fn pose(src:vec3f,segment:u32)->vec3f{
    let k=i32(camera.motion.x);
    if(k==0){return src;}
    let a=camera.motion.z;
    let t=camera.motion.y*6.2831853;
    let cycle=(1.0-cos(t))*0.5;
    let side=select(-1.0,1.0,src.x>0.0);
    let x=abs(src.x);
    let y=src.y;
    let X=vec3f(1,0,0);let Y=vec3f(0,1,0);let Z=vec3f(0,0,1);
    let shoulder=vec3f(side*0.17,1.373,-0.027);
    let elbow=vec3f(side*0.221,1.098,-0.026);
    let wrist=vec3f(side*0.259,0.86,-0.01);
    let hip=vec3f(side*0.081,0.859,-0.002);
    let knee=vec3f(side*0.077,0.435,-0.028);
    let ankle=vec3f(side*0.081,0.075,-0.028);
    var arm=select(0.0,1.0,segment>=1u && segment<=3u);
    var forearm=select(0.0,1.0,segment==2u || segment==3u);
    var hand=select(0.0,1.0,segment==3u);
    var leg=select(0.0,1.0,segment>=4u && segment<=6u);
    var shin=select(0.0,1.0,segment==5u || segment==6u);
    var foot=select(0.0,1.0,segment==6u);
    if(segment==7u){
        arm=smoothstep(0.123,0.188,x)*(1.0-smoothstep(1.37,1.48,y));
        forearm=arm*(1.0-smoothstep(1.066,1.128,y));
        hand=arm*(1.0-smoothstep(0.84,0.89,y));
    }
    if(segment==8u){
        leg=1.0-smoothstep(0.81,0.92,y);
        shin=1.0-smoothstep(0.40,0.47,y);
        foot=1.0-smoothstep(0.055,0.103,y);
    }
    var p=src;
    if(k<=2){
        let stride=sin(t)*side;
        let run=select(1.0,1.65,k==2);
        p=joint(p,knee,X,shin*run*(0.14+0.98*max(0.0,cos(t)*side)));
        p=joint(p,hip,X,-leg*run*(0.12+stride*0.45));
        p=joint(p,elbow,X,-forearm*run*0.53);
        p=joint(p,shoulder,X,arm*stride*0.48);
        p.y+=0.025*run*sin(2.0*t);
    }else if(k<=4){
        let bend=select(cycle,0.5+0.5*sin(2.0*t),k==3);
        // Cancel the net shin rotation at the ankle to keep the soles level.
        p=joint(p,ankle,X,-foot*0.48*bend);
        p=joint(p,knee,X,shin*1.52*bend);
        p=joint(p,hip,X,-leg*1.04*bend);
        p=joint(p,shoulder,X,-arm*1.46);
        p.y-=0.424*(1.0-cos(1.04*bend))+0.36*(1.0-cos(0.48*bend));
        p.z-=0.424*sin(1.04*bend)-0.36*sin(0.48*bend);
        if(k==3){p.y+=0.21*max(0.0,-sin(t));}
    }else if(k<=6){
        p=joint(p,elbow,X,-forearm*1.54*cycle);
        p=joint(p,shoulder,X,arm*(0.77*cycle-select(0.0,1.57,k==5)));
        if(k==5){p=joint(p,vec3f(0.,0.87,0.),X,1.46);}
        p.y-=0.18*cycle;
    }else if(k<=12){
        if(k==7){p=joint(p,shoulder,Z,side*arm*a*0.91);}
        if(k==8){p=joint(p,shoulder,X,-0.42*arm);p=joint(p,shoulder,Z,-side*arm*a);}
        if(k==9||k==10){p=joint(p,shoulder,X,arm*select(a,-a,k==9));}
        if(k>=11){
            p=joint(p,elbow,X,-forearm*1.57);
            p=joint(p,shoulder,Y,arm*side*select(-a,a,k==11));
        }
    }else if(k<=17){
        if(k==15||k==16){
            p=joint(p,elbow,normalize(wrist-elbow),forearm*side*select(a,-a,k==15));
            p=joint(p,elbow,X,-1.57*forearm);
        }else{p=joint(p,elbow,X,-forearm*select(a,2.26893-a,k==14));}
    }else if(k<=21){
        if(k<=19){p=joint(p,wrist,X,hand*select(a,-a,k==18));}
        else{p=joint(p,wrist,Z,hand*side*select(-a,a,k==20));}
    }else if(k<=27){
        if(k<=23){p=joint(p,hip,X,leg*select(a,-a,k==22));}
        else if(k<=25){p=joint(p,hip,Z,leg*side*select(-a,a,k==24));}
        else{p=joint(p,hip,Y,leg*side*select(-a,a,k==26));}
    }else if(k<=31){
        if(k<=29){p=joint(p,knee,X,shin*select(a,2.26893-a,k==29));}
        else{
            p=joint(p,knee,Y,shin*side*select(-a,a,k==30));
            p=joint(p,knee,X,shin*1.2);
        }
    }else if(k<=33){p=joint(p,ankle,X,foot*select(a,-a,k==32));}
    else{p=joint(p,ankle,Z,foot*side*select(-a,a,k==34));}
    return p;
}
@vertex fn model(@location(0) point: vec3f, @location(1) normal: vec4f, @location(2) id: u32) -> Vertex {
    let segment=parts[id]>>24u;
    let posed=pose(point,segment);
    let v = rotate(posed-camera.centre.xyz);
    var n=normal.xyz;
    if(camera.motion.x>0.5){n=normalize(pose(point+0.00015*n,segment)-posed);}
    var xy = v.xy / (camera.centre.w * vec2f(camera.angles.z, 1.0)) + camera.pan.xy;
    if (parts[id] == 0u) { xy = vec2f(3.0); }
    // Interpolate rest coordinates, not the posed world position: the texture
    // stretches with the muscle and doesn't slide across the surface in motion.
    var fibre=vec3f(0.0);
    let paint=parts[id]&0xffffffu;
    if (paint==0xd56855u || paint==0xe7d8c5u || paint==0xf7a337u) {
        let frame=frames[id];
        let axis=select(vec3f(0,1,0),frame.axis.xyz,frame.axis.w>0.0);
        let across=normalize(cross(axis,select(vec3f(0,0,1),vec3f(0,1,0),abs(axis.z)>0.88)));
        let local=point-frame.origin.xyz;
        let along=dot(local,axis);
        let span=select(1.0,0.118/max(length(local),0.042),frame.origin.w>0.5);
        fibre=vec3f(span*vec2f(dot(local,across),dot(local,cross(axis,across))),along)
             * (1000.0/max(frame.axis.w,0.4));
    }
    return Vertex(vec4f(xy,0.5-v.z*0.22,1.0),rotate(n),point,id,normal.w,fibre);
}
// Bundles, finer strands and sparse pale connective septa; suppress detail
// progressively as it falls below two pixels, including on grazing surfaces.
fn strands(p:vec3f,footprint:f32)->f32{
    let bend=0.58*sin(p.z*0.032+p.x*0.045)+0.23*sin(p.z*0.082+p.y*0.12);
    let a=p.x+0.29*p.y+bend;
    let b=p.y-0.18*p.x+0.35*bend;
    let coarse=sin(a*0.78+0.6*sin(b*0.5))+0.60*sin(b*1.16+0.5*sin(a*0.65));
    let medium=sin(a*2.83+0.78*coarse)+0.63*sin(b*3.6+coarse);
    let thin=sin(a*8.14+medium)+0.68*sin(b*9.54+0.5*medium);
    let fascia=pow(0.5+0.5*cos(1.52*a+1.3*sin(0.42*b)+0.34*coarse),7.0);
    return clamp(0.48+0.095*coarse*(1.0-smoothstep(1.8,4.0,footprint))
        +(0.115*medium+0.19*fascia)*(1.0-smoothstep(0.42,1.3,footprint))
        +0.105*thin*(1.0-smoothstep(0.16,0.44,footprint)),0.0,1.0);
}
struct GBuffer {
    @location(0) normal: vec4f,
    @location(1) id: u32,
}
@fragment fn geometry(v: Vertex) -> GBuffer {
    let footprint=length(fwidth(v.fibre.xy))*0.6;
    let plane = i32(camera.options.x);
    if (plane != 0 && v.world[abs(plane)-1] * sign(camera.options.x) > camera.angles.w * sign(camera.options.x)) { discard; }
    var n = normalize(v.normal);
    if (n.z < 0.0) { n = -n; }
    if ((parts[v.id]&0xffffffu) == 0xf4deb5u && camera.pan.w < 1.0) {
        let screen = fract(52.982 * fract(dot(floor(v.pos.xy), vec2f(0.06711,0.005838))));
        if (screen >= camera.pan.w) {discard;}
    }
    let paint=parts[v.id]&0xffffffu;
    var fibre=0.5;
    if (paint==0xd56855u || paint==0xe7d8c5u || paint==0xf7a337u) {
        fibre=strands(v.fibre,footprint);
    }
    // Signed octahedral encoding of front-facing normals leaves two channels
    // for the original tendon mask and the filtered fascicle signal.
    let enc=n.xy/max(0.00001,dot(abs(n),vec3f(1.0)));
    return GBuffer(vec4f(enc*0.5+0.5, v.tendon,fibre),v.id);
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
    let tissue = textureLoad(normals,px,0);
    let enc=tissue.xy*2.0-1.0;
    let n=normalize(vec3f(enc,max(0.0,1.0-abs(enc.x)-abs(enc.y))));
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
    let packed = parts[id]&0xffffffu;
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
        } else if (packed == 0xd56855u || packed == 0xe7d8c5u || packed==0xf7a337u) {
            let insertion=select(smoothstep(0.04,0.96,tissue.b),1.0,packed==0xe7d8c5u);
            let belly=select(vec3f(0.77,0.30,0.235),base,packed==0xf7a337u);
            let fibres=(tissue.a-0.48)*(1.0-insertion*0.62);
            base=mix(belly,vec3f(0.96,0.89,0.77),insertion)
                 +vec3f(0.30,0.31,0.26)*fibres;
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
