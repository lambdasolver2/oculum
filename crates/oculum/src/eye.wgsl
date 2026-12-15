// OCULUM procedural eye renderer. Uniform slots (see eye_shader.rs):
// 0 aspect | 1 time | 2 yaw | 3 pitch | 4 dist | 5..7 tgt | 8 fov_scale | 9 view_mode
// 10 cutaway | 11 explode | 12 pupil_r | 13 accommodation | 14 flow | 15 selected | 16 hovered
// 17 ray_mode | 18 quality | 19 systems_mask | 20 vis_lo | 21 vis_hi | 22 isolate
// 23 scenario_idx | 24 scenario_t | 25 scenario_eye | 26 scenario_env | 27 aura_tia (0 aura, 1 tia)
// 28 aura_side (+1 right hemifield loss -> left V1, -1 left hemifield loss -> right V1)
// 29 extra visibility bits for structures 28+ (bit 0 = short ciliary nerves)

struct OcHit { d: f32, id: i32 }

fn u(i: u32) -> f32 { return rune_param(i); }

fn oc_cut_z() -> f32 {
    return mix(13.4, -5.5, clamp(u(10u), 0.0, 1.0));
}

fn oc_cut_sd(q: vec3<f32>) -> f32 {
    let cz = oc_cut_z();
    let c2 = vec3<f32>(7.2, 7.2, (cz + 15.0) * 0.5);
    let h = vec3<f32>(7.8, 7.8, (15.0 - cz) * 0.5);
    let dd = abs(q - c2) - h;
    return max(dd.x, max(dd.y, dd.z));
}

fn oc_cut(d: f32, q: vec3<f32>) -> f32 {
    if (u(10u) < 0.0005) { return d; }
    return max(d, -oc_cut_sd(q));
}

fn oc_capsule(p: vec3<f32>, a: vec3<f32>, b: vec3<f32>, r: f32) -> f32 {
    let pa = p - a;
    let ba = b - a;
    let h = clamp(dot(pa, ba) / max(dot(ba, ba), 1e-5), 0.0, 1.0);
    return length(pa - ba * h) - r;
}

fn oc_seg2(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>) -> f32 {
    let pa = p - a;
    let ba = b - a;
    let h = clamp(dot(pa, ba) / max(dot(ba, ba), 1e-5), 0.0, 1.0);
    return length(pa - ba * h);
}

fn oc_ellipsoid(p: vec3<f32>, r: vec3<f32>) -> f32 {
    let k0 = length(p / r);
    let k1 = length(p / (r * r));
    return k0 * (k0 - 1.0) / max(k1, 1e-4);
}

fn oc_sys(id: i32) -> u32 {
    if (id == 0 || id == 1 || id == 3) { return 1u; }
    if (id == 16 || id == 19 || id == 20 || id == 21 || id == 22 || id == 23 || id == 24) { return 2u; }
    if (id == 5 || id == 8 || id == 9) { return 4u; }
    if (id == 2 || id == 4 || id == 6 || id == 7 || id == 10 || id == 11) { return 8u; }
    if (id == 25) { return 32u; }
    return 16u;
}

fn oc_vis(id: i32) -> bool {
    let sel = i32(u(15u));
    if (u(22u) > 0.5) {
        return id == sel || (id == 12 && (sel == 12 || sel == 13 || sel == 14 || sel == 17 || sel == 19 || sel == 20 || sel == 6 || sel == 4 || sel == 10 || sel == 11));
    }
    let sys = u32(clamp(u(19u), 0.0, 63.0));
    if ((sys & oc_sys(id)) == 0u) { return false; }
    if (id < 14) {
        let bits = u32(clamp(u(20u), 0.0, 16383.0));
        return (bits & (1u << u32(id))) != 0u;
    }
    if (id >= 28) {
        let bits3 = u32(clamp(u(29u), 0.0, 16383.0));
        return (bits3 & (1u << u32(id - 28))) != 0u;
    }
    let bits2 = u32(clamp(u(21u), 0.0, 16383.0));
    return (bits2 & (1u << u32(id - 14))) != 0u;
}

// A rectus extraocular muscle: thin tendinous insertion just behind the limbus, a curved belly
// hugging the globe, then a tapering cone toward the orbital apex (annulus of Zinn region).
fn oc_rectus(p: vec3<f32>, dir: vec2<f32>, theta_i: f32, apex: vec2<f32>) -> f32 {
    let d = normalize(dir);
    let r0 = 10.45;
    let a = vec3<f32>(d * (r0 * sin(theta_i)), r0 * cos(theta_i));
    let r1 = 10.95;
    let b = vec3<f32>(d * (r1 * sin(theta_i + 0.20)), r1 * cos(theta_i + 0.20));
    let r2 = 11.55;
    let c = vec3<f32>(d * (r2 * sin(theta_i + 0.56)), r2 * cos(theta_i + 0.56));
    let r3 = 11.92;
    let e = vec3<f32>(d * (r3 * sin(theta_i + 1.02)), r3 * cos(theta_i + 1.02));
    let r4 = 11.38;
    let f = vec3<f32>(d * (r4 * sin(theta_i + 1.56)), r4 * cos(theta_i + 1.56));
    let g = vec3<f32>(apex + d * 2.4, -27.0);
    // Broad tendinous foot buried in the sclera, then a flatter muscle belly wrapping the globe.
    var dm = oc_capsule(p, a, b, 1.05);
    dm = min(dm, oc_capsule(p, b, c, 1.16));
    dm = min(dm, oc_capsule(p, c, e, 1.26));
    dm = min(dm, oc_capsule(p, e, f, 1.32));
    dm = min(dm, oc_capsule(p, f, g, 0.90));
    return dm;
}

// ---------------------------------------------------------------------------
// Scene SDF
// ---------------------------------------------------------------------------

