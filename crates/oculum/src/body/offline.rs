//! The browser worker stores the files; Rune owns progress and cancellation.
use super::*;
use std::cell::Cell;

#[derive(Clone, Copy, PartialEq, Default)]
enum Status {
    #[default]
    Idle,
    Saving(usize, usize),
    Done,
    Error,
}

thread_local! {
    static STATUS: Cell<Status> = const { Cell::new(Status::Idle) };
    static RUN: Cell<u32> = const { Cell::new(0) };
}
#[cfg(target_arch = "wasm32")]
async fn save(run: u32) -> Result<(), wasm_bindgen::JsValue> {
    use wasm_bindgen::JsCast;
    use wasm_bindgen_futures::JsFuture;
    async fn get(url: &str) -> Result<web_sys::Response, wasm_bindgen::JsValue> {
        let response = JsFuture::from(web_sys::window().unwrap().fetch_with_str(url))
            .await?
            .dyn_into::<web_sys::Response>()?;
        if !response.ok() {
            return Err("offline download failed".into());
        }
        Ok(response)
    }
    let response = get("offline.txt").await?;
    let manifest = JsFuture::from(response.text()?)
        .await?
        .as_string()
        .unwrap_or_default();
    let count = manifest.lines().count();
    if count == 0 {
        return Err("empty manifest".into());
    }
    for (i, path) in manifest.lines().enumerate() {
        if RUN.get() != run {
            return Ok(());
        }
        STATUS.set(Status::Saving(i, count));
        get(&format!(
            "offline-step?asset={}",
            js_sys::encode_uri_component(path)
        ))
        .await?;
    }
    Ok(())
}
pub(super) fn open(s: &mut AppState) {
    s.body.offline = true;
    s.body.phone = phone::Sheet::None;
}
pub(super) fn panel(w: f32, h: f32, cx: &mut Cx<AppState>) -> El {
    let state = STATUS.get();
    let saving = matches!(state, Status::Saving(..));
    if saving {
        cx.wake_at_unix(cx.unix_ms() + 200);
    }
    let message=match state {
        Status::Idle=>"Download the app, imaging studies and all 36 mesh files on the HTTPS site. Allow about 170 MB of browser storage.".to_string(),
        Status::Saving(i,n)=>format!("Saving atlas files · {i} / {n}"),
        Status::Done=>"All files saved. Reopen this site in the same browser to study offline.".into(),
        Status::Error=>"Download incomplete. Use the HTTPS site, check storage and connection, then retry. Saved files will be reused.".into()
    };
    let width = (w - 32.).min(410.);
    el().w_full().h_full().fill(BG).center().child(
        col().w(width).max_h(h-16.).padding(18.).gap(14.).fill(PANEL).radius(15.)
            .child(heading("OFFLINE ATLAS",|s|s.body.offline=false))
            .child(lead(message))
            .child(para("Optional external links still require a connection. Clearing site data or updating the atlas can remove saved files.",11.,MUTED))
            .child(chip(if saving{"Cancel"}else if state==Status::Done{"Check files"}else{"Save offline"},true,move|_:&mut AppState|{
                let run=RUN.get().wrapping_add(1);RUN.set(run);
                if saving {STATUS.set(Status::Idle);return}
                #[cfg(target_arch="wasm32")]
                {
                    STATUS.set(Status::Saving(0,0));
                    wasm_bindgen_futures::spawn_local(async move{
                        let ok=save(run).await.is_ok();
                        if RUN.get()==run {STATUS.set(if ok{Status::Done}else{Status::Error});}
                    });
                }
                #[cfg(not(target_arch="wasm32"))]
                STATUS.set(Status::Error);
            }))
            .child(chip("Back to Explore",false,|s|s.body.offline=false)))
}
