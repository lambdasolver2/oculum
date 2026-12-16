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