fn oc_map(p: vec3<f32>) -> OcHit {
    var res = OcHit(1.0e5, -1);
    let cut_on = u(10u) > 0.0005;
    let ex = clamp(u(11u), 0.0, 1.0);
    let rp = clamp(u(12u), 0.9, 4.4);
    let acc = clamp(u(13u), 0.0, 1.0);
    let view_mode = i32(u(9u) + 0.5);
    let r = length(p);
    let sclera_vis = oc_vis(0);
    let inner = cut_on || ex > 0.01 || !sclera_vis;

    if (sclera_vis) {
        var d = abs(r - 11.62) - 0.24;
        if (p.z > 7.5) { d = max(d, p.z - 0.873 * r + 0.255); }
        d = oc_cut(d, p);
        if (d < res.d) { res = OcHit(d, 0); }
    }
    if (inner) {
        let cone_ok = p.z < 9.5 || p.z <= 0.873 * r - 0.255;
        if (cone_ok && oc_vis(16)) {
            var d = abs(r - 11.26) - 0.115;
            if (p.z > 7.5) { d = max(d, p.z - 0.873 * r + 0.255); }
            d = oc_cut(d, p);
            if (d < res.d) { res = OcHit(d, 16); }
        }
        if (cone_ok && oc_vis(15)) {
            var d = abs(r - 11.11) - 0.035;
            if (p.z > 7.5) { d = max(d, p.z - 0.873 * r + 0.255); }
            d = oc_cut(d, p);
            if (d < res.d) { res = OcHit(d, 15); }
        }
        if (cone_ok && oc_vis(12)) {
            var d = abs(r - 11.02) - 0.08;
            if (p.z > 7.5) { d = max(d, p.z - 0.873 * r + 0.255); }
            d = oc_cut(d, p);
            if (d < res.d) { res = OcHit(d, 12); }
        }
    }
    if (oc_vis(3)) {
        let rho = length(p.xy);
        let d = length(vec2<f32>(rho - 5.90, p.z - 10.08)) - 0.17;
        if (d < res.d) { res = OcHit(d, 3); }
    }
    if (r > 9.8 && oc_vis(23)) {
        var d = 1.0e5;
        for (var k = 0; k < 4; k = k + 1) {
            let th = 0.75 + f32(k) * 1.62;
            let cs = cos(th);
            let sn = sin(th);
            let a = vec3<f32>(11.58 * cs, 11.58 * sn, 2.6);
            let m = vec3<f32>(11.78 * cs, 11.78 * sn, -0.4);
            let b = vec3<f32>(11.34 * cs, 11.34 * sn, -3.6);
            d = min(d, min(oc_capsule(p, a, m, 0.21), oc_capsule(p, m, b, 0.21)));
        }
        if (d < res.d) { res = OcHit(d, 23); }
    }
    if (oc_vis(22)) {
        var d = min(
            oc_capsule(p, vec3<f32>(-5.6, 3.4, -8.6), vec3<f32>(-3.0, 1.6, -10.0), 0.22),
            oc_capsule(p, vec3<f32>(-5.6, -3.4, -8.6), vec3<f32>(-3.0, -1.6, -10.0), 0.22)
        );
        d = min(d, min(
            oc_capsule(p, vec3<f32>(-6.4, 2.4, -7.0), vec3<f32>(-4.6, 1.0, -9.0), 0.16),
            oc_capsule(p, vec3<f32>(-6.4, -2.4, -7.0), vec3<f32>(-4.6, -1.0, -9.0), 0.16)
        ));
        if (d < res.d) { res = OcHit(d, 22); }
    }
    if (oc_vis(25)) {
        // Right eye: +X temporal (lateral rectus), -X nasal (medial rectus), +Y superior, -Y inferior.
        // Insertions sit progressively closer to the limbus medially (5.5 mm) than laterally (6.9 mm).
        let apex = vec2<f32>(-1.6, 0.2);
        var dm = oc_rectus(p, vec2<f32>(0.0, 1.0), 0.79, apex);
        dm = min(dm, oc_rectus(p, vec2<f32>(0.0, -1.0), 0.85, apex));
        dm = min(dm, oc_rectus(p, vec2<f32>(-1.0, 0.0), 0.71, apex));
        dm = min(dm, oc_rectus(p, vec2<f32>(1.0, 0.0), 0.84, apex));
        // Superior oblique: belly from the apex to the trochlea, then a tendon reflected
        // posterolaterally under the superior rectus to the superotemporal sclera.
        dm = min(dm, oc_capsule(p, vec3<f32>(-7.6, 4.6, -25.0), vec3<f32>(-8.0, 9.4, -10.0), 0.78));
        dm = min(dm, oc_capsule(p, vec3<f32>(-8.0, 9.4, -10.0), vec3<f32>(-6.8, 10.6, 1.6), 0.66));
        dm = min(dm, oc_capsule(p, vec3<f32>(-6.8, 10.6, 1.6), vec3<f32>(-3.6, 11.1, 1.0), 0.42));
        dm = min(dm, oc_capsule(p, vec3<f32>(-3.6, 11.1, 1.0), vec3<f32>(1.8, 11.8, -2.4), 0.40));
        dm = min(dm, oc_capsule(p, vec3<f32>(1.8, 11.8, -2.4), vec3<f32>(6.4, 8.9, -6.8), 0.56));
        // Inferior oblique: from the anteronasal orbital floor posterolaterally beneath the globe.
        dm = min(dm, oc_capsule(p, vec3<f32>(-7.0, -9.0, 2.6), vec3<f32>(-2.0, -11.8, -0.8), 0.62));
        dm = min(dm, oc_capsule(p, vec3<f32>(-2.0, -11.8, -0.8), vec3<f32>(3.8, -10.9, -4.8), 0.70));
        dm = min(dm, oc_capsule(p, vec3<f32>(3.8, -10.9, -4.8), vec3<f32>(8.8, -5.9, -8.6), 0.72));
        if (dm < res.d) { res = OcHit(dm, 25); }
    }
    if (oc_vis(8)) {
        let q = p - vec3<f32>(0.0, 0.0, ex * 2.2);
        let qr = length(q.xy);
        let ang = atan2(q.y, q.x);
        let sec = length(vec2<f32>((qr - 5.42) / 0.50, (q.z - 8.15) / 0.66));
        var d = (sec - 1.0) * 0.46 - 0.025 * sin(ang * 72.0);
        d = oc_cut(d, p);
        if (d < res.d) { res = OcHit(d, 8); }
    }
    if (oc_vis(9)) {
        let q = p - vec3<f32>(0.0, 0.0, ex * 3.2);
        let qr = length(q.xy);
        let ang = atan2(q.y, q.x);
        let sp = oc_seg2(vec2<f32>(qr, q.z), vec2<f32>(5.38, 8.10), vec2<f32>(4.68, 6.35));
        var d = sp - (0.035 + 0.022 * abs(sin(ang * 36.0)));
        d = oc_cut(d, p);
        if (d < res.d) { res = OcHit(d, 9); }
    }
    if (oc_vis(7)) {
        let q = p - vec3<f32>(0.0, 0.0, ex * 4.6);
        let d0 = oc_ellipsoid(q - vec3<f32>(0.0, 0.0, 6.45), vec3<f32>(4.65, 4.65, 1.82 + 0.22 * acc));
        let d = oc_cut(d0, p);
        if (d < res.d) { res = OcHit(d, 7); }
    }
    if (oc_vis(5)) {
        let q = p - vec3<f32>(0.0, 0.0, ex * 8.5);
        let qr = length(q.xy);
        let zp = 9.05 + 0.055 * qr;
        let d0 = max(abs(q.z - zp) - 0.13, max(rp - qr, qr - 5.74));
        let d = oc_cut(d0, p);
        if (d < res.d) { res = OcHit(d, 5); }
    }
    if (oc_vis(18)) {
        let d = oc_capsule(p, vec3<f32>(-3.95, 0.25, -10.1), vec3<f32>(-4.75, 0.45, -27.0), 1.62);
        if (d < res.d) { res = OcHit(d, 18); }
    }
    if (oc_vis(28)) {
        // Short ciliary nerves: ciliary ganglion near the orbital apex + fine branches that
        // travel forward around the optic nerve and pierce the posterior sclera.
        var dn = length(p - vec3<f32>(-6.8, 0.35, -22.8)) - 0.62;
        dn = min(dn, oc_capsule(p, vec3<f32>(-6.8, 0.62, -22.3), vec3<f32>(-5.4, 1.9, -16.5), 0.17));
        dn = min(dn, oc_capsule(p, vec3<f32>(-5.4, 1.9, -16.5), vec3<f32>(-4.4, 1.5, -10.6), 0.15));
        dn = min(dn, oc_capsule(p, vec3<f32>(-6.8, 0.12, -22.3), vec3<f32>(-6.2, -1.1, -16.8), 0.16));
        dn = min(dn, oc_capsule(p, vec3<f32>(-6.2, -1.1, -16.8), vec3<f32>(-4.8, -1.2, -10.5), 0.14));
        dn = min(dn, oc_capsule(p, vec3<f32>(-6.9, -0.2, -22.3), vec3<f32>(-8.2, 0.6, -17.0), 0.14));
        dn = min(dn, oc_capsule(p, vec3<f32>(-8.2, 0.6, -17.0), vec3<f32>(-5.8, 0.2, -10.7), 0.13));
        if (dn < res.d) { res = OcHit(dn, 28); }
    }
    if (view_mode == 2) {
        if (oc_vis(26)) {
            var d = oc_capsule(p, vec3<f32>(-4.75, 0.45, -27.0), vec3<f32>(-0.6, 0.45, -39.5), 1.25);
            d = min(d, oc_capsule(p, vec3<f32>(-4.75, 0.45, -27.0), vec3<f32>(-4.2, 0.2, -39.0), 1.05));
            d = min(d, oc_capsule(p, vec3<f32>(-0.6, 0.45, -39.5), vec3<f32>(8.2, -1.0, -54.0), 1.10));
            d = min(d, oc_capsule(p, vec3<f32>(-4.2, 0.2, -39.0), vec3<f32>(-8.2, -1.0, -54.0), 1.10));
            d = min(d, length(p - vec3<f32>(8.2, -1.0, -54.0)) - 2.25);
            d = min(d, length(p - vec3<f32>(-8.2, -1.0, -54.0)) - 2.25);
            d = min(d, oc_capsule(p, vec3<f32>(8.2, -1.0, -54.0), vec3<f32>(11.0, 1.4, -63.5), 1.35));
            d = min(d, oc_capsule(p, vec3<f32>(11.0, 1.4, -63.5), vec3<f32>(8.6, 1.2, -68.5), 1.45));
            d = min(d, oc_capsule(p, vec3<f32>(-8.2, -1.0, -54.0), vec3<f32>(-11.0, 1.4, -63.5), 1.35));
            d = min(d, oc_capsule(p, vec3<f32>(-11.0, 1.4, -63.5), vec3<f32>(-8.6, 1.2, -68.5), 1.45));
            if (d < res.d) { res = OcHit(d, 26); }
        }
        if (oc_vis(27)) {
            let dl = oc_ellipsoid(p - vec3<f32>(8.2, 1.6, -70.0), vec3<f32>(7.4, 5.2, 3.0));
            let dr = oc_ellipsoid(p - vec3<f32>(-8.2, 1.6, -70.0), vec3<f32>(7.4, 5.2, 3.0));
            let d = min(dl, dr);
            if (d < res.d) { res = OcHit(d, 27); }
        }
    }
    return res;
}

// ---------------------------------------------------------------------------
// Studio environment, retinal vessels and retina colour
// ---------------------------------------------------------------------------

