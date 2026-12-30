//! Checks RuVoai's own GitHub releases. This updater must never follow RuForma releases.
use crate::theme::*;
use egui::*;
use std::sync::Mutex;

const RELEASES: &str = "https://github.com/asd798072-max/RuVoai/releases";
const LATEST_API: &str = "https://api.github.com/repos/asd798072-max/RuVoai/releases/latest";
const LATEST_REDIRECT: &str = "https://github.com/asd798072-max/RuVoai/releases/latest";

#[derive(Clone)]
enum State { Closed, Checking, Latest, New(String, String), Failed(String) }
static STATE: Mutex<State> = Mutex::new(State::Closed);

fn numbers(v: &str) -> Vec<u32> {
    v.trim_start_matches('v').split('.').map(|n| n.parse().unwrap_or(0)).collect()
}

fn android_asset(v: &serde_json::Value) -> Option<&str> {
    v["assets"].as_array()?.iter()
        .find(|a| matches!(a["name"].as_str(), Some("RuVoai-Android-arm64.apk" | "RuVoai.apk" | "ruvoai.apk")))
        .and_then(|a| a["browser_download_url"].as_str())
}

fn ask() -> Result<State, String> {
    let agent = ureq::AgentBuilder::new()
        .user_agent("RuVoai")
        .timeout(std::time::Duration::from_secs(20))
        .build();
    let text = match agent.get(LATEST_API).call() {
        Ok(r) => r.into_string().map_err(|e| e.to_string())?,
        // No RuVoai release has been published yet. That means there is no
        // update to install; it must not be interpreted as a RuForma update.
        Err(ureq::Error::Status(404, _)) => return Ok(State::Latest),
        Err(_) => return Err("Couldn't reach RuVoai updates. Check the internet connection.".into()),
    };
    let v: serde_json::Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
    let tag = v["tag_name"].as_str().ok_or("RuVoai release has no version")?;
    if numbers(tag) <= numbers(env!("CARGO_PKG_VERSION")) { return Ok(State::Latest); }
    let url = if cfg!(target_os = "android") {
        android_asset(&v).ok_or("The RuVoai Android APK is not attached to this release yet")?
    } else {
        v["html_url"].as_str().ok_or("The RuVoai release has no download page")?
    };
    Ok(State::New(tag.to_string(), url.to_string()))
}

// Check the RuVoai release redirect without consuming the GitHub API quota.
#[cfg(any(test, target_os = "android"))]
fn redirect_version(location: &str) -> Option<State> {
    let tag = location.strip_prefix("https://github.com/asd798072-max/RuVoai/releases/tag/")?;
    let v = tag.strip_prefix('v')?;
    if v.split('.').count() != 3 || v.split('.').any(|n| n.parse::<u32>().is_err()) { return None; }
    Some(if numbers(v) > numbers(env!("CARGO_PKG_VERSION")) {
        State::New(tag.into(), format!("{RELEASES}/download/{tag}/RuVoai-Android-arm64.apk"))
    } else { State::Latest })
}

#[cfg(target_os = "android")]
static GATE: Mutex<State> = Mutex::new(State::Closed);

#[cfg(target_os = "android")]
fn required_check() -> State {
    let agent = ureq::AgentBuilder::new().redirects(0)
        .timeout(std::time::Duration::from_secs(8)).user_agent("RuVoai").build();
    if let Ok(r) = agent.get(LATEST_REDIRECT).call() {
        if let Some(location) = r.header("Location").and_then(redirect_version) { return location; }
        if r.status() == 404 { return State::Latest; }
    }
    // Fallback to the app's own releases API. A missing release is normal
    // during development and must never lock users out of the editor.
    ask().unwrap_or(State::Latest)
}

#[cfg(target_os = "android")]
pub(crate) fn locked() -> bool { !matches!(*GATE.lock().unwrap(), State::Latest) }

