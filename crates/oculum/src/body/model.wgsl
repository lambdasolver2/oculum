// BodyParts3D and Z-Anatomy: metres, +Y superior.
struct View {
    centre: vec4f, // xyz pivot, w half-height
    angles: vec4f, // yaw, pitch, aspect, clip position
    options: vec4f, // section axis, hover, selection, shading mode
    pan: vec4f,
    motion: vec4f, // preset, phase, angle in radians, reserved
    idle: vec4f, // clock seconds, breath value, female variant, breathing enabled
    frame: vec4f, // shaded width, shaded height, delivered height, thin-structure growth (px)
}
@group(0) @binding(0) var<uniform> camera: View;
@group(0) @binding(1) var<storage, read> parts: array<u32>;
const GHOST = 0x80000000u;
const SECTION = 0x40000000u;
// Separate depth ranges keep all opaque anatomy in front of regional
// context, while retaining nearest-surface depth testing within each range.
const DEPTH_CENTRE = 0.25;
const DEPTH_SCALE = 0.11;
struct FascicleFrame { origin: vec4f, axis: vec4f }
@group(0) @binding(5) var<storage, read> frames: array<FascicleFrame>;
struct Vertex {
    @builtin(position) pos: vec4f,
    @location(0) normal: vec3f,
    @location(1) world: vec3f,
    @location(2) @interpolate(flat) id: u32,
    @location(3) tendon: f32,
    @location(4) fibre: vec4f, // transverse pair, longitudinal, fan radius
}
fn fibrous(paint: u32) -> bool {
    return paint==0xd56855u || paint==0xe7d8c5u;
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
        let phase=camera.motion.y;
        let crouch=smoothstep(0.0,0.24,phase)*(1.0-smoothstep(0.24,0.38,phase));
        let landing=smoothstep(0.62,0.73,phase)*(1.0-smoothstep(0.73,1.0,phase));
        let bend=select(cycle,crouch+0.78*landing,k==3);
        // Cancel the net shin rotation at the ankle to keep the soles level.
        p=joint(p,ankle,X,-foot*0.48*bend);
        p=joint(p,knee,X,shin*1.52*bend);
        p=joint(p,hip,X,-leg*1.04*bend);
        p=joint(p,shoulder,X,-arm*1.46);
        p.y-=0.424*(1.0-cos(1.04*bend))+0.36*(1.0-cos(0.48*bend));
        p.z-=0.424*sin(1.04*bend)-0.36*sin(0.48*bend);
        if(k==3){p.y+=0.21*sin(3.14159265*clamp((phase-0.38)/0.24,0.0,1.0));}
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
        if(k<=23){
            // Flex the knee in the local limb frame before rotating about the hip.
            if(k==22){p=joint(p,knee,X,shin*min(1.57,a*0.8));}
            p=joint(p,hip,X,leg*select(a,-a,k==22));
        }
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
// Reference atlas living body: female reference proportions and breathing/cardiac deformation,
// evaluated on rest coordinates so every layer (skin, organs, vessels, nerves) moves coherently.
fn atlas_shape(src: vec3f) -> vec3f {
    var q=src;
    let fem=camera.idle.z;
    if (fem>0.001) {
        let shoulder=smoothstep(1.24,1.36,q.y)*(1.0-smoothstep(1.46,1.56,q.y));
        let hips=smoothstep(0.72,0.84,q.y)*(1.0-smoothstep(0.90,1.00,q.y));
        let waist=smoothstep(0.98,1.06,q.y)*(1.0-smoothstep(1.12,1.20,q.y));
        let chest=smoothstep(1.18,1.27,q.y)*(1.0-smoothstep(1.34,1.42,q.y));
        q.x*=1.0+fem*(-0.075*shoulder+0.09*hips-0.055*waist+0.012*chest);
        q.z*=1.0+fem*(0.035*hips-0.02*waist);
        let bx=exp(-(q.x*q.x)/0.0056);
        let by=exp(-((q.y-1.255)*(q.y-1.255))/0.0032);
        let front=smoothstep(0.015,0.11,q.z);
        q.z+=fem*0.018*bx*by*front;
    }
    if (camera.idle.w>0.5) {
        let t=camera.idle.x;
        let m=camera.idle.y-0.32;
        let chest=smoothstep(1.08,1.24,q.y)*(1.0-smoothstep(1.42,1.56,q.y));
        let upper=smoothstep(1.38,1.52,q.y)*(1.0-smoothstep(1.60,1.72,q.y));
        let torso=smoothstep(0.53,0.92,q.y)*(1.0-smoothstep(1.08,1.36,q.y));
        let ex=m*0.052*chest;
        q.x*=1.0+ex;
        q.z*=1.0+ex*1.15;
        q.y+=m*0.0045*chest + m*0.0032*upper;
        q.x+=torso*(0.00235*sin(0.69*t+0.17)+0.00154*cos(0.34*t+2.2));
        q.z+=0.00215*torso*sin(0.53*t+4.1);
        let dy=q.y-1.36;
        let dz=q.z+0.02;
        let a=chest*(0.009*sin(0.92*t-0.92)+0.004*cos(0.37*t+1.2)+0.018*m);
        q.y=1.36+dy*cos(a)-dz*sin(a);
        q.z=-0.02+dy*sin(a)+dz*cos(a);
        let heart=vec3f(0.036,1.359,-0.012);
        let d=q-heart;
        let env=(1.0-smoothstep(0.03,0.18,length(d)))*chest;
        let beat=pow(max(0.0,sin(t*6.2831853*1.17)),6.0);
        q+=d*beat*env*0.035;
    }
    return q;
}
@vertex fn model(@location(0) point: vec3f, @location(1) normal: vec4f, @location(2) id: u32) -> Vertex {
    let segment=(parts[id]>>24u)&0x3fu;
    let ghost=(parts[id]&GHOST)!=0u;
    let shaped=atlas_shape(point);
    var posed=pose(shaped,segment);
    var n=normal.xyz;
    if(camera.motion.x>0.5){n=normalize(pose(atlas_shape(point+0.00015*n),segment)-posed);}
    // Phone-wire antialiasing: grow opaque surfaces by a fixed fraction of a delivered pixel
    // so vessels and nerves narrower than a pixel stay continuous instead of breaking into
    // dashes. Organs grow by well under a millimetre; context and sections stay exact.
    if (!ghost && camera.options.x==0.0 && camera.frame.z>0.0) {
        let pixel=2.0*camera.centre.w/camera.frame.z;
        posed+=normalize(n+vec3f(0.0,0.0,1e-6))*camera.frame.w*pixel;
    }
    let v = rotate(posed-camera.centre.xyz);
    var xy = v.xy / (camera.centre.w * vec2f(camera.angles.z, 1.0)) + camera.pan.xy;
    if (parts[id] == 0u) { xy = vec2f(3.0); }
    // Interpolate rest coordinates, not the posed world position: the texture
    // stretches with the muscle and doesn't slide across the surface in motion.
    var fibre=vec4f(0.0);
    let paint=parts[id]&0xffffffu;
    if (!ghost && fibrous(paint) && camera.options.w==0.0) {
        let frame=frames[id];
        let axis=select(vec3f(0,1,0),frame.axis.xyz,frame.axis.w>0.0);
        let across=normalize(cross(axis,select(vec3f(0,0,1),vec3f(0,1,0),abs(axis.z)>0.88)));
        let local=point-frame.origin.xyz;
        let spacing=select(1.0,max(frame.axis.w,0.4),frame.axis.w>0.0);
        fibre=vec4f(dot(local,across),dot(local,cross(axis,across)),dot(local,axis),
                    0.118*frame.origin.w)*(1000.0/spacing);
    }
    let depth=DEPTH_CENTRE-v.z*DEPTH_SCALE+select(0.0,0.5,ghost);
    return Vertex(vec4f(xy,depth,1.0),rotate(n),point,id,normal.w,fibre);
}
// Bundles, finer strands and sparse pale connective septa; suppress detail
// progressively as it falls below two pixels, including on grazing surfaces.
fn strands(p:vec3f,footprint:vec2f)->f32{
    let bend=1.15*sin(p.z*0.019+p.x*0.038)+0.32*sin(p.z*0.054+p.y*0.085);
    let uv=p.xy+vec2f(bend,0.6*bend+0.68*sin(p.x*0.09-p.z*0.026));
    let bundle=sin(uv*vec2f(0.67,0.81)+0.85*sin(uv.yx*0.34));
    let coarse=bundle*(1.0-smoothstep(vec2f(1.5),vec2f(3.9),footprint));
    var signal=0.48+dot(coarse,vec2f(0.104,0.082));
    if(min(footprint.x,footprint.y)<1.25){
        let phase=uv*vec2f(2.62,3.04)+1.15*bundle+0.62*bundle.yx;
        let strand=sin(phase);
        let ridge=0.5+0.5*cos(phase*0.5+bundle.yx);
        let r4=ridge*ridge*ridge*ridge;
        let medium=(0.105*strand+0.18*(r4*r4-0.20))
            *(1.0-smoothstep(vec2f(0.35),vec2f(1.25),footprint));
        let fine=sin(phase*2.8+strand.yx)
            *(1.0-smoothstep(vec2f(0.12),vec2f(0.42),footprint));
        signal+=dot(medium+0.084*fine,vec2f(1.0,0.8));
    }
    return saturate(signal);
}
struct GBuffer {
    @location(0) normal: vec4f,
    @location(1) id: u32,
}
fn section_normal() -> vec3f {
    var axis=vec3f(0.0);
    axis[i32(abs(camera.options.x))-1]=sign(camera.options.x);
    return rotate(axis);
}
// Outside the diamond of valid octahedral normals. Keep the ID attachment
// untouched: picking and depth tests still use the nearest retained triangle.
fn section_pixel(tissue:vec4f) -> bool {
    return all(tissue.xy==vec2f(1.0));
}
@fragment fn geometry(v: Vertex, @builtin(front_facing) front: bool) -> GBuffer {
    // Project after interpolation so a broad muscle fans continuously across
    // triangles. Soften convergence near the virtual attachment.
    let radius2=dot(v.fibre.xyz,v.fibre.xyz);
    let span=select(1.0,v.fibre.w*inverseSqrt(radius2+900.0),v.fibre.w>0.0);
    let p=vec3f(v.fibre.xy*span,v.fibre.z);
    let dx=dpdx(p.xy);
    let dy=dpdy(p.xy);
    let footprint=sqrt(dx*dx+dy*dy);
    let plane = i32(camera.options.x);
    if (plane != 0 && v.world[abs(plane)-1] * sign(camera.options.x) > camera.angles.w * sign(camera.options.x)) { discard; }
    var n = normalize(v.normal);
    if (n.z < 0.0) { n = -n; }
    let paint=parts[v.id]&0xffffffu;
    let ghost=(parts[v.id]&GHOST)!=0u;
    if (ghost != (v.pos.z>=0.5)) { discard; }
    if (ghost) {
        // Comparison can pick a ghost directly; other context is passive.
        // material channels for shaded straight-alpha colour.
        let tint=vec3f(f32(paint>>16u),f32((paint>>8u)&255u),f32(paint&255u))/255.0;
        let skin=paint==0x5b7c95u;
        let key=max(0.0,dot(n,vec3f(-0.48,0.68,0.56)));
        let light=0.46+0.42*key+0.12*n.z;
        let edge=1.0-n.z;
        let alpha=select(
            (0.16+0.17*edge*edge)*select(1.0,camera.pan.w,paint==0xf4deb5u),
            0.24+0.30*edge*edge+0.05*key,
            skin);
        return GBuffer(vec4f(mix(tint,vec3f(0.79,0.82,0.85),select(0.50,0.16,skin))*light,alpha),
            select(0u,v.id,camera.motion.w>0.5));
    }
    let opacity=bitcast<f32>(parts[arrayLength(&parts)/2u+v.id]);
    if (opacity < 1.0) {
        let screen = fract(52.982 * fract(dot(floor(v.pos.xy), vec2f(0.06711,0.005838))));
        if (screen >= opacity) {discard;}
    }
    // On a closed surface the first hit after cutting is an exit iff the
    // ray entered the retained half-space inside that mesh.
    if (!front && (parts[v.id]&SECTION)!=0u && section_normal().z>0.001) {
        return GBuffer(vec4f(1.0,1.0,0.0,0.0),v.id);
    }
    var fibre=0.5;
    if (camera.options.w==0.0 && fibrous(paint)) {
        fibre=strands(p,footprint);
        // The transverse gradients span the projected bundle width. Catch
        // light across the strands, fading the sheen on end-on views.
        let across=-0.562*dx-0.827*dy;
        let sheen=dot(across,across)/max(dot(footprint,footprint),0.0001);
        fibre=saturate(fibre+0.11*(sheen-0.5));
    } else if (camera.options.w==0.0 && camera.motion.x>0.5) {
        fibre=marble(v.world*84.0);
    }
    // Signed octahedral encoding of front-facing normals leaves two channels
    // for the original tendon mask and the filtered fascicle signal.
    let enc=n.xy/max(0.00001,dot(abs(n),vec3f(1.0)));
    return GBuffer(vec4f(enc*0.5+0.5, v.tendon,fibre),v.id);
}
@group(0) @binding(2) var normals: texture_2d<f32>;
@group(0) @binding(3) var ids: texture_2d<u32>;
@group(0) @binding(4) var depths: texture_depth_2d;
@group(0) @binding(6) var shadows: texture_2d<f32>;
const KEY = vec3f(-0.385,0.567,0.728);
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
fn decode_normal(encoded:vec2f)->vec3f {
    let enc=encoded*2.0-1.0;
    return normalize(vec3f(enc,max(0.0,1.0-abs(enc.x)-abs(enc.y))));
}
@fragment fn contacts(@builtin(position) pos: vec4f) -> @location(0) vec2f {
    let px = vec2i(pos.xy);
    let depth = textureLoad(depths,px,0);
    if (depth>=0.5) {return vec2f(1.0);}
    let size = vec2f(textureDimensions(depths));
    let tissue=textureLoad(normals,px,0);
    // The exit surface depth is not the depth of the planar cut.
    if (section_pixel(tissue)) {return vec2f(1.0);}
    let n=decode_normal(tissue.xy);
    let scale = 2.0*camera.centre.w/size.y;
    // Contact shadows: sample the visible hemisphere in an expanding spiral.
    var occlusion = 0.0;
    var key_block = 0.0;
    // Interleaved angles cover the hemisphere across each 3x3 filter footprint.
    let jitter = fract(52.982*fract(dot(vec2f(px),vec2f(0.06711,0.005838))));
    let count = select(12, 24, camera.pan.z > 0.5);
    // Shaded pixels per delivered pixel: keep the reach constant on screen.
    let supersample = max(1.0,camera.frame.y/max(camera.frame.z,1.0));
    let radius = min(48.0*supersample,0.052/scale);
    var ray = vec2f(cos(jitter*6.283),sin(jitter*6.283));
    // Rotate by the golden angle without evaluating trig per depth sample.
    let spiral = mat2x2f(vec2f(-0.73737,0.67549),vec2f(-0.67549,-0.73737));
    for (var i = 0; i < count; i++) {
        let t = (f32(i)+jitter)/f32(count);
        let delta = vec2i(round(ray*(1.0+t*t*radius)));
        ray = spiral*ray;
        let tap = px+delta;
        if (any(tap<vec2i(0)) || any(tap>=vec2i(size))) {continue;}
        let sample_depth = textureLoad(depths,tap,0);
        if (sample_depth >= 0.5) { continue; }
        let dz = (depth-sample_depth)/DEPTH_SCALE;
        let dv = vec3f(vec2f(tap-px)*vec2f(scale,-scale),dz);
        let dist = max(length(dv),0.000001);
        let dir = dv/dist;
        let block = max(0.0,dot(n,dir)-0.075)*(1.0-smoothstep(0.004,0.078,dist));
        occlusion += block;
        key_block += block*max(0.0,dot(dir,KEY));
    }
    return exp(-vec2f(2.6*occlusion,3.8*key_block)/f32(count));
}
// Reject taps off the local tangent plane, preserving thin vessels and folds.
fn filter_contacts(px:vec2i,depth:f32,n:vec3f,scale:f32)->vec2f {
    var sum=vec2f(0.0);
    var weights=0.0;
    let last=vec2i(textureDimensions(depths))-1;
    for(var y=-1;y<=1;y++){
        for(var x=-1;x<=1;x++){
            let tap=clamp(px+vec2i(x,y),vec2i(0),last);
            let dz=(depth-textureLoad(depths,tap,0))/(DEPTH_SCALE*scale);
            let offset=vec3f(vec2f(tap-px)*vec2f(1,-1),dz);
            let h=dot(n,offset);
            let w=1.0/(1.0+0.32*f32(x*x+y*y)+4.0*h*h+0.06*dz*dz);
            sum+=textureLoad(shadows,tap,0).rg*w;
            weights+=w;
        }
    }
    return max(vec2f(0.26,0.18),sum/weights);
}
fn section_edge(px:vec2i,id:u32,radius:f32,n:vec3f)->f32 {
    let size=vec2i(textureDimensions(ids));
    var hits=0.0;
    var ray=vec2f(1,0);
    for(var i=0;i<8;i++){
        // Project a circle on the plane to an ellipse on screen.
        let slope=n.xy*vec2f(1,-1);
        let delta=ray-slope*(dot(slope,ray)/(1.0+n.z));
        let tap=px+vec2i(round(delta*radius));
        if(all(tap>=vec2i(0)) && all(tap<size)){
            if(textureLoad(ids,tap,0).x!=id || !section_pixel(textureLoad(normals,tap,0))){
                hits+=1.0;
            }
        }
        ray=vec2f(ray.x-ray.y,ray.x+ray.y)*0.70710678;
    }
    return saturate(hits*0.36);
}
fn section_color(px:vec2i,id:u32,uv:vec2f,scale:f32,base:vec3f)->vec3f {
    let n=section_normal();
    let xy=(uv*vec2f(1,-1)-camera.pan.xy)*camera.centre.w*vec2f(camera.angles.z,1);
    let axis=i32(abs(camera.options.x))-1;
    let distance=(camera.angles.w-camera.centre[axis])*sign(camera.options.x);
    let z=(distance-dot(xy,n.xy))/n.z;
    let basis=mat3x3f(rotate(vec3f(1,0,0)),rotate(vec3f(0,1,0)),rotate(vec3f(0,0,1)));
    let world=camera.centre.xyz+vec3f(xy,z)*basis;
    let outline=section_edge(px,id,1.35*max(1.0,camera.frame.y/max(camera.frame.z,1.0)),n);
    var color=base;
    if(camera.options.w==0.0){
        // Illustrative material sampled on the plane, not measured interiors.
        let variation=marble(world*145.0)-0.5;
        if((parts[id]&0xffffffu)==0xf4deb5u){
            var cortex=outline;
            if(scale<0.001){
                cortex=mix(outline,section_edge(px,id,0.0016/scale,n),
                           1.0-smoothstep(0.0007,0.001,scale));
            }
            let detail=1.0-smoothstep(0.00022,0.0011,scale/n.z);
            var lattice=0.0;
            if(detail>0.0){
                let fine=marble(world*1860.0)-0.5;
                let field=marble(world*940.0)+0.38*fine;
                lattice=detail*(0.59-smoothstep(0.01,0.16,abs(field-0.5))+0.55*fine);
            }
            let core=vec3f(0.88,0.75,0.57)+vec3f(0.12,0.16,0.18)*variation
                     +vec3f(0.22,0.28,0.27)*lattice;
            color=mix(core,vec3f(0.99,0.93,0.79),cortex);
        }else{
            color=base*(0.93+0.19*variation);
        }
        color*=0.84+0.19*max(0.0,dot(n,KEY));
    }else if(camera.options.w==2.0){
        color=vec3f(0.98,0.94,0.84);
    }
    return color*(1.0-0.79*outline);
}
fn highlight(id:u32,color:vec3f,edge:f32)->vec4f {
    var result=color;
    if (id == u32(camera.options.z)) { result = mix(result,vec3f(1.0,0.71,0.21),0.48+0.3*edge); }
    if (id == u32(camera.options.y)) { result += vec3f(0.21,0.17,0.09)+0.12*edge; }
    return vec4f(result,1.0);
}
@fragment fn studio(@builtin(position) pos: vec4f) -> @location(0) vec4f {
    let px = vec2i(pos.xy);
    let size = vec2f(textureDimensions(ids));
    let uv = (pos.xy/size-0.5)*2.0;
    let id = textureLoad(ids,px,0).x;
    let tissue = textureLoad(normals,px,0);
    let bg = vec3f(0.043,0.050,0.058)+vec3f(0.092,0.098,0.101)*exp(-1.32*dot(uv,uv));
    if (id == 0u || (parts[id]&GHOST)!=0u) {
        let floor_y = camera.centre.y / camera.centre.w - camera.pan.y;
        let shadow_uv = vec2f((uv.x-camera.pan.x)*camera.angles.z*camera.centre.w/0.32,
            (uv.y-floor_y)*camera.centre.w/0.048);
        let contact = exp(-dot(shadow_uv, shadow_uv))*max(0.0,cos(camera.angles.y));
        return vec4f(mix(bg*(1.0-0.60*contact),tissue.rgb,tissue.a),1.0);
    }
    let scale = 2.0*camera.centre.w/size.y;
    let packed = parts[id]&0xffffffu;
    var base = vec3f(f32(packed>>16u),f32((packed>>8u)&255u),f32(packed&255u))/255.0;
    if(section_pixel(tissue)){
        return highlight(id,section_color(px,id,uv,scale,base),0.0);
    }
    let n=decode_normal(tissue.xy);
    let depth = textureLoad(depths,px,0);
    let shadow=filter_contacts(px,depth,n,scale);
    let ao=shadow.x;
    let visibility=shadow.y;
    let edge = (1.0-n.z)*(1.0-n.z);
    var color = base*(0.74+0.26*n.z)*ao;
    if (camera.options.w == 0.0) {
        // Moist organ capsule by default. Keep the catalogue's colour cues.
        var gloss=0.155;
        var exponent=48.0;
        var wrap=0.23;
        if (fibrous(packed)) {
            let fibres=tissue.a-0.48;
            // Pale septa continue into the insertion along the same fascicles.
            let insertion=select(smoothstep(0.09,0.89,tissue.b+0.27*fibres),1.0,packed==0xe7d8c5u);
            let belly=vec3f(0.79,0.296,0.243);
            let septa=smoothstep(0.19,0.50,fibres);
            base=mix(belly+vec3f(0.26,0.20,0.17)*fibres,
                     vec3f(0.948,0.906,0.836)+0.13*fibres,
                     mix(0.18*septa,1.0,insertion));
            gloss=0.092+0.045*insertion+0.12*fibres;
            exponent=17.0+19.0*insertion;
            wrap=0.26;
        } else {
            let bone=packed==0xf4deb5u;
            let lung=packed==0xd98b86u;
            var mottling=tissue.a-0.5;
            var pores=0.0;
            // In motion the geometry pass supplies rest-space variation.
            // Otherwise evaluate it only once per visible pixel.
            if(camera.motion.x<0.5){
                let projected=vec3f((uv*vec2f(1,-1)-camera.pan.xy)*camera.centre.w*vec2f(camera.angles.z,1.0),(DEPTH_CENTRE-depth)/DEPTH_SCALE);
                let basis=mat3x3f(rotate(vec3f(1,0,0)),rotate(vec3f(0,1,0)),rotate(vec3f(0,0,1)));
                let world=camera.centre.xyz+projected*basis;
                mottling=marble(world*84.0)-0.5;
                let detail=1.0-smoothstep(0.00025,0.0012,scale/max(n.z,0.15));
                if((bone || lung) && detail>0.0){
                    pores=smoothstep(0.63,0.90,marble(world*760.0))*detail;
                }
            }
            if(bone){
                base=vec3f(0.953,0.887,0.746)+vec3f(0.066,0.104,0.147)*mottling
                     -vec3f(0.052,0.065,0.078)*pores;
                gloss=0.047*(1.0-pores);
                exponent=12.0;
                wrap=0.14;
            } else if(packed==0xb9cbd5u){
                base=vec3f(0.80,0.855,0.873)+0.035*mottling;
                gloss=0.19;
                exponent=58.0;
            } else if(packed==0xe54940u || packed==0x659ee0u){
                base=select(vec3f(0.18,0.337,0.742),vec3f(0.817,0.139,0.138),packed==0xe54940u);
                base*=1.0+0.046*mottling;
                gloss=0.235;
                exponent=54.0;
                wrap=0.34;
            } else if(packed==0x983f38u || packed==0x954659u || packed==0xbc6853u){
                // Smooth, reflective capsules over darker parenchyma.
                base+=vec3f(0.112,0.051,0.042)*mottling;
                gloss=0.39+0.065*mottling;
                exponent=86.0;
                wrap=0.18;
            } else if(packed==0xc26559u){
                base=vec3f(0.665,0.255,0.218)+vec3f(0.18,0.11,0.085)*mottling;
                gloss=0.245;
                exponent=56.0;
            } else if(packed==0xe8996eu || packed==0xc3856au){
                base=select(vec3f(0.939,0.694,0.59),vec3f(0.865,0.604,0.503),packed==0xc3856au);
                base+=vec3f(0.048,0.11,0.097)*mottling;
                gloss=0.182;
                wrap=0.36;
            } else if(packed==0xf2c85bu || packed==0xf5cd67u){
                base=vec3f(0.977,0.818,0.457)+0.085*mottling;
                gloss=0.096;
                exponent=28.0;
                wrap=0.32;
            } else if(lung){
                base+=vec3f(0.17,0.225,0.22)*mottling-0.14*pores;
                gloss=0.082;
                exponent=19.0;
            } else {
                base*=1.0+0.115*mottling;
                gloss+=0.07*mottling;
                if(packed==0xc6a893u || packed==0xe6d6c3u){gloss=0.062;}
            }
        }
        let fill=normalize(vec3f(0.65,0.12,0.42));
        let rim=normalize(vec3f(0.65,0.55,-0.48));
        let diffuse=saturate((dot(n,KEY)+wrap)/(1.0+wrap));
        let ambient=vec3f(0.315,0.303,0.299)+vec3f(0.048,0.065,0.089)*n.y;
        let light=ambient+vec3f(0.208,0.235,0.277)*max(0.0,dot(n,fill));
        // A broad softbox around a tighter reflection on wet tissue.
        let halfDot=saturate(dot(n,normalize(KEY+vec3f(0,0,1))));
        let broad=pow(halfDot,0.25*exponent);
        let spec=0.29*broad+0.71*broad*broad*broad*broad;
        let back=max(0.0,dot(n,rim))*(0.22+0.78*edge);
        let scatter=vec3f(0.26,0.098,0.062)*wrap*(1.0-diffuse);
        // Ambient and direct visibility are distinct: keep bounce in creases.
        let direct=base*vec3f(0.689,0.661,0.628)*diffuse+gloss*spec;
        color=base*(light+scatter)*ao+direct*visibility*sqrt(ao)
            +vec3f(0.23,0.265,0.32)*back*ao;
        let excess=max(color-0.88,vec3f(0.0));
        color=min(color,vec3f(0.88))+excess/(1.0+8.333*excess);
    }
    if (camera.options.w == 2.0) { color = vec3f(0.98,0.94,0.84)*mix(0.16,1.0,smoothstep(0.0,0.72,n.z)*ao); }
    return highlight(id,color,edge);
}
// Delivery: the scene is shaded supersampled; each delivered pixel box-filters its footprint
// in linear light, so silhouettes, sub-pixel vessels and dithered translucency resolve to
// smooth coverage instead of stair steps that crawl while the body breathes.
struct Finish {
    frame: vec4f, // delivered width, height, dither amount, vignette strength
    mode: vec4f,  // x: cut-out (transparent background, coverage alpha)
}
@group(0) @binding(7) var lit: texture_2d<f32>;
@group(0) @binding(9) var<uniform> finish: Finish;
struct Delivered {
    @location(0) color: vec4f,
    @location(1) id: u32,
}
// Bilinear tap blended after decoding, so fractional ratios stay gamma-correct. At integer
// ratios every tap lands on a texel centre and this is an exact load.
fn linear_tap(p: vec2f, last: vec2i) -> vec3f {
    let q = p-0.5;
    let base = vec2i(floor(q));
    let f = q-floor(q);
    let at = vec4i(base, base+1);
    let a = pow(textureLoad(lit,clamp(at.xy,vec2i(0),last),0).rgb,vec3f(2.2));
    let b = pow(textureLoad(lit,clamp(at.zy,vec2i(0),last),0).rgb,vec3f(2.2));
    let c = pow(textureLoad(lit,clamp(at.xw,vec2i(0),last),0).rgb,vec3f(2.2));
    let d = pow(textureLoad(lit,clamp(at.zw,vec2i(0),last),0).rgb,vec3f(2.2));
    return mix(mix(a,b,f.x),mix(c,d,f.x),f.y);
}
@fragment fn present(@builtin(position) pos: vec4f) -> Delivered {
    let size = vec2i(textureDimensions(lit));
    let last = size-1;
    let inner = vec2f(size);
    let ratio = inner/finish.frame.xy;
    let centre = pos.xy*ratio;
    let n = i32(clamp(ceil(max(ratio.x,ratio.y)-0.05),1.0,3.0));
    let cutout = finish.mode.x>0.5;
    var sum = vec3f(0.0);
    var covered = 0.0;
    var found: array<u32,9>;
    var taps = 0;
    for (var y = 0; y < n; y++) {
        for (var x = 0; x < n; x++) {
            let p = centre+((vec2f(f32(x),f32(y))+0.5)/f32(n)-0.5)*ratio;
            let id = textureLoad(ids,clamp(vec2i(floor(p)),vec2i(0),last),0).x;
            found[taps] = id;
            taps++;
            if (cutout && id==0u) { continue; }
            sum += linear_tap(p,last);
            covered += 1.0;
        }
    }
    // Pick the structure covering most of the pixel, so thin vessels stay pickable.
    var best = 0u;
    var most = 0;
    for (var i = 0; i < taps; i++) {
        if (found[i]==0u) { continue; }
        var count = 0;
        for (var j = 0; j < taps; j++) {
            if (found[j]==found[i]) { count++; }
        }
        if (count>most) { most = count; best = found[i]; }
    }
    if (cutout) {
        if (covered==0.0) { return Delivered(vec4f(0.0),0u); }
        let straight = pow(sum/covered,vec3f(1.0/2.2));
        return Delivered(vec4f(saturate(straight),covered/f32(taps)),best);
    }
    var color = pow(sum/max(covered,1.0),vec3f(1.0/2.2));
    // A gentle lens falloff, as in a studio photograph.
    let xy = (pos.xy/finish.frame.xy-0.5)*2.0;
    color *= max(0.7,1.0-finish.frame.w*dot(xy,xy));
    // Sub-LSB dither keeps the dark studio gradient free of 8-bit banding.
    let noise = fract(52.982*fract(dot(floor(pos.xy),vec2f(0.06711,0.005838))));
    color += (noise-0.5)*finish.frame.z/255.0;
    return Delivered(vec4f(saturate(color),1.0),best);
}