// Rectangular studio softbox reflection (angular box in the tangent plane of `ldir`). Gives the
// wet cornea and limbus a photo-like window reflection instead of only round blobs.
fn oc_box_light(d: vec3<f32>, ldir: vec3<f32>, hw: f32, hh: f32, soft: f32) -> f32 {
    let f = normalize(ldir);
    let upv = select(vec3<f32>(0.0, 1.0, 0.0), vec3<f32>(1.0, 0.0, 0.0), abs(f.y) > 0.92);
    let r = normalize(cross(f, upv));
    let u = cross(r, f);
    let v = normalize(d);
    let facing = dot(v, f);
    let denom = max(abs(facing), 0.001);
    let x = abs(dot(v, r) / denom);
    let y = abs(dot(v, u) / denom);
    let mx = 1.0 - smoothstep(hw - soft, hw + soft, x);
    let my = 1.0 - smoothstep(hh - soft, hh + soft, y);
    return mx * my * smoothstep(0.0, 0.2, facing);
}

fn oc_studio_env(d: vec3<f32>) -> vec3<f32> {
    let yy = clamp(d.y * 0.5 + 0.5, 0.0, 1.0);
    var c = mix(vec3<f32>(0.010, 0.014, 0.022), vec3<f32>(0.040, 0.052, 0.072), smoothstep(0.0, 1.0, yy));
    let key_dir = normalize(vec3<f32>(-0.46, 0.64, 0.62));
    let k = dot(d, key_dir);
    c += vec3<f32>(1.0, 0.93, 0.84) * smoothstep(0.86, 0.985, k) * 2.2;
    c += vec3<f32>(1.0, 0.86, 0.70) * pow(clamp(k, 0.0, 1.0), 42.0) * 1.0;
    // Large key softbox (upper-left window) + narrow cool rim strip (right window).
    c += vec3<f32>(1.0, 0.97, 0.92) * oc_box_light(d, key_dir, 0.32, 0.17, 0.055) * 4.6;
    let win2 = normalize(vec3<f32>(0.70, 0.32, 0.60));
    c += vec3<f32>(0.74, 0.88, 1.0) * oc_box_light(d, win2, 0.085, 0.30, 0.04) * 2.6;
    let s = dot(d, win2);
    c += vec3<f32>(0.35, 0.58, 0.85) * smoothstep(0.90, 0.992, s) * 0.7;
    let r = dot(d, normalize(vec3<f32>(0.20, 0.15, -0.96)));
    c += vec3<f32>(0.95, 0.45, 0.22) * pow(clamp(r, 0.0, 1.0), 22.0) * 0.45;
    return c;
}

fn oc_vessels(q: vec2<f32>) -> vec3<f32> {
    let dv = q;
    let r = length(dv);
    let a = atan2(dv.y, dv.x);
    var art = 0.0;
    var vein = 0.0;
    let aa = abs(a);
    let sg = select(-1.0, 1.0, a >= 0.0);
    if (aa > 0.20 && aa < 3.02) {
        let fs = clamp((3.02 - aa) / 2.80, 0.0, 1.0);
        let base = mix(4.15, 6.55, smoothstep(0.0, 1.0, fs));
        let wig = 0.15 * sin(aa * 9.0 + sg * 1.3) + 0.06 * sin(aa * 23.0 + sg * 0.4);
        let ra = base + wig + 0.035 * sin(a * 6.0);
        let rv = ra + 0.23 + 0.05 * sin(aa * 5.0);
        let gate_a = smoothstep(0.0, 0.18, fs) * smoothstep(0.0, 0.18, 1.0 - fs);
        let da = abs(r - ra) * gate_a;
        let dv2 = abs(r - rv) * gate_a;
        art = max(art, smoothstep(0.040, 0.014, da));
        vein = max(vein, smoothstep(0.060, 0.021, dv2));
        let br = abs(r - (ra + 0.55 + (fs - 0.35) * 0.85));
        let branch = smoothstep(0.030, 0.008, br) * smoothstep(0.35, 0.55, fs) * smoothstep(0.85, 0.62, fs);
        art = max(art, branch * 0.75);
        let br2 = abs(r - (ra - 0.42 - (fs - 0.30) * 0.7));
        let branch2 = smoothstep(0.026, 0.007, br2) * smoothstep(0.42, 0.58, fs) * smoothstep(0.78, 0.60, fs);
        vein = max(vein, branch2 * 0.65);
    }
    let disc = vec2<f32>(-4.10, 0.20);
    let d1 = oc_seg2(q, disc, vec2<f32>(-7.6, 4.0));
    let d2 = oc_seg2(q, disc, vec2<f32>(-7.4, -4.2));
    let d3 = oc_seg2(q, disc, vec2<f32>(-8.8, 1.1));
    let d4 = oc_seg2(q, disc, vec2<f32>(-8.2, -1.7));
    art = max(art, smoothstep(0.048, 0.018, min(d1, d3) + 0.04 * sin(q.y * 4.0)));
    vein = max(vein, smoothstep(0.072, 0.027, min(d2, d4) + 0.04 * cos(q.x * 4.0)));
    let dd = q - disc;
    let dr = length(dd);
    let da2 = atan2(dd.y, dd.x);
    let fine = smoothstep(0.024, 0.007, abs(sin(da2 * 7.0)) * dr) * smoothstep(0.55, 1.1, dr) * smoothstep(4.6, 2.8, dr);
    vein = max(vein, fine * 0.5);
    let fovea_clear = smoothstep(0.75, 1.45, r);
    return vec3<f32>(clamp(art * fovea_clear, 0.0, 1.0), clamp(vein * fovea_clear, 0.0, 1.0), 0.0);
}