#[cfg(target_os = "android")]
pub(crate) fn gate(ctx: &Context, loading: bool) -> bool {
    let mut lock = GATE.lock().unwrap();
    if matches!(*lock, State::Closed) {
        *lock = State::Checking;
        let wake = ctx.clone();
        std::thread::spawn(move || {
            let state = std::panic::catch_unwind(required_check).unwrap_or(State::Latest);
            *GATE.lock().unwrap() = state;
            wake.request_repaint();
        });
    }
    let state = lock.clone();
    drop(lock);
    if matches!(state, State::Latest) || (loading && matches!(state, State::Checking)) { return false; }
    CentralPanel::default().show(ctx, |_| {});
    egui::Modal::new(Id::new("required-update")).show(ctx, |ui| {
        ui.set_width((ctx.screen_rect().width() - 54.).clamp(210., 365.));
        match &state {
            State::New(tag, url) => {
                ui.heading("RuVoai update required");
                ui.label(format!("Install RuVoai {tag} to continue. Your saved projects stay on this device."));
                if primary(ui, "Download RuVoai update").clicked() {
                    crate::mobile::ask(format!("update:{url}"));
                }
            }
            State::Failed(_) => {
                ui.heading("RuVoai update check failed");
                ui.label("Couldn't verify RuVoai updates. You can retry or continue using the installed version.");
                if primary(ui, "Continue offline").clicked() {
                    *GATE.lock().unwrap() = State::Latest;
                }
                if ui.button("Retry").clicked() {
                    *GATE.lock().unwrap() = State::Closed;
                    ctx.request_repaint();
                }
            }
            _ => { ui.spinner(); ui.label("Checking RuVoai updates…"); return; }
        }
        ui.hyperlink_to("Open RuVoai releases", RELEASES);
    });
    !matches!(*GATE.lock().unwrap(), State::Latest)
}

#[test]
fn ruvoai_update_versions_and_urls() {
    let base = "https://github.com/asd798072-max/RuVoai/releases/tag/";
    assert!(matches!(redirect_version(&format!("{base}v0.0.9")), Some(State::Latest)));
    assert!(matches!(redirect_version(&format!("{base}v999.0.1")), Some(State::New(_, u)) if u.contains("/RuVoai/releases/download/") && u.ends_with("/RuVoai-Android-arm64.apk")));
    assert!(redirect_version("https://github.com/imnotnathan99-dev/RuForma-Studio/releases/tag/v1.0.36").is_none());
    assert!(redirect_version(&format!("{base}v1.2.3/other")).is_none());
}

pub(crate) fn check(ctx: &Context) {
    *STATE.lock().unwrap() = State::Checking;
    let ctx = ctx.clone();
    std::thread::spawn(move || {
        let found = ask().unwrap_or_else(State::Failed);
        let mut s = STATE.lock().unwrap();
        #[cfg(target_os = "android")]
        if matches!(found, State::New(..)) { *GATE.lock().unwrap() = found.clone(); }
        if !matches!(*s, State::Closed) { *s = found; }
        drop(s);
        ctx.request_repaint();
    });
}

pub(crate) fn window(ctx: &Context) {
    let state = STATE.lock().unwrap().clone();
    if matches!(state, State::Closed) { return; }
    let mut open = true;
    Window::new(RichText::new("RuVoai Update").font(bold(16.0)))
        .collapsible(false).resizable(false)
        .anchor(Align2::CENTER_CENTER, Vec2::ZERO).open(&mut open)
        .show(ctx, |ui| {
            ui.set_width(300.0);
            ui.label(format!("Installed RuVoai version {}", env!("CARGO_PKG_VERSION")));
            match &state {
                State::Checking => { ui.label(RichText::new("Checking RuVoai releases…").color(DIM)); }
                State::Latest => { ui.label(RichText::new("RuVoai is up to date.").color(DIM)); }
                State::Failed(e) => { ui.label(RichText::new(e).color(DIM)); }
                State::New(tag, url) => {
                    ui.label(format!("RuVoai {tag} is ready."));
                    if primary(ui, "Download update").clicked() {
                        #[cfg(target_os = "android")]
                        crate::mobile::ask(format!("update:{url}"));
                        #[cfg(not(target_os = "android"))]
                        ctx.open_url(OpenUrl { url: url.clone(), new_tab: true });
                    }
                    ui.label(RichText::new(if cfg!(target_os = "android") {
                        "Save your work first. Confirm installation when Android asks."
                    } else { "Open the RuVoai release to install the update." }).color(DIM));
                }
                State::Closed => {}
            }
        });
    if !open { *STATE.lock().unwrap() = State::Closed; }
}
