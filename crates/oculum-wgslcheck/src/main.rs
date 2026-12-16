//! Validates the OCULUM element shaders with naga so a broken shader fails CI instead of
//! shipping. Rune prepends its prelude at runtime; the parts the shaders use are stubbed here.
use std::fs;
#[path = "../../oculum/src/picking/shader.rs"]
mod shader;

const PRELUDE: &str = r#"
struct RuneShaderIn { @builtin(position) pos: vec4<f32>, @location(0) uv: vec2<f32> }
fn rune_param(i: u32) -> f32 { return f32(i) * 0.0; }
fn rune_tex0(uv: vec2<f32>) -> vec4<f32> { return vec4<f32>(uv, 0., 1.); }
fn rune_tex1(uv: vec2<f32>) -> vec4<f32> { return vec4<f32>(uv, 0., 1.); }
fn rune_sample(uv: vec2<f32>) -> vec4<f32> { return vec4<f32>(uv, 0., 1.); }
fn rune_from_srgb(c: vec4<f32>) -> vec4<f32> { return c; }
"#;

fn main() {
    let mut paths: Vec<String> = std::env::args().skip(1).collect();
    if paths.is_empty() {
        paths = vec![
            "crates/oculum/src/eye/model.wgsl".into(),
            "crates/oculum/src/eye/preview.wgsl".into(),
            "crates/oculum/src/eye/resample.wgsl".into(),
            "crates/oculum/src/cells/model.wgsl".into(),
            "crates/oculum/src/body/model.wgsl".into(),
            "crates/oculum/src/simulation.wgsl".into(),
            "crates/oculum/src/vision.wgsl".into(),
        ];
    }
    let mut failed = false;
    for path in paths {
        let body = fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {path}: {e}"));
        let mut sources = vec![format!("{PRELUDE}\n{body}")];
        if path.ends_with("eye/model.wgsl")
            || path.ends_with("eye/preview.wgsl")
            || path.ends_with("cells/model.wgsl")
        {
            sources.push(shader::tiles(&body, path.ends_with("eye/preview.wgsl")));
        }
        if body.contains("var<private> tissue:") {
            sources.push(shader::source(&body, path.ends_with("cells/model.wgsl")));
        }
        for src in sources {
            match naga::front::wgsl::parse_str(&src) {
                Ok(module) => {
                    let mut v = naga::valid::Validator::new(
                        naga::valid::ValidationFlags::all(),
                        naga::valid::Capabilities::all(),
                    );
                    match v.validate(&module) {
                        Ok(_) => println!("WGSL OK: {path} ({})", module.entry_points[0].name),
                        Err(e) => {
                            eprintln!("VALIDATION ERROR in {path}:\n{e:?}");
                            failed = true;
                        }
                    }
                }
                Err(e) => {
                    eprintln!("PARSE ERROR in {path}:\n{}", e.emit_to_string(&src));
                    failed = true;
                }
            }
        }
    }
    if failed {
        std::process::exit(1);
    }
}