fn oc_retina_color(q: vec2<f32>, time: f32, scen: i32, tenv: f32) -> vec3<f32> {
    let vr = oc_vessels(q);
    let v = vec3<f32>(
        select(0.0, vr.x, oc_vis(19)),
        select(0.0, vr.y, oc_vis(20)),
        0.0
    );
    let retina_vis = oc_vis(12);
    let mac_vis = oc_vis(13);
    let fovea_vis = oc_vis(14);
    let disc_vis = oc_vis(17);
    let fovd = length(q);
    let disc = length(q - vec2<f32>(-4.10, 0.20));
    let th = atan2(q.y, q.x);
    var base = mix(vec3<f32>(0.47, 0.165, 0.068), vec3<f32>(0.30, 0.095, 0.040), smoothstep(1.6, 7.2, fovd));
    let mottle = 0.5 + 0.5 * sin(q.x * 2.7 + sin(q.y * 2.1) * 1.7) * sin(q.y * 2.9 + sin(q.x * 1.8) * 1.5);
    base *= 0.88 + 0.20 * mottle;
    let bands = abs(sin(th * 11.0 + sin(fovd * 1.5) * 0.9 + 0.6 * sin(th * 4.0)));
    base *= 1.0 - 0.085 * smoothstep(3.0, 7.0, fovd) * smoothstep(0.55, 0.95, bands);
    let mac = (1.0 - smoothstep(2.1, 3.35, fovd)) * select(0.0, 1.0, mac_vis);
    base = mix(base, vec3<f32>(0.26, 0.078, 0.040), mac * 0.50);
    let fov = (1.0 - smoothstep(0.42, 0.86, fovd)) * select(0.0, 1.0, fovea_vis);
    base = mix(base, vec3<f32>(0.115, 0.030, 0.018), fov * 0.92);
    base += vec3<f32>(1.0, 0.62, 0.36) * exp(-pow(fovd / 0.13, 2.0)) * 0.35;
    base = mix(base, vec3<f32>(0.76, 0.13, 0.075), v.x * 0.86);
    base = mix(base, vec3<f32>(0.22, 0.075, 0.11), v.y * 0.82);
    base += vec3<f32>(0.46, 0.22, 0.11) * pow(v.x, 4.0) * 0.30;
    if (!retina_vis) { base = vec3<f32>(0.008, 0.010, 0.014); }
    let disc_mask = (1.0 - smoothstep(0.74, 0.90, disc)) * select(0.0, 1.0, disc_vis);
    let dq = q - vec2<f32>(-4.10, 0.20);
    let dl = length(dq);
    let dang = atan2(dq.y, dq.x);
    let cup = 1.0 - smoothstep(0.22, 0.46, dl);
    var disc_col = mix(vec3<f32>(0.86, 0.53, 0.29), vec3<f32>(0.70, 0.33, 0.155), smoothstep(0.28, 0.88, dl));
    disc_col = mix(disc_col, vec3<f32>(0.95, 0.77, 0.49), cup * 0.52);
    disc_col *= 0.94 + 0.08 * sin(dang * 6.0 + dl * 5.0 + 0.5);
    let rad_v = smoothstep(0.065, 0.020, abs(sin(dang * 4.0 + 0.3)) * max(dl - 0.28, 0.0)) * smoothstep(0.30, 0.55, dl);
    disc_col = mix(disc_col, vec3<f32>(0.78, 0.10, 0.055), rad_v * 0.85 * (1.0 - smoothstep(0.75, 0.95, dl)));
    base = mix(base, disc_col, disc_mask);
    base *= 1.0 - 0.32 * smoothstep(0.06, 0.28, abs(disc - 0.82)) * disc_mask;

    if (retina_vis && scen >= 0) {
        if (scen == 1) {
            // Illustrative baseline "dead pixel" spots in the right eye fundus, gated by model year.
            let yr = u(24u);
            if (u(25u) < 0.5) {
                var spots = 0.0;
                if (yr >= 2014.3) { let t = length(q - vec2<f32>(-1.93, -1.19)) / 0.52; spots += 1.0 - smoothstep(0.35, 1.0, t); }
                if (yr >= 2016.4) { let t = length(q - vec2<f32>(-0.98, 0.80)) / 0.40; spots += 1.0 - smoothstep(0.35, 1.0, t); }
                if (yr >= 2025.45) { let t = length(q - vec2<f32>(1.25, 1.42)) / 0.86; spots += 1.0 - smoothstep(0.35, 1.0, t); }
                if (yr >= 2025.92) { let t = length(q - vec2<f32>(-2.61, 2.02)) / 0.76; spots += 1.0 - smoothstep(0.35, 1.0, t); }
                let sm = clamp(spots, 0.0, 1.0);
                base = mix(base, vec3<f32>(0.075, 0.030, 0.022), sm * 0.86);
                base += vec3<f32>(0.45, 0.30, 0.16) * sm * (1.0 - sm) * 0.35;
            }
        } else if (scen == 5) {
            let p1 = exp(-pow(length(q - vec2<f32>(2.0, -1.6)) / 2.3, 2.0));
            let p2 = exp(-pow(length(q - vec2<f32>(-2.4, 2.4)) / 1.7, 2.0));
            let lesion = clamp(p1 + p2 + 0.25 * sin(q.x * 5.0 + time * 0.7) * sin(q.y * 4.3), 0.0, 1.0);
            base = mix(base, vec3<f32>(0.82, 0.76, 0.66), smoothstep(0.35, 0.85, lesion) * 0.8);
            let dots = smoothstep(0.86, 0.97, 0.5 + 0.5 * sin(q.x * 13.0 + time * 1.7) * sin(q.y * 11.0 - time * 1.3));
            base += vec3<f32>(0.55, 0.30, 0.85) * dots * (0.5 + 0.5 * tenv);
        } else if (scen == 8) {
            let veil = 0.5 + 0.5 * sin(q.x * 2.6 + time * 0.4) * sin(q.y * 3.0 - time * 0.3);
            base = mix(base, vec3<f32>(0.55, 0.48, 0.38), smoothstep(0.35, 0.95, veil) * 0.72);
            let dots = smoothstep(0.80, 0.95, 0.5 + 0.5 * sin(q.x * 17.0 + q.y * 3.0 + time * 2.0) * sin(q.y * 15.0 - time * 1.4));
            base = mix(base, vec3<f32>(1.0, 0.56, 0.36), dots * 0.8);
        } else if (scen == 6) {
            let speck = smoothstep(0.62, 0.9, 0.5 + 0.5 * sin(q.x * 4.4 + 1.7) * sin(q.y * 4.1 - 0.6));
            base = mix(base, vec3<f32>(0.06, 0.04, 0.03), speck * 0.75);
            base += vec3<f32>(1.0, 0.86, 0.58) * pow(max(0.0, sin(time * 3.0 + q.x * 2.0 + q.y * 3.0)), 12.0) * 0.5 * tenv;
        } else if (scen == 7) {
            let central = exp(-pow(length(q) / 3.6, 2.0));
            base = mix(base, vec3<f32>(0.22, 0.20, 0.16), central * (0.35 + 0.45 * tenv));
        } else if (scen == 2) {
            let rr = length(q - vec2<f32>(-2.2, -0.9));
            let lesion = smoothstep(3.6, 1.2, rr);
            base = mix(base, vec3<f32>(0.78, 0.72, 0.62), lesion * (0.35 + 0.55 * tenv));
            let rm = exp(-pow((rr - 3.7) / 0.6, 2.0));
            base += vec3<f32>(1.0, 0.84, 0.45) * rm * tenv * 0.85;
        } else if (scen == 4) {
            let cuff = pow(max(v.x, v.y), 1.5);
            base = mix(base, vec3<f32>(0.35, 0.82, 0.82), cuff * (0.35 + 0.3 * sin(time * 2.0 + q.x * 3.0)));
        }
    }
    return base;
}

// ---------------------------------------------------------------------------
// Shading
// ---------------------------------------------------------------------------

fn oc_light(albedo: vec3<f32>, n: vec3<f32>, v: vec3<f32>, spec: f32, shin: f32) -> vec3<f32> {
    let lk = normalize(vec3<f32>(-0.46, 0.64, 0.62));
    let lf = normalize(vec3<f32>(0.62, 0.22, 0.55));
    let lr = normalize(vec3<f32>(0.15, 0.25, -0.95));
    let ao = mix(0.72, 1.0, smoothstep(-0.65, 0.55, n.y));
    let ndl = max(dot(n, lk), 0.0);
    let fill = max(dot(n, lf), 0.0);
    let rim = pow(max(dot(n, lr), 0.0), 2.0) * max(0.0, 1.0 - abs(n.z));
    var col = albedo * (vec3<f32>(0.16, 0.19, 0.24) * ao + vec3<f32>(1.20, 1.08, 0.94) * ndl + vec3<f32>(0.22, 0.32, 0.46) * fill);
    col += vec3<f32>(0.95, 0.52, 0.28) * rim * (0.25 + 0.20 * ao);
    let hk = normalize(lk + v);
    let hf = normalize(lf + v);
    let sp = pow(max(dot(n, hk), 0.0), shin) + 0.35 * pow(max(dot(n, hf), 0.0), shin * 0.7);
    col += vec3<f32>(1.0, 0.93, 0.84) * sp * spec;
    let fres = pow(1.0 - clamp(dot(n, v), 0.0, 1.0), 4.0);
    col += oc_studio_env(reflect(-v, n)) * fres * (0.35 + 0.65 * spec);
    return col;
}

// Procedural conjunctival / episcleral microvasculature on the anterior sclera.
// Returns (fine arterial branches, larger episcleral veins). It is a stylised vessel network, not
// a patient-specific angiography map.
fn oc_sclera_vessels(p: vec3<f32>) -> vec2<f32> {
    let z = p.z;
    let front = smoothstep(9.90, 8.35, z) * smoothstep(-0.8, 1.4, z);
    if (front <= 0.001) { return vec2<f32>(0.0, 0.0); }
    let a = atan2(p.y, p.x);
    // Low-frequency swirl bends the radial ridges so they read as branching vessels rather than spokes.
    let w1 = sin(a * 4.0 + z * 0.55) * 0.8 + sin(a * 9.0 - z * 0.35) * 0.35;
    let r1 = sin(a * 19.0 + w1 * 2.3 + z * 1.15 + 1.1 * sin(z * 1.7 + a * 5.0));
    let r2 = sin(a * 31.0 - w1 * 1.8 + z * 1.9 + 1.7 * sin(a * 8.0 + z * 0.7));
    let r3 = sin(a * 53.0 + 2.0 * sin(a * 13.0 - z * 1.3) + z * 2.8);
    let seg1 = smoothstep(0.22, 0.74, 0.5 + 0.5 * sin(a * 3.0 + z * 0.8 + 0.7));
    let seg2 = smoothstep(0.30, 0.80, 0.5 + 0.5 * sin(a * 5.0 - z * 0.9 + 1.9));
    let fine = smoothstep(0.958, 0.994, r1) * seg1 * (0.55 + 0.45 * sin(a * 7.0 + z * 1.2))
             + 0.62 * smoothstep(0.966, 0.997, r2) * seg2
             + 0.28 * smoothstep(0.980, 0.998, r3);
    let v1 = sin(a * 12.0 + 1.4 * sin(a * 4.0 + z * 0.7) + z * 0.55);
    let v2 = sin(a * 6.0 - z * 0.45 + 1.1 * sin(a * 3.0));
    let vein = smoothstep(0.952, 0.992, v1) * smoothstep(0.15, 0.72, 0.5 + 0.5 * v2);
    return vec2<f32>(clamp(fine * front, 0.0, 1.0), clamp(vein * front, 0.0, 1.0));
}

fn oc_sel_accent(id: i32, n: vec3<f32>, v: vec3<f32>, col: vec3<f32>) -> vec3<f32> {
    let sel = i32(u(15u));
    let hov = i32(u(16u));
    let ndv = clamp(dot(n, v), 0.0, 1.0);
    if (id == sel) {
        let rim = pow(1.0 - ndv, 2.4);
        return col * 1.10 + vec3<f32>(0.18, 0.72, 0.68) * (0.18 + 0.95 * rim);
    }
    if (id == hov) {
        let rim = pow(1.0 - ndv, 2.4);
        return col + vec3<f32>(0.95, 0.62, 0.25) * (0.10 + 0.55 * rim);
    }
    return col;
}

fn oc_classify(id: i32, p: vec3<f32>) -> i32 {
    if (id == 12 && p.z < -7.5) {
        let fp = length(p.xy);
        if (fp < 0.92) {
            if (oc_vis(14)) { return 14; }
            if (oc_vis(13)) { return 13; }
        } else if (fp < 2.75) {
            if (oc_vis(13)) { return 13; }
        }
    }
    return id;
}

