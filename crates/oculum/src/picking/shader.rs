/// Run the actual camera, clipping and tissue classification for just the pointer ray.
/// The compute pass discards lighting; the fragment pass never needs a readback.
pub fn source(body: &str, cells: bool) -> String {
    let (scene, _) = body.split_once("@fragment").unwrap();
    let (scene, render) = if cells {
        (scene, "_ = c_render(uv, u(38u));")
    } else {
        // Only Section uses a pointer ray. One SDF lookup, with exactly the
        // plane and classification used by the section branch of oc_render.
        let (scene, _) = scene.split_once("fn oc_render(").unwrap();
        (
            scene,
            r#"
    let half_height = max(u(4u), 1.);
    let x = ((2.*uv.x-1.)*u(0u)-u(5u))*half_height;
    let y = (1.-2.*uv.y-u(34u))*half_height;
    let axis = vec2f(cos(u(2u)),sin(u(2u)));
    var p = vec3f(axis*y + vec2f(-axis.y,axis.x)*u(6u), u(7u)-x);
    if (u(3u)>0.5) { p = vec3f(-x,y,u(6u)); }
    let hit = oc_map(p);
    _ = oc_slice_color(hit.id,p,hit.d,u(38u)*half_height);"#,
        )
    };
    format!(
        r#"
@group(0) @binding(0) var<storage, read> params: array<f32>;
@group(0) @binding(1) var<storage, read_write> result: i32;
fn rune_param(i: u32) -> f32 {{ return params[i]; }}
{scene}
@compute @workgroup_size(1)
fn pick() {{
    let uv = vec2<f32>(u(36u), u(37u));
    {render}
    result = tissue;
}}"#
    )
}

/// Reuse the fragment renderer, including its material IDs. The only screen
/// derivative (pixel footprint) is supplied explicitly to the compute pass.
pub fn tiles(body: &str, preview: bool) -> String {
    let (scene, entry) = body.split_once("@fragment").unwrap();
    let (entry, sample) = if preview {
        (
            String::new(),
            "let hit=preview_hit(uv); let rgb=hit.color; let id=hit.id;",
        )
    } else {
        // Resolve IDs by sample coverage, not whichever rotated-grid ray ran
        // last. A tie goes to the first sample; no extra scene evaluation.
        let entry = entry
            .replace("@location(0)", "")
            .replace("fwidth(uv)", "1.0 / dimensions()")
            .replace("var acc =", "var ids:array<i32,4>; var acc =")
            .replace("px.y * 2.0);", "px.y * 2.0); ids[i]=tissue;")
            .replace(
                "var tm = acc",
                r#"
    if (n_s == 4) {
        let a=ids[0]; let b=ids[1]; let c=ids[2]; let d=ids[3];
        tissue=a;
        if (b==c && c==d) { tissue=b; }
        else if (a!=b && a!=c && a!=d) {
            if (b==c || b==d) { tissue=b; }
            else if (c==d) { tissue=c; }
        }
    }
    var tm = acc"#,
            );
        (
            entry,
            "let rgb=fs_main(RuneShaderIn(uv)).rgb; let id=tissue;",
        )
    };
    format!(
        r#"
@group(0) @binding(0) var<storage,read> params:array<f32>;
@group(0) @binding(1) var<storage,read_write> pixels:array<u32>;
fn rune_param(i:u32)->f32{{return params[i];}}
fn dimensions()->vec2f{{return vec2f(params[36],params[37]);}}
fn rune_from_srgb(c:vec4f)->vec4f{{return c;}}
struct RuneShaderIn{{uv:vec2f}}
{scene}
{entry}
@compute @workgroup_size(8,8)
fn render_tile(@builtin(global_invocation_id) xy:vec3u){{
    if(xy.x>=u32(params[36]) || xy.y>=u32(params[39])){{return;}}
    let uv=(vec2f(xy.xy)+vec2f(0.5,0.5+params[38]))/dimensions();
    {sample}
    pixels[xy.y*u32(params[36])+xy.x]=pack4x8unorm(vec4f(rgb,0.)) | (u32(id+1)<<24u);
}}"#
    )
}
