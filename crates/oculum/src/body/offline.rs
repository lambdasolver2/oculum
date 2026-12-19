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
    static STARTED:Cell<bool> = const {Cell::new(false)};
    static ALLOWED: Cell<bool> = const { Cell::new(false) };
}
/// Lets the background download run only while the atlas is at rest.
#[cfg(target_arch = "wasm32")]
pub(super) fn allow(resting: bool) {
    ALLOWED.set(resting);
}
/// Called once after the first skeleton settles. A single background
/// transfer at a time leaves room for an immediately selected system.
/// On a metered connection or a phone/tablet the files load only when needed,
/// or when the user saves the atlas from the Offline panel.
#[cfg(target_arch = "wasm32")]
pub(super) fn background() {
    // `offline-step` is answered by the service worker; without one (blocked, private
    // windows, before it takes control) every request would fail as a 404.
    if STATUS.get() != Status::Idle
        || crate::web::metered()
        || crate::web::handheld()
        || !crate::web::service_worker_active()
    {
        return;
    }
    if STARTED.replace(true) {
        return;
    }
    let run = RUN.get();
    wasm_bindgen_futures::spawn_local(async move {
        let result = save(run, true).await;
        if RUN.get() == run {
            STATUS.set(if result.is_ok() {
                Status::Done
            } else {
                Status::Error
            });
        }
    });
}
#[cfg(target_arch = "wasm32")]
async fn save(run: u32, background: bool) -> Result<(), wasm_bindgen::JsValue> {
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
    if !crate::web::service_worker_active() {
        return Err("offline saving needs the service worker".into());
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
    let mut paths = manifest.lines().collect::<Vec<_>>();
    paths.sort_by_key(|path| match *path {
        "anatomy/detail/skeletal.mesh" => 0,
        "anatomy/detail/sensory.mesh" | "anatomy/mr-eye.mesh" => 1,
        path if path.starts_with("anatomy/detail/") => 2,
        path if path.ends_with(".mesh") => 3,
        path if path.starts_with("anatomy/") => 4,
        _ => 5,
    });
    let mut missing = 0;
    for (i, path) in paths.into_iter().enumerate() {
        // The system the user just opened downloads first; an automatic
        // background pass also yields while the app is being touched.
        while (super::gpu::loading() || (background && !ALLOWED.get())) && RUN.get() == run {
            crate::web::sleep(250).await;
        }
        if RUN.get() != run {
            return Ok(());
        }
        STATUS.set(Status::Saving(i - missing, count));
        if get(&format!(
            "offline-step?asset={}",
            js_sys::encode_uri_component(path)
        ))
        .await
        .is_err()
        {
            missing += 1;
            // A bad or truncated file must not prevent later systems from
            // downloading. Stop on repeated failures (e.g. offline or quota).
            if missing >= 4 {
                break;
            }
        }
    }
    if missing == 0 {
        Ok(())
    } else {
        Err("incomplete cache".into())
    }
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
        Status::Idle=>"Save the app, imaging studies, historical plates and all 36 mesh files. Allow about 250 MB of browser storage.".to_string(),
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
                        let ok=save(run, false).await.is_ok();
                        if RUN.get()==run {STATUS.set(if ok{Status::Done}else{Status::Error});}
                    });
                }
                #[cfg(not(target_arch="wasm32"))]
                STATUS.set(Status::Error);
            }))
            .child(chip("Back to Explore",false,|s|s.body.offline=false)))
}