fn oc_shade(id: i32, p: vec3<f32>, n: vec3<f32>, v: vec3<f32>, ro: vec3<f32>, rd: vec3<f32>) -> vec3<f32> {
    let time = u(1u);
    let view_mode = i32(u(9u) + 0.5);
    let ex = clamp(u(11u), 0.0, 1.0);
    let rp = clamp(u(12u), 0.9, 4.4);
    let scen = i32(u(23u) + 0.5);
    let tenv = clamp(u(26u), 0.0, 1.0);
    let flow = clamp(u(14u), 0.0, 1.0);
    var col = vec3<f32>(0.5, 0.5, 0.5);
    var spec = 0.55;
    var shin = 42.0;

    if (id == 0) {
        // Sclera: slightly translucent warm white with subtle mottling, a blue-grey limbal
        // transition and a procedural conjunctival/episcleral vessel network.
        let rho = length(p.xy);
        let mott = 0.5 + 0.5 * sin(p.x * 1.7 + sin(p.y * 1.3 + p.z * 0.4) * 1.4) * cos(p.y * 2.2 + p.z * 0.6);
        var col = mix(vec3<f32>(0.76, 0.705, 0.64), vec3<f32>(0.885, 0.835, 0.78), 0.50 + 0.28 * mott);
        let limb_zone = smoothstep(5.2, 8.8, p.z) * smoothstep(3.6, 6.1, rho);
        col = mix(col, vec3<f32>(0.60, 0.56, 0.51), limb_zone * 0.22);
        let limbus_flush = smoothstep(7.0, 9.3, p.z) * smoothstep(4.3, 5.9, rho) * (0.45 + 0.45 * mott);
        col = mix(col, vec3<f32>(0.70, 0.51, 0.47), limbus_flush * 0.26);
        let limbal_dark = smoothstep(8.4, 10.0, p.z) * smoothstep(4.4, 6.0, rho);
        col = mix(col, vec3<f32>(0.30, 0.31, 0.32), limbal_dark * 0.62);
        let ve = oc_sclera_vessels(p);
        if (oc_vis(24)) {
            let pulse = 0.74 + 0.26 * sin(time * 1.4 + p.x * 0.7 + p.y * 0.5);
            col = mix(col, vec3<f32>(0.68, 0.19, 0.16), ve.x * (0.46 + 0.18 * pulse));
            col = mix(col, vec3<f32>(0.42, 0.13, 0.17), ve.y * 0.56 * pulse);
        }
        var lit = oc_light(col, n, v, 0.42, 64.0);
        // Warm subsurface-like wrap makes the sclera read as living tissue instead of painted plastic.
        let kwrap = dot(n, normalize(vec3<f32>(-0.46, 0.64, 0.62))) * 0.5 + 0.5;
        lit += col * vec3<f32>(0.30, 0.13, 0.085) * pow(clamp(kwrap, 0.0, 1.0), 2.2) * 0.24;
        lit *= 1.0 - 0.34 * limbal_dark;
        let limbal_gloss = smoothstep(8.8, 9.95, p.z) * smoothstep(4.7, 6.0, rho);
        lit += oc_studio_env(reflect(-v, n)) * limbal_gloss * 0.035;
        let hov = i32(u(16u));
        let sel = i32(u(15u));
        let vmask = max(ve.x, ve.y);
        if ((hov == 24 || sel == 24) && vmask > 0.15) {
            let ac = select(vec3<f32>(0.95, 0.62, 0.25), vec3<f32>(0.18, 0.72, 0.68), sel == 24);
            lit += ac * vmask * 0.95;
        }
        if (sel == 4 || sel == 10 || sel == 11) {
            let edge = smoothstep(8.9, 10.0, p.z);
            lit += vec3<f32>(0.10, 0.62, 0.74) * edge * 0.22;
        }
        return lit;
    }
    if (id == 16) {
        let q = p.xy;
        let vs = 0.5 + 0.5 * sin(q.x * 3.8 + sin(q.y * 2.7) * 1.8) * cos(q.y * 3.6 + sin(q.x * 2.2));
        col = mix(vec3<f32>(0.20, 0.035, 0.03), vec3<f32>(0.42, 0.08, 0.055), vs);
        return oc_sel_accent(id, n, v, oc_light(col, n, v, 0.25, 18.0));
    }
    if (id == 15) {
        col = vec3<f32>(0.10, 0.045, 0.03) * (0.8 + 0.3 * sin(p.x * 9.0 + p.y * 8.0));
        return oc_sel_accent(id, n, v, oc_light(col, n, v, 0.2, 20.0));
    }
    if (id == 12 || id == 13 || id == 14) {
        let rq = vec2<f32>(p.x, p.y);
        var rc = oc_retina_color(rq, time, scen, tenv);
        if (id == 14) { rc = mix(rc, vec3<f32>(0.10, 0.025, 0.015), 0.35); }
        if (id == 13) { rc = mix(rc, vec3<f32>(0.34, 0.12, 0.05), 0.18); }
        let ndv = clamp(dot(n, v), 0.0, 1.0);
        let sheen = pow(1.0 - ndv, 3.0) * 0.35;
        var lit = rc * (0.82 + 0.28 * ndv) + oc_studio_env(reflect(-v, n)) * sheen * 0.25;
        if (view_mode != 1) {
            let lk = normalize(vec3<f32>(-0.46, 0.64, 0.62));
            lit += rc * max(dot(n, lk), 0.0) * 0.35;
        }
        let hv = oc_vessels(rq);
        let vs = i32(u(15u));
        let vh = i32(u(16u));
        if (vs == 19 || vh == 19) { lit += select(vec3<f32>(0.95, 0.62, 0.25), vec3<f32>(0.18, 0.72, 0.68), vs == 19) * hv.x * 0.75; }
        if (vs == 20 || vh == 20) { lit += select(vec3<f32>(0.95, 0.62, 0.25), vec3<f32>(0.18, 0.72, 0.68), vs == 20) * hv.y * 0.75; }
        return oc_sel_accent(id, n, v, lit);
    }
    if (id == 3) {
        // Corneoscleral limbus: a translucent grey-brown transition ring rather than a bright torus.
        let ang = atan2(p.y, p.x);
        let grain = 0.5 + 0.5 * sin(ang * 24.0 + 0.8 * sin(ang * 5.0));
        let col = mix(vec3<f32>(0.235, 0.195, 0.18), vec3<f32>(0.34, 0.285, 0.255), grain * 0.60);
        let soft = 0.78 + 0.22 * clamp(dot(n, normalize(vec3<f32>(-0.46, 0.64, 0.62))), 0.0, 1.0);
        return oc_sel_accent(id, n, v, col * soft);
    }
    if (id == 5) {
        // Iris: hazel-brown stroma with a scalloped collarette, radial fibres, crypts and a dark
        // pupillary ruff / limbal ring. The aperture radius rp responds to the light slider.
        let q = p - vec3<f32>(0.0, 0.0, ex * 8.5);
        let rho = length(q.xy);
        let ang = atan2(q.y, q.x);
        let uu = clamp((rho - rp) / max(5.70 - rp, 0.2), 0.0, 1.0);
        let coll_r = 0.35 + 0.045 * sin(ang * 7.0 + 1.2 * sin(ang * 3.0 + 0.4)) + 0.022 * sin(ang * 17.0 - 0.8);
        let coll = exp(-pow((uu - coll_r) / 0.07, 2.0));
        let crypt_a = smoothstep(0.58, 0.92, 0.5 + 0.5 * sin(ang * 8.0 + 1.6 * sin(ang * 4.0 + uu * 4.5) + 0.9) * cos(ang * 3.0 - uu * 2.0));
        let crypt_band = smoothstep(0.20, 0.42, uu) * (1.0 - smoothstep(0.62, 0.86, uu));
        let crypt = crypt_a * crypt_band;
        let furrow = smoothstep(0.70, 0.98, 0.5 + 0.5 * sin(ang * 26.0 + 2.2 * sin(ang * 7.0 + uu * 5.0)))
            * smoothstep(0.50, 0.82, uu) * (1.0 - smoothstep(0.90, 0.99, uu));
        let warp = 1.9 * sin(ang * 9.0 + 0.8 * sin(uu * 3.0 + 0.7)) + 1.2 * sin(ang * 5.0 - 0.5 * sin(uu * 2.4));
        let fib1 = sin(ang * 57.0 + warp + 1.4 * sin(ang * 13.0 - uu * 2.2));
        let fib2 = sin(ang * 34.0 - warp * 0.8 - 1.1 * sin(ang * 7.0 + uu * 1.8));
        let fibmod = 0.50 + 0.50 * sin(ang * 5.0 + 0.9 * sin(uu * 4.5));
        let f1 = 0.5 + 0.5 * fib1;
        let f2 = 0.5 + 0.5 * fib2;
        let pup_zone = 1.0 - smoothstep(coll_r - 0.06, coll_r + 0.05, uu);
        var ic = mix(vec3<f32>(0.36, 0.225, 0.105), vec3<f32>(0.205, 0.105, 0.048), pup_zone);
        ic = mix(ic, vec3<f32>(0.50, 0.315, 0.145), 0.35 * (0.45 + 0.55 * f2) * (1.0 - pup_zone));
        ic = mix(ic, vec3<f32>(0.64, 0.435, 0.205), coll * (0.52 + 0.26 * f2));
        ic += vec3<f32>(0.14, 0.095, 0.045) * (f1 - 0.5) * fibmod * (0.45 + 0.55 * smoothstep(0.12, 0.65, uu));
        ic -= vec3<f32>(0.055, 0.035, 0.018) * f2 * (1.0 - pup_zone) * 0.7;
        let pigment = smoothstep(0.70, 0.95, 0.5 + 0.5 * sin(ang * 13.0 + 2.0 * sin(ang * 5.0 + uu * 6.0)) * sin(uu * 9.0 + ang * 3.0));
        ic = mix(ic, vec3<f32>(0.58, 0.36, 0.14), pigment * 0.22 * (1.0 - smoothstep(0.64, 0.90, uu)));
        ic = mix(ic, vec3<f32>(0.055, 0.028, 0.018), crypt * 0.74);
        ic = mix(ic, vec3<f32>(0.075, 0.042, 0.025), furrow * 0.46);
        ic += vec3<f32>(0.16, 0.11, 0.05) * exp(-pow((uu - (coll_r + 0.035)) / 0.032, 2.0)) * 0.42;
        ic *= 1.0 - 0.32 * smoothstep(0.62, 0.94, uu) * (0.45 + 0.55 * crypt_a);
        ic = mix(ic, vec3<f32>(0.085, 0.075, 0.070), smoothstep(0.88, 1.0, uu) * 0.78);
        let ruff = 1.0 - smoothstep(0.0, 0.085, uu);
        ic = mix(ic, vec3<f32>(0.035, 0.018, 0.012), ruff * 0.82);
        let ndv = clamp(dot(n, v), 0.0, 1.0);
        let depth_shadow = 1.0 - 0.28 * smoothstep(0.74, 1.0, uu);
        var lit = ic * depth_shadow * (0.72 + 0.34 * ndv);
        lit += ic * 0.38 * max(dot(n, normalize(vec3<f32>(-0.46, 0.64, 0.62))), 0.0);
        lit += oc_studio_env(reflect(-v, n)) * pow(1.0 - ndv, 4.0) * 0.06;
        let sel = i32(u(15u));
        let hov = i32(u(16u));
        if (sel == 6 || hov == 6) {
            let rim = exp(-pow((rho - rp) / 0.22, 2.0));
            lit += vec3<f32>(0.95, 0.62, 0.25) * rim * 0.8;
        }
        return oc_sel_accent(id, n, v, lit);
    }
    if (id == 7) {
        let q = p - vec3<f32>(0.0, 0.0, ex * 4.6);
        let lam = 0.5 + 0.5 * sin(length(q * vec3<f32>(1.0, 1.0, 2.6)) * 13.0 + atan2(q.y, q.x) * 3.0);
        let base = mix(vec3<f32>(0.67, 0.62, 0.53), vec3<f32>(0.88, 0.84, 0.76), 0.35 + 0.45 * lam);
        let ndv = clamp(dot(n, v), 0.0, 1.0);
        var lc = base * (0.26 + 0.38 * ndv + 0.22 * pow(ndv, 3.0)) + oc_studio_env(reflect(-v, n)) * (0.04 + 0.22 * pow(1.0 - ndv, 3.0));
        let lk = normalize(vec3<f32>(-0.46, 0.64, 0.62));
        lc += base * max(dot(n, lk), 0.0) * 0.24;
        let cut_on = (u(10u) > 0.001) && (p.x > -0.6 && p.y > -0.6 && p.z > oc_cut_z());
        if (!cut_on && ex < 0.35) {
            let plane_z = 9.05 + 8.5 * ex + 0.055 * length(p.xy);
            if (abs(rd.z) > 0.05 && oc_vis(5)) {
                let tip = (plane_z - ro.z) / rd.z;
                if (tip > 0.0) {
                    let ip = ro.xy + rd.xy * tip;
                    let rho_i = length(ip);
                    let hole = 1.0 - smoothstep(rp - 0.10, rp + 0.10, rho_i);
                    lc = mix(lc, vec3<f32>(0.005, 0.004, 0.005) + base * 0.02 * pow(ndv, 24.0), hole * 0.975);
                }
            }
        }
        let sel = i32(u(15u));
        if (sel == 6) { lc += vec3<f32>(0.95, 0.62, 0.25) * pow(1.0 - ndv, 3.0) * 0.3; }
        return oc_sel_accent(id, n, v, lc);
    }
    if (id == 8) {
        let ang = atan2(p.y, p.x);
        col = mix(vec3<f32>(0.36, 0.12, 0.075), vec3<f32>(0.62, 0.25, 0.16), 0.5 + 0.5 * sin(ang * 72.0));
        return oc_sel_accent(id, n, v, oc_light(col, n, v, 0.35, 26.0));
    }
    if (id == 9) {
        col = vec3<f32>(0.82, 0.84, 0.88);
        return oc_sel_accent(id, n, v, oc_light(col, n, v, 0.5, 40.0));
    }
    if (id == 18) {
        let stri = 0.5 + 0.5 * sin(p.z * 5.5 + p.x * 8.0);
        col = mix(vec3<f32>(0.78, 0.66, 0.52), vec3<f32>(0.90, 0.82, 0.70), stri * 0.45);
        var lit = oc_light(col, n, v, 0.45, 34.0);
        let hov = i32(u(16u));
        let sel = i32(u(15u));
        if (sel == 21 || hov == 21) {
            let edge_f = exp(-pow((p.x + 4.3 + (p.z + 10.0) * 0.04) / 0.34, 2.0));
            lit = mix(lit, vec3<f32>(0.80, 0.10, 0.06), edge_f * 0.85);
        }
        return oc_sel_accent(id, n, v, lit);
    }
    if (id == 23) {
        col = vec3<f32>(0.20, 0.085, 0.25);
        return oc_sel_accent(id, n, v, oc_light(col, n, v, 0.28, 24.0));
    }
    if (id == 22) {
        col = vec3<f32>(0.72, 0.11, 0.08);
        return oc_sel_accent(id, n, v, oc_light(col, n, v, 0.3, 24.0));
    }
    if (id == 25) {
        let rr = length(p);
        let along = p.z * 0.36 + p.y * 0.12 + p.x * 0.08;
        let stri = 0.5 + 0.5 * sin(along * 13.0 + sin(along * 3.6 + rr) * 1.8);
        let fine = 0.5 + 0.5 * sin(along * 31.0 + 1.1 * sin(along * 5.0));
        var col = mix(vec3<f32>(0.42, 0.105, 0.095), vec3<f32>(0.57, 0.20, 0.17), stri * 0.42 + fine * 0.14);
        // Subtle paler tendinous transition where the muscle blends into the anterior sclera.
        let insert = smoothstep(6.9, 8.4, p.z) * smoothstep(12.25, 11.65, rr);
        col = mix(col, vec3<f32>(0.70, 0.55, 0.47), clamp(insert * 0.90, 0.0, 0.42));
        var lit = oc_light(col, n, v, 0.42, 28.0);
        lit *= 0.84 + 0.16 * smoothstep(11.2, 13.0, rr);
        return oc_sel_accent(id, n, v, lit);
    }
    if (id == 28) {
        // Short ciliary nerves: pale myelinated fascicles with a warmer, vascular ciliary ganglion.
        let band = 0.5 + 0.5 * sin(p.z * 3.8 + p.y * 2.6 + p.x * 1.7);
        var col = mix(vec3<f32>(0.72, 0.63, 0.43), vec3<f32>(0.87, 0.80, 0.62), 0.35 + 0.40 * band);
        let gang = length(p - vec3<f32>(-6.8, 0.35, -22.8));
        col = mix(col, vec3<f32>(0.66, 0.42, 0.32), exp(-pow(gang / 1.15, 2.0)) * 0.55);
        let lit = oc_light(col, n, v, 0.36, 28.0);
        return oc_sel_accent(id, n, v, lit);
    }
    if (id == 26) {
        let pulse = 0.5 + 0.5 * sin(time * 2.2 - p.z * 0.22 + flow * 3.0);
        let flowc = vec3<f32>(0.22, 0.72, 0.86) * pulse * (0.25 + 0.55 * flow);
        let base = vec3<f32>(0.72, 0.58, 0.50) * 0.85 + flowc * 0.25;
        let lit = oc_light(base, n, v, 0.35, 30.0) + flowc * 0.18;
        return oc_sel_accent(id, n, v, lit);
    }
    if (id == 27) {
        let local = vec3<f32>(p.x - select(-8.2, 8.2, p.x > 0.0), p.y - 1.6, p.z + 70.0);
        let sulci = 0.5 + 0.5 * sin(p.y * 3.4 + sin(p.x * 1.3) * 1.8) * sin(p.z * 4.2 + 0.8);
        var base = mix(vec3<f32>(0.62, 0.40, 0.36), vec3<f32>(0.80, 0.57, 0.49), sulci);
        let calc = exp(-pow(local.y / 0.55, 2.0));
        base = mix(base, vec3<f32>(0.34, 0.18, 0.16), calc * 0.7);
        var lit = oc_light(base, n, v, 0.33, 28.0);
        if (scen == 3) {
            // V1 is world +X (right hemisphere, left visual field) / -X (left hemisphere, right
            // visual field). Contralateral modulation: right-field loss (u28 > 0) -> left V1.
            let v1_left = 1.0 - smoothstep(-0.28, 0.28, local.x);
            let v1_right = smoothstep(-0.28, 0.28, local.x);
            let hemi = select(v1_right, v1_left, u(28u) > 0.0);
            let rlocal = length(local.xy);
            if (u(27u) > 0.5) {
                // TIA/stroke comparator: persistent dense homonymous hemifield loss, no positive border.
                lit = mix(lit, vec3<f32>(0.10, 0.04, 0.05), 0.78 * tenv * hemi);
            } else {
                // Cortical spreading wave in V1 local millimetres (0..7.4 mm), resolving by ~32-40 min.
                let t_min = clamp(u(24u) / 60.0, 0.0, 40.0);
                let wave_r = clamp(0.8 + t_min * 0.19, 0.8, 7.6);
                let front = exp(-pow((rlocal - wave_r) / 0.85, 2.0));
                let inside = 1.0 - smoothstep(wave_r - 0.8, wave_r + 0.5, rlocal);
                let resolve = 1.0 - smoothstep(32.0, 40.0, t_min);
                lit = mix(lit, vec3<f32>(0.10, 0.04, 0.05), inside * 0.55 * tenv * resolve * hemi);
                lit += vec3<f32>(1.0, 0.68, 0.30) * front * tenv * resolve * hemi * 1.1;
            }
        }
        return oc_sel_accent(id, n, v, lit);
    }
    return oc_sel_accent(id, n, v, oc_light(col, n, v, spec, shin));
}

