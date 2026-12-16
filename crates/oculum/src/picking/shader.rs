/// Run the actual camera, clipping and tissue classification for just the pointer ray.
/// The compute pass discards lighting; the fragment pass never needs a readback.
pub fn source(body: &str, cells: bool) -> String {
    let (scene, _) = body.split_once("@fragment").unwrap();
    let render = if cells {
        "c_render(uv, u(38u))"
    } else {
        "oc_render(uv, u(18u), u(17u) > 0.5, false, u(38u))"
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
    _ = {render};
    result = tissue;
}}"#
    )
}

/// Reuse the fragment renderer, including its material IDs. The only screen
/// derivative (pixel footprint) is supplied explicitly to the compute pass.
pub fn tiles(body: &str, preview: bool) -> String {
    let (scene, entry) = body.split_once("@fragment").unwrap();
    let mut entry = entry
        .replace("@location(0)", "")
        .replace("fwidth(uv)", "1.0 / dimensions()");
    let mut extra = "";
    if preview {
        extra = "var<private> tissue:i32 = -1;";
        entry = entry.replace("return rune_from_srgb", "tissue=id; return rune_from_srgb");
    }
    format!(
        r#"
@group(0) @binding(0) var<storage,read> params:array<f32>;
@group(0) @binding(1) var<storage,read_write> pixels:array<u32>;
fn rune_param(i:u32)->f32{{return params[i];}}
fn dimensions()->vec2f{{return vec2f(params[36],params[37]);}}
fn rune_from_srgb(c:vec4f)->vec4f{{return c;}}
struct RuneShaderIn{{uv:vec2f}}
{extra}
{scene}
{entry}
@compute @workgroup_size(8,8)
fn render_tile(@builtin(global_invocation_id) xy:vec3u){{
    if(xy.x>=u32(params[36]) || xy.y>=u32(params[39])){{return;}}
    let uv=(vec2f(xy.xy)+vec2f(0.5,0.5+params[38]))/dimensions();
    let color=fs_main(RuneShaderIn(uv));
    pixels[xy.y*u32(params[36])+xy.x]=pack4x8unorm(vec4f(color.rgb,f32(tissue+1)/255.));
}}"#
    )
}
