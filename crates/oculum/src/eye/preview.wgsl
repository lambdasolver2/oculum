// Analytic intact-eye preview. Independent pipeline: no SDF, PBR or slice
// functions have to compile before the first interactive frame.
fn u(i:u32)->f32 {return rune_param(i);}
fn sphere(o:vec3f,d:vec3f,r:f32)->f32{
    let b=dot(o,d);
    let h=b*b-dot(o,o)+r*r;
    return select(-1.0,-b-sqrt(max(0.0,h)),h>0.0);
}
fn strand(a:f32)->f32{
    return sin(a*93.+sin(31.*a))*0.45+sin(a*147.+0.7)*0.33+sin(a*43.)*0.22;
}
struct PreviewHit { color:vec3f, id:i32 }
fn preview_hit(uv:vec2f)->PreviewHit {
    let q=vec2f((2.*uv.x-1.)*u(0u),1.-2.*uv.y);
    let dir=vec3f(sin(u(2u))*cos(u(3u)),sin(u(3u)),cos(u(2u))*cos(u(3u)));
    let ro=vec3f(u(5u),u(6u),u(7u))+u(4u)*dir;
    let right=normalize(cross(dir,vec3f(0,1,0)));
    let rd=normalize(-dir*u(8u)+q.x*right+q.y*cross(right,dir));
    var col=vec3f(0.047,0.054,0.063)+vec3f(0.105,0.116,0.122)*exp(-1.6*dot(q,q));
    let key=normalize(vec3f(0.46,0.64,0.62));
    let t=sphere(ro,rd,11.86);
    var id=-1;
    if(t>0.){
        let p=ro+t*rd;
        let n=normalize(p);
        let a=atan2(p.y,p.x);
        let l=max(0.,dot(n,key));
        let light=0.56+0.41*l+0.08*n.y;
        col=vec3f(0.99,0.96,0.92)*light+vec3f(0.055,0.055,0.09);
        id=0;
        let lat=abs(fract(a*0.63662+0.5)-0.5);
        if(lat<0.205 && p.z<5.4) {
            let tendon=smoothstep(-1.3,3.8,p.z);
            col=mix(vec3f(0.81,0.29,0.21),vec3f(1.,0.97,0.91),tendon)
                *(light+0.044*strand(a));
            id=25;
        }
    }
    let center=vec3f(0.,0.,5.03);
    let tc=sphere(ro-center,rd,7.8);
    let cp=ro+tc*rd;
    if(tc>0. && cp.z>9.6 && length(cp.xy)<6.18 && (t<0. || tc<t)){
        let n=normalize(cp-center);
        let ray=refract(rd,n,1./1.376);
        let ip=cp.xy+ray.xy*((9.22-cp.z)/min(ray.z,-0.001));
        let r=length(ip);
        let radial=clamp((r-u(12u))/max(0.1,5.75-u(12u)),0.,1.);
        let a=atan2(ip.y,ip.x);
        let fibers=strand(a+0.011*sin(4.*r+a*11.));
        let iris=mix(vec3f(0.39,0.21,0.09),vec3f(0.84,0.67,0.39),smoothstep(0.,0.42,radial))
            *(0.98+0.17*fibers+0.07*cos(radial*19.+fibers*3.));
        col=mix(vec3f(0.048,0.037,0.041),iris,smoothstep(u(12u)-0.04,u(12u)+0.04,r));
        col=mix(col,vec3f(0.19,0.16,0.15),smoothstep(5.05,5.78,r));
        let refl=reflect(rd,n);
        col+=vec3f(1.,0.97,0.91)*pow(max(0.,dot(refl,key)),130.)*0.86;
        col+=vec3f(0.36,0.46,0.56)*pow(1.-clamp(dot(n,-rd),0.,1.),3.);
        // The full model sees the lens through the pupil, and assigns the
        // grazing part of the clear dome to the cornea (oc_render).
        id=select(5,7,r<u(12u));
        if(smoothstep(4.4,6.10,length(cp.xy))>0.55 || r>5.74){id=1;}
    }
    if(id>=0 && id==i32(u(16u))){col=mix(col,vec3f(1.,0.79,0.26),0.32);}
    if(id>=0 && id==i32(u(15u))){col=mix(col,vec3f(0.14,0.74,0.70),0.30);}
    return PreviewHit(clamp(col,vec3f(0.),vec3f(1.)),id);
}
@fragment
fn fs_main(in:RuneShaderIn)->@location(0) vec4f {
    return rune_from_srgb(vec4f(preview_hit(in.uv).color,1.));
}