// ---------------------------------------------------------------------------
// Fundus camera (inside the vitreous looking at the retina)
// ---------------------------------------------------------------------------

fn oc_fundus(ro: vec3<f32>, rd: vec3<f32>, v: vec3<f32>) -> vec3<f32> {
    let time = u(1u);
    let scen = i32(u(23u) + 0.5);
    let tenv = clamp(u(26u), 0.0, 1.0);
    let R = 10.94;
    let b = dot(ro, rd);
    let c = dot(ro, ro) - R * R;
    let h = b * b - c;
    if (h < 0.0) { return vec3<f32>(0.005, 0.007, 0.01); }
    let t = -b + sqrt(h);
    if (t < 0.0) { return vec3<f32>(0.005, 0.007, 0.01); }
    let p = ro + rd * t;
    let n = normalize(p);
    let q = vec2<f32>(p.x, p.y);
    var col = oc_retina_color(q, time, scen, tenv);
    let hv = oc_vessels(q);
    let sel = i32(u(15u));
    let hov = i32(u(16u));
    if (sel == 19 || hov == 19) { col += select(vec3<f32>(0.95, 0.62, 0.25), vec3<f32>(0.18, 0.72, 0.68), sel == 19) * hv.x * 0.75; }
    if (sel == 20 || hov == 20) { col += select(vec3<f32>(0.95, 0.62, 0.25), vec3<f32>(0.18, 0.72, 0.68), sel == 20) * hv.y * 0.75; }
    let ndv = clamp(dot(n, v), 0.0, 1.0);
    col *= 0.86 + 0.24 * ndv;
    let rp = length(q);
    col *= 1.0 - 0.55 * smoothstep(5.2, 10.5, rp);
    let sheen = pow(1.0 - ndv, 3.0) * 0.35 + 0.06 * sin(q.x * 1.8 + q.y * 1.4);
    col += oc_studio_env(reflect(-v, n)) * max(sheen, 0.0) * 0.22;
    col *= 0.95 + 0.12 * exp(-pow(rp / 5.0, 2.0));
    let fp = length(q);
    let discd = length(q - vec2<f32>(-4.10, 0.20));
    let ac = select(vec3<f32>(0.95, 0.62, 0.25), vec3<f32>(0.18, 0.72, 0.68), sel == 14 || sel == 13 || sel == 17 || sel == 12);
    if (sel == 14 || hov == 14) { col += ac * exp(-pow((fp - 1.05) / 0.22, 2.0)) * 0.9; }
    if (sel == 13 || hov == 13) { col += ac * exp(-pow((fp - 2.95) / 0.24, 2.0)) * 0.6; }
    if (sel == 17 || hov == 17) { col += ac * exp(-pow((discd - 1.02) / 0.16, 2.0)) * 0.9; }
    if (sel == 12 || hov == 12) { col += vec3<f32>(0.18, 0.72, 0.68) * exp(-pow((fp - 8.6) / 0.5, 2.0)) * 0.35; }
    return col;
}

// ---------------------------------------------------------------------------
// Background, floor and tone mapping
// ---------------------------------------------------------------------------

fn oc_background(rd: vec3<f32>) -> vec3<f32> {
    let yy = clamp(rd.y * 0.5 + 0.5, 0.0, 1.0);
    var c = mix(vec3<f32>(0.012, 0.016, 0.026), vec3<f32>(0.034, 0.045, 0.066), smoothstep(0.0, 1.0, yy));
    c += vec3<f32>(0.05, 0.08, 0.10) * exp(-pow(length(rd.xy - vec2<f32>(0.25, 0.2)) / 0.55, 2.0)) * 0.55;
    return c;
}

fn oc_floor(ro: vec3<f32>, rd: vec3<f32>) -> vec3<f32> {
    let y0 = -14.5;
    if (rd.y > -0.0015) { return oc_background(rd); }
    let tf = (y0 - ro.y) / rd.y;
    if (tf < 0.0) { return oc_background(rd); }
    let f = ro + rd * tf;
    let rr = length(f.xz * vec2<f32>(0.75, 1.0));
    let pool = exp(-pow(rr / 22.0, 2.0));
    let contact = exp(-pow(rr / 9.5, 2.0));
    var c = vec3<f32>(0.013, 0.017, 0.024) + vec3<f32>(0.030, 0.040, 0.055) * pool * 0.75;
    c *= 1.0 - 0.62 * contact;
    c += vec3<f32>(0.05, 0.10, 0.12) * exp(-pow((rr - 10.5) / 3.2, 2.0)) * 0.16;
    let fog = smoothstep(55.0, 190.0, tf);
    return mix(c, oc_background(rd), fog);
}

fn oc_normal(p: vec3<f32>) -> vec3<f32> {
    let e = 0.014;
    let a = oc_map(p + vec3<f32>(e, -e, -e)).d;
    let b = oc_map(p + vec3<f32>(-e, -e, e)).d;
    let c = oc_map(p + vec3<f32>(-e, e, -e)).d;
    let d = oc_map(p + vec3<f32>(e, e, e)).d;
    return normalize(vec3<f32>(a - b - c + d, -a - b + c + d, -a + b - c + d));
}

fn oc_ao(p: vec3<f32>, n: vec3<f32>) -> f32 {
    var occ = 0.0;
    var sca = 1.0;
    for (var i = 1; i <= 3; i = i + 1) {
        let h = 0.55 + 0.85 * f32(i);
        let d = oc_map(p + n * h).d;
        occ += (h - d) * sca;
        sca *= 0.62;
    }
    return clamp(1.0 - 0.36 * occ, 0.22, 1.0);
}

fn oc_softshadow(p: vec3<f32>, l: vec3<f32>) -> f32 {
    var sh = 1.0;
    var t = 0.16;
    var ph = 1.0e10;
    for (var i = 0; i < 8; i = i + 1) {
        let h = oc_map(p + l * t).d;
        if (h < 0.004) { return 0.0; }
        let y = h * h / (2.0 * ph);
        let d = sqrt(max(h * h - y * y, 0.0));
        sh = min(sh, 9.0 * d / max(0.001, t - y));
        ph = h;
        t += clamp(h, 0.08, 1.5);
        if (t > 24.0) { break; }
    }
    return clamp(sh, 0.0, 1.0);
}

fn oc_aces(x: vec3<f32>) -> vec3<f32> {
    let a = 2.51;
    let b = 0.03;
    let c = 2.43;
    let d = 0.59;
    let e = 0.14;
    return clamp((x * (a * x + b)) / (x * (c * x + d) + e), vec3<f32>(0.0), vec3<f32>(1.0));
}

fn oc_hash12(p: vec2<f32>) -> f32 {
    return fract(sin(dot(p, vec2<f32>(127.1, 311.7))) * 43758.5453);
}

@fragment
fn fs_main(in: RuneShaderIn) -> @location(0) vec4<f32> {
    let uv = in.uv;
    let aspect = max(u(0u), 0.2);
    let time = u(1u);
    let view_mode = i32(u(9u) + 0.5);
    let fovs = max(u(8u), 0.2);
    let cut = clamp(u(10u), 0.0, 1.0);
    let ex = clamp(u(11u), 0.0, 1.0);
    let q = vec2<f32>((uv.x * 2.0 - 1.0) * aspect, 1.0 - uv.y * 2.0);
    let yaw = u(2u);
    let pitch = u(3u);

    if (view_mode == 1) {
        let rof = vec3<f32>(0.0, 0.0, 3.0);
        let fwd0 = normalize(vec3<f32>(sin(yaw) * cos(pitch), sin(pitch), -cos(yaw) * cos(pitch)));
        // Standard fundus orientation for a right eye: nasal retina (optic disc at world -X) on screen right.
        let right0 = -normalize(cross(fwd0, vec3<f32>(0.0, 1.0, 0.0)));
        let up0 = vec3<f32>(0.0, 1.0, 0.0);
        let rdf = normalize(fwd0 * fovs + right0 * q.x + up0 * q.y);
        var fcol = oc_fundus(rof, rdf, -rdf);
        let vg = length(uv * 2.0 - 1.0);
        fcol *= 1.0 - 0.62 * smoothstep(0.62, 1.30, vg);
        var tm = oc_aces(fcol * 1.32);
        tm = pow(tm, vec3<f32>(1.0 / 2.2));
        return rune_from_srgb(vec4<f32>(tm, 1.0));
    }

    let tgt = vec3<f32>(u(5u), u(6u), u(7u));
    let dist = u(4u);
    let ro = tgt + dist * vec3<f32>(sin(yaw) * cos(pitch), sin(pitch), cos(yaw) * cos(pitch));
    let fwd = normalize(tgt - ro);
    let right = normalize(cross(fwd, vec3<f32>(0.0, 1.0, 0.0)));
    let up = cross(right, fwd);
    let rd = normalize(fwd * fovs + right * q.x + up * q.y);
    let sel = i32(u(15u));
    let hov = i32(u(16u));
    let ray_mode = u(17u) > 0.5;
    let quality = clamp(u(18u), 0.0, 2.0);

    // Analytic wet cornea: refract the scene ray and record the glossy reflection layer.
    var ro_m = ro;
    var rd_m = rd;
    var cornea_refl = vec3<f32>(0.0);
    var cornea_fres = 0.0;
    var cornea_on = false;
    var cornea_edge = 0.0;
    if (oc_vis(1)) {
        let off = vec3<f32>(0.0, 0.0, 15.0 * ex);
        let cc = vec3<f32>(0.0, 0.0, 5.03) + off;
        let oc = ro - cc;
        let b = dot(oc, rd);
        let c2 = dot(oc, oc) - 7.8 * 7.8;
        let h = b * b - c2;
        if (h > 0.0) {
            let t0 = -b - sqrt(h);
            if (t0 > 0.02) {
                let hp = ro + rd * t0;
                let loc = hp - off;
                let rho = length(loc.xy);
                let cut_on = (cut > 0.001) && (hp.x > -0.6 && hp.y > -0.6 && hp.z > oc_cut_z());
                if (rho < 6.18 && loc.z > 9.60 && !cut_on) {
                    let nl = normalize(loc - vec3<f32>(0.0, 0.0, 5.03));
                    let n2 = select(nl, -nl, dot(nl, rd) > 0.0);
                    let vv = -rd;
                    let ndv = clamp(dot(n2, vv), 0.0, 1.0);
                    let edge_f = select(0.028, 0.24, (cut > 0.001) || (ex > 0.01));
                    // Fade the grazing-angle mirror near the limbus so it blends into the sclera
                    // instead of drawing a hard silver bezel around the cornea.
                    let limb_fade = 1.0 - 0.93 * smoothstep(4.45, 5.85, rho);
                    let fr = (edge_f + (1.0 - edge_f) * pow(1.0 - ndv, 5.0)) * limb_fade;
                    let refl_dir = reflect(rd, n2);
                    let lk = normalize(vec3<f32>(-0.46, 0.64, 0.62));
                    let ls = normalize(vec3<f32>(0.70, 0.32, 0.60));
                    let hl = pow(max(dot(refl_dir, lk), 0.0), 520.0) * 5.5 + pow(max(dot(refl_dir, ls), 0.0), 140.0) * 1.1;
                    let sky = oc_studio_env(refl_dir);
                    cornea_refl = sky * (0.55 + 0.20 * (1.0 - ndv)) + vec3<f32>(1.0, 0.96, 0.90) * hl;
                    if (oc_vis(2)) {
                        cornea_refl += vec3<f32>(0.50, 0.82, 0.92) * pow(1.0 - ndv, 7.0) * 0.42 + vec3<f32>(0.9, 0.97, 1.0) * hl * 0.30;
                    }
                    if (sel == 1 || sel == 2 || hov == 1 || hov == 2) {
                        let ac = select(vec3<f32>(0.95, 0.62, 0.25), vec3<f32>(0.18, 0.72, 0.68), sel == 1 || sel == 2);
                        let ring_e = exp(-pow((rho - 5.55) / 0.16, 2.0));
                        cornea_refl += ac * (0.25 + ring_e * 1.6);
                        cornea_fres = max(cornea_fres, 0.20 * ring_e);
                    }
                    var rdir = refract(rd, n2, 1.0 / 1.376);
                    if (dot(rdir, rdir) < 0.25) { rdir = reflect(rd, n2); }
                    rd_m = normalize(rdir);
                    ro_m = hp - rd_m * 0.03;
                    cornea_fres = fr;
                    cornea_on = true;
                    cornea_edge = smoothstep(4.4, 6.10, rho);
                }
            }
        }
    }

    var max_steps: i32 = 42;
    if (quality > 1.5) { max_steps = 72; } else if (quality > 0.5) { max_steps = 56; }
    if (ray_mode) { max_steps += 24; }
    var t = 0.02;
    var hit_id = -1;
    var hit_p = vec3<f32>(0.0);
    for (var i: i32 = 0; i < 130; i = i + 1) {
        if (i >= max_steps) { break; }
        let p = ro_m + rd_m * t;
        let h = oc_map(p);
        if (h.d < 0.0024 + 0.0007 * t) {
            hit_id = h.id;
            hit_p = p;
            break;
        }
        t += max(h.d * 0.86, 0.004);
        if (t > 330.0) { break; }
    }

    var base = vec3<f32>(0.0);
    if (hit_id >= 0) {
        let n = oc_normal(hit_p);
        let eff = oc_classify(hit_id, hit_p);
        let vv = -rd_m;
        var col = oc_shade(eff, hit_p, n, vv, ro_m, rd_m);
        if (quality > 1.5 || ray_mode) {
            let ao = oc_ao(hit_p, n);
            col *= mix(0.55, 1.0, ao);
        }
        if (ray_mode) {
            let lk = normalize(vec3<f32>(-0.46, 0.64, 0.62));
            let sh = oc_softshadow(hit_p + n * 0.08, lk);
            col *= mix(0.42, 1.0, sh);
            col += oc_studio_env(reflect(-vv, n)) * pow(1.0 - clamp(dot(n, vv), 0.0, 1.0), 3.0) * 0.22;
        }
        base = col;
        if (cornea_on) {
            base *= 1.0 - 0.32 * cornea_edge;
        }
    } else {
        base = oc_floor(ro, rd);
    }

    if (cornea_on) {
        let fr = clamp(cornea_fres, 0.0, 1.0);
        base = mix(base, cornea_refl, fr) + cornea_refl * 0.035 * (1.0 - fr);
    }

    // Background depth glow when no geometry is hit: subtle teal/amber halo behind the globe.
    if (hit_id < 0 && view_mode != 2) {
        let halo = exp(-pow(length(q - vec2<f32>(-0.15, 0.15)) / 0.95, 2.0));
        base += vec3<f32>(0.024, 0.050, 0.060) * halo * 0.55;
    }

    var tm = oc_aces(base * 1.18);
    tm = pow(clamp(tm, vec3<f32>(0.0), vec3<f32>(1.0)), vec3<f32>(1.0 / 2.2));
    let r2 = length(q * vec2<f32>(0.55, 0.62));
    tm *= 1.0 - 0.26 * smoothstep(0.55, 1.45, r2);
    let grain = (oc_hash12(floor(uv * vec2<f32>(u(0u) * 900.0, 640.0))) - 0.5) * 0.012;
    tm += vec3<f32>(grain);
    tm = clamp(tm, vec3<f32>(0.0), vec3<f32>(1.0));
    return rune_from_srgb(vec4<f32>(tm, 1.0));
}
