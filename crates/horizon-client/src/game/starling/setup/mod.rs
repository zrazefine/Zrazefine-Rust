//! Android: setting the game up on the phone when its resources are not there (or did not
//! load), in place of the loading failure. Sign in with the Microsoft account that owns the game
//! (accounts.rs) or play offline, the official files fetched, then prepared on the phone
//! (preparer.rs); or the resources prepared on a computer, picked as before. Drawn with the
//! embedded Horizon font: the game's own is part of what is missing. While it waits, water to fish in (fishing.rs), and the
//! game's settings, drawn in the low-budget skin the app carries (packaging/lowbudget).
mod account_form;
pub(super) mod fishing;
#[cfg(target_os = "android")]
mod onboarding;
use account_form::{Form, Kind};

use super::{Audio, Loading, UiResources};
use horizon_client::{
    accounts::{self, Files, State},
    hud::HudBatch,
    preparer::{self, Stage},
    ui_theme::{Face, Ui, color},
};
use std::cell::Cell;
use std::time::Instant;
use winit::event::{Touch, TouchPhase};

/// What the screen offers now.
#[derive(Clone, Debug, PartialEq)]
enum Step {
    /// Before anything: the Starling folder the title screen offers too (files_offer.rs), so the
    /// game's files are where a player can reach them, and a bug report's log with them.
    #[cfg(target_os = "android")]
    Folder(super::files_offer::Stage),
    /// Horizon Android is on the phone: its worlds and resource packs can come over
    /// (HorizonImport.java; on iOS, Horizon's folder picked in Files, ios.rs). True once its
    /// folder was asked for: they are arriving.
    #[cfg(any(target_os = "android", target_os = "ios"))]
    Horizon(bool),
    /// Nothing under way: sign in, play offline, or bring resources from a computer.
    Start,
    /// Play offline chosen: whether the player is sure (most servers need a sign-in).
    Offline,
    /// The active provider's request or saved sign-in renewal.
    Talking(String),
    AccountForm,

    /// The player signs in elsewhere with `code`.
    Code {
        code: String,
        link: String,
    },
    /// The official files on their way: files and bytes so far, and in all.
    CheckingFiles,
    Download(accounts::Progress),
    /// Java on its way: bytes so far, and in all.
    Java(u64, u64, Option<std::time::Instant>),
    Unpacking,
    /// horizon-prepare's last line.
    Preparing(String),
    /// First setup completed: choose what the app opens on subsequent starts.
    #[cfg(target_os = "android")]
    StartupScreen {
        directly: bool,
        error: Option<String>,
    },
    /// Prepared: the game loads.
    Done,
    /// The last attempt failed, and why.
    Failed(String),
    /// The sign-in failed (an account without the game, say): playing offline is offered too.
    SignInFailed(String),
}

#[derive(Clone, Copy, PartialEq)]
enum Action {
    /// The Starling folder: Android's setting that allows it, or, allowed, the restart that moves
    /// the files.
    #[cfg(target_os = "android")]
    Folder,
    /// Not now (asked again on the title screen only if not turned down), or Later.
    #[cfg(target_os = "android")]
    FolderLater,
    /// Horizon Android's folder in the system's picker (again, if the player came back without
    /// picking it).
    #[cfg(any(target_os = "android", target_os = "ios"))]
    Horizon,
    /// Skip, or Next once its files are on their way: not offered again.
    #[cfg(any(target_os = "android", target_os = "ios"))]
    HorizonDone,
    SignIn,
    Ely,
    AccountBack,
    SubmitForm,
    Register,
    Reveal,
    CancelSignIn,
    /// Play offline: asks first, then the files are fetched without a sign-in.
    Offline,
    PlayOffline,
    /// Back from the question to the start.
    NotOffline,
    OpenLink,
    CopyCode,
    /// Pick the resources prepared on a computer (as the loading failure did).
    Pick,
    /// After a failure: the step that failed, again.
    Retry,
    /// While it waits: to the water, back from it, or to the game's settings.
    Fish,
    Back,
    Settings,
    Diagnostics,
    LauncherHome,
    LauncherProfile,
    LauncherMore,
    LauncherSettings,
    LauncherTab(u8),
    LauncherToggle(u8),
    LauncherSlider(u8),
    LauncherResolution(u32),
    LauncherSystem,
    LauncherEditor,
    LauncherPresets,
    LauncherFiles,
    LauncherDownload,
    LauncherVerify,
    LauncherPlay,
    LauncherControls,
    LauncherMods,
    LauncherPacks,
    LauncherLanguage,
    LauncherAbout,
    LauncherImport,
    LauncherLink(u8),
    #[cfg(target_os = "android")]
    FinishOnboarding(bool),
}

#[derive(Default)]
pub(super) struct Setup {
    /// The saved sign-in renewed, once.
    resumed: bool,
    pub(super) launcher_play: bool,
    launcher_page: u8,
    launcher_tab: u8,
    launcher_scroll: Cell<f32>,
    launcher_scroll_max: Cell<f32>,
    launcher_scroll_view: Cell<[f32; 4]>,
    launcher_drag: Option<(u64, f32, f32, bool)>,
    launcher_slider: Option<(u64, u8, [f32; 4])>,
    launcher_flow: bool,
    launcher_download: bool,
    launcher_verifying: bool,
    launcher_since: Cell<Option<Instant>>,
    launcher_buttons: std::cell::RefCell<Vec<([f32; 4], Action)>>,
    /// The Starling folder's setting opened, waiting for the player to come back from it.
    #[cfg(target_os = "android")]
    folder_asked: bool,
    /// The Starling folder put off for this start (Later).
    #[cfg(target_os = "android")]
    folder_later: bool,
    /// Whether Horizon Android is installed, asked of Android once.
    #[cfg(any(target_os = "android", target_os = "ios"))]
    horizon_installed: Cell<Option<bool>>,
    /// Its folder asked for: its worlds and packs are on their way to the import inbox.
    #[cfg(any(target_os = "android", target_os = "ios"))]
    horizon_picked: bool,
    /// Play offline tapped: the question shows.
    offline_asked: bool,
    /// iOS: the window's keyboard is up for the account form.
    #[cfg(target_os = "ios")]
    form_keyboard: bool,
    form: Option<Form>,
    provider: Option<Kind>,
    dismiss_signin_error: bool,
    cancelled: bool,
    offline_saved: bool,
    held: std::collections::HashSet<winit::keyboard::KeyCode>,
    /// Prepared once already: what it made did not load either (the failure says why), so it is
    /// not prepared again unasked.
    prepared: bool,
    /// Prepared and loading: the setup stays up until the menu's font is there (the loading
    /// screen without it draws every letter as an empty box).
    pub(super) starting: bool,
    #[cfg(target_os = "android")]
    onboarding: Option<onboarding::Onboarding>,
    /// The buttons as last drawn (dp): rectangle and what it does.
    buttons: Cell<[Option<([f32; 4], Action)>; 5]>,
    fishing: fishing::Fishing,
    /// The water as last drawn (dp), while there is a wait to pass.
    pond: Cell<Option<[f32; 4]>>,
    /// Out fishing (the water over the screen), not on the card.
    fishing_open: bool,
    /// The low-budget skin put on the menus, once.
    skinned: bool,
    /// The skin loading off the window's thread: its atlas waits for the renderer's word on the
    /// GPU's largest texture (`hud::atlas_limit`), and the renderer is built on this thread.
    skin: Option<std::thread::JoinHandle<Option<SkinLoad>>>,
}

/// The unpacked skin's folder and its menus, or why they did not load.
type SkinLoad = (std::path::PathBuf, Result<UiResources, String>);

fn setup_density(width: u32, height: u32) -> f32 {
    (width as f32 / 1040.0)
        .min(height as f32 / 700.0)
        .clamp(1.0, 4.0)
}

impl Setup {
    pub(in crate::game) fn onboarding_pending(&self) -> bool {
        #[cfg(target_os = "android")]
        return self.onboarding.is_some();
        #[cfg(not(target_os = "android"))]
        false
    }

    pub(in crate::game) fn onboarding_visible(&self) -> bool {
        #[cfg(target_os = "android")]
        return self.onboarding.as_ref().is_some_and(|setup| setup.visible);
        #[cfg(not(target_os = "android"))]
        false
    }

    pub(in crate::game) fn onboarding_already_chosen(&self) -> bool {
        #[cfg(target_os = "android")]
        return self.onboarding.as_ref().is_some_and(|setup| setup.chosen);
        #[cfg(not(target_os = "android"))]
        false
    }

    /// How soon the screen draws again: often while the water or the settings show.
    pub(super) fn frame(&self, settings_open: bool) -> std::time::Duration {
        let lively = self.pond.get().is_some() || settings_open;
        std::time::Duration::from_millis(if lively { 33 } else { 400 })
    }
}

/// Whether the step is a wait worth passing (the water shows).
fn waiting(step: &Step) -> bool {
    matches!(
        step,
        Step::CheckingFiles
            | Step::Download(_)
            | Step::Java(..)
            | Step::Unpacking
            | Step::Preparing(_)
    )
}

fn step(setup: &Setup, failure: &str) -> Step {
    #[cfg(target_os = "android")]
    if let Some(onboarding) = setup.onboarding.as_ref().filter(|setup| setup.visible) {
        return Step::StartupScreen {
            directly: onboarding.directly,
            error: onboarding.error.clone(),
        };
    }
    if setup.starting {
        return Step::Done;
    }
    if setup.prepared && preparer::stage() == Stage::Idle {
        return Step::Failed(format!("The prepared game files did not load: {failure}"));
    }
    match preparer::stage() {
        Stage::Java(done, total, started) => return Step::Java(done, total, Some(started)),
        Stage::Unpacking => return Step::Unpacking,
        Stage::Preparing(line) => return Step::Preparing(line),
        Stage::Done => return Step::Done,
        Stage::Failed(e) => return Step::Failed(e),
        Stage::Idle => {}
    }
    match accounts::files() {
        Files::Checking => return Step::CheckingFiles,
        Files::Downloading(progress) => return Step::Download(progress),
        Files::Failed(e) => return Step::Failed(e),
        // Ready: the preparing starts by itself (poll_setup).
        Files::Ready => return Step::Java(0, 0, None),
        Files::Missing => {}
    }
    if setup.form.is_some() {
        return Step::AccountForm;
    }
    account_step(setup, accounts::state())
}
fn account_step(setup: &Setup, state: State) -> Step {
    if setup.offline_asked {
        return Step::Offline;
    }
    if setup.cancelled
        && matches!(
            state,
            State::Offline | State::OfflineProfile(_) | State::SignedIn(_)
        )
    {
        return Step::Start;
    }
    match state {
        State::Failed(_) if setup.dismiss_signin_error => Step::Start,
        // Play offline tapped, at the start or after a failed sign-in: the question.
        State::Offline | State::OfflineProfile(_) | State::Failed(_) if setup.offline_asked => {
            Step::Offline
        }
        State::Offline | State::OfflineProfile(_) => {
            #[cfg(target_os = "android")]
            if let Some(stage) = folder_offer(setup) {
                return Step::Folder(stage);
            }
            // After the folder: what comes over lands in the game folder that stays.
            #[cfg(any(target_os = "android", target_os = "ios"))]
            if horizon_offer(setup) {
                return Step::Horizon(setup.horizon_picked);
            }
            Step::Start
        }
        State::Resuming => Step::Talking(tr("restoring")),
        State::Starting => Step::Talking(tr(if setup.provider == Some(Kind::Ely) {
            "ely_working"
        } else {
            "requesting_code"
        })),
        State::Progress(stage) => Step::Talking(horizon_client::lang::get(stage.key())),
        State::SignedIn(_) => Step::Talking(tr("setup.preparing")),
        State::Code { code, link } => Step::Code { code, link },
        State::Failed(e) => Step::SignInFailed(if e.starts_with("starling.account.") {
            horizon_client::lang::get(&e)
        } else {
            e
        }),
    }
}

/// The Starling folder's offer where it stands, while the game folder is still the app's own
/// files and the player has not turned it down.
#[cfg(target_os = "android")]
fn folder_offer(setup: &Setup) -> Option<super::files_offer::Stage> {
    use super::files_offer::{Stage, declined};
    let private = horizon_client::logging::game_home() == horizon_client::logging::private_home();
    if !private || setup.folder_later || declined().exists() {
        return None;
    }
    Some(if crate::android::file_access_allowed() {
        Stage::Restart
    } else if setup.folder_asked {
        Stage::Waiting
    } else {
        Stage::Ask
    })
}

/// Written once the player answered Horizon Android's offer (Next or Skip here, Done or Not now
/// over the title, game/files_offer.rs): it is not made again. It came back on every start until
/// the worlds came over, and a player keeping Horizon Android installed saw it every time.
#[cfg(any(target_os = "android", target_os = "ios"))]
pub(super) fn horizon_answered() -> std::path::PathBuf {
    horizon_client::logging::private_home().join("horizon-android-import-answered")
}

/// Answered in this start (the file above may not be writable).
#[cfg(any(target_os = "android", target_os = "ios"))]
pub(super) static HORIZON_LATER: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

/// Whether to offer Horizon Android's worlds and packs: it is installed, and not answered yet.
#[cfg(any(target_os = "android", target_os = "ios"))]
fn horizon_offer(setup: &Setup) -> bool {
    if horizon_answered().exists() || HORIZON_LATER.load(std::sync::atomic::Ordering::Relaxed) {
        return false;
    }
    setup.horizon_installed.get().unwrap_or_else(|| {
        let installed = crate::android::horizon_android_installed();
        setup.horizon_installed.set(Some(installed));
        installed
    })
}

fn mb(bytes: u64) -> String {
    format!("{:.0}", bytes as f64 / 1_000_000.0)
}

/// The setup's title, with the app's name (`APP_NAME`).
const SET_UP: &str = if cfg!(target_os = "ios") {
    "Set up ZRAZEFINE"
} else {
    "Set up Starling"
};
const STARTING: &str = if cfg!(target_os = "ios") {
    "Starting ZRAZEFINE"
} else {
    "Starting Starling"
};
fn duration(seconds: u64) -> String {
    if seconds >= 3600 {
        format!("{}h {:02}m", seconds / 3600, seconds / 60 % 60)
    } else {
        format!("{}m {:02}s", seconds / 60, seconds % 60)
    }
}

fn transfer_details(
    received: u64,
    remaining: u64,
    elapsed: std::time::Duration,
    stalled: bool,
) -> String {
    let mut details = format!("{} elapsed", duration(elapsed.as_secs()));
    if stalled {
        details.push_str(" · Waiting for the next file to finish");
    } else if received > 0 && elapsed.as_secs() >= 3 {
        let rate = received as f64 / elapsed.as_secs_f64();
        let remaining = duration((remaining as f64 / rate).ceil() as u64);
        details = format!(
            "{:.2} MB/s avg · {details} · ~{remaining} left",
            rate / 1_000_000.0
        );
    }
    details
}

/// What the step says: title, body, and the line under it.
fn texts(step: &Step) -> (&'static str, String, Option<String>) {
    match step {
        #[cfg(target_os = "android")]
        Step::Folder(stage) => {
            let [title, body, ..] = super::files_offer::texts(*stage);
            (title, body.into(), None)
        }
        #[cfg(target_os = "ios")]
        Step::Horizon(false) => (
            "Import existing data?",
            "Copy worlds and resource packs from your previous app. In Files, choose On My iPhone \
             (or iPad), select the previous app's folder, and tap Open."
                .into(),
            Some("Your original files will remain unchanged.".into()),
        ),
        #[cfg(target_os = "ios")]
        Step::Horizon(true) => (
            "Importing data",
            "Your worlds and resource packs are on their way: the note at the top says what each \
             one added. Tap Next when they are in."
                .into(),
            None,
        ),
        #[cfg(target_os = "android")]
        Step::Horizon(false) => (
            "Coming from Horizon Android?",
            "Horizon Android is part of Starling now: bring your worlds and resource packs over. \
             Close Horizon Android first, then, in the folder that opens, tap Use this folder and \
             Allow."
                .into(),
            Some("They are copied: Horizon Android keeps its own.".into()),
        ),
        #[cfg(target_os = "android")]
        Step::Horizon(true) => (
            "Coming from Horizon Android?",
            "Your worlds and resource packs are on their way: the note at the top says what each \
             one added. Tap Next when they are in."
                .into(),
            None,
        ),
        Step::Start => (SET_UP, tr("setup.intro"), None),
        Step::Offline => (
            "Are you sure?",
            "You will not be able to play on most servers! We highly recommend signing in with \
             Microsoft."
                .into(),
            None,
        ),
        Step::Talking(message) => (SET_UP, message.clone(), None),
        Step::AccountForm => (SET_UP, String::new(), None),
        Step::Code { link, .. } => (
            "Sign in with Microsoft",
            format!("On {link}, enter this code:"),
            Some(tr("waiting_browser")),
        ),
        Step::CheckingFiles => (
            "Checking game files",
            "Checking the version and asset list.".into(),
            None,
        ),
        Step::Download(progress) => (
            "Downloading the game",
            "From Mojang's servers, checked file by file.".into(),
            Some(if let Some(started) = progress.transfer_started {
                let stalled = progress
                    .last_transfer
                    .unwrap_or(started)
                    .elapsed()
                    .as_secs()
                    >= 15;
                let details = transfer_details(
                    progress.downloaded_bytes,
                    progress.bytes_total.saturating_sub(progress.bytes),
                    started.elapsed(),
                    stalled,
                );
                format!(
                    "{} of {} MB · {} of {} files\n{details}",
                    mb(progress.bytes),
                    mb(progress.bytes_total),
                    progress.files,
                    progress.files_total
                )
            } else {
                format!(
                    "Checking existing files · {} of {}",
                    progress.files, progress.files_total
                )
            }),
        ),
        // iOS runs no Java: the app carries the tables Java made, and the files come from the
        // download (preparer.rs).
        Step::Java(..) | Step::Unpacking if cfg!(target_os = "ios") => (
            "Preparing the game",
            "Laying out the game files on this phone.".into(),
            None,
        ),
        Step::Java(done, total, started) => (
            "Downloading Java",
            "Java is needed to prepare the game files on this device.".into(),
            started.map(|started| {
                format!(
                    "{} of {} MB\n{}",
                    mb(*done),
                    mb(*total),
                    transfer_details(*done, total.saturating_sub(*done), started.elapsed(), false)
                )
            }),
        ),
        Step::Unpacking => ("Preparing the game", "Unpacking Java.".into(), None),
        Step::Preparing(line) => (
            "Preparing the game",
            format!("This takes a few minutes. Keep {} open.", crate::APP_NAME),
            Some(line.clone()),
        ),
        #[cfg(target_os = "android")]
        Step::StartupScreen { error, .. } => (
            "Starling is ready",
            "Open the launcher or go straight to the game. Starling remembers your choice. Change it anytime in Settings > Launcher."
                .into(),
            error.clone(),
        ),
        Step::Done => (STARTING, "The game files are ready.".into(), None),
        Step::Failed(e) | Step::SignInFailed(e) => ("Something went wrong", e.clone(), None),
    }
}

/// The fraction done, for the bar.
fn fraction(step: &Step) -> Option<f32> {
    match step {
        Step::Download(progress) if progress.bytes_total > 0 => {
            Some((progress.bytes as f64 / progress.bytes_total as f64) as f32)
        }
        Step::Java(bytes, total, _) if *total > 0 => Some((*bytes as f64 / *total as f64) as f32),
        _ => None,
    }
}

/// The buttons, the main one first (drawn on the right).
fn buttons(step: &Step) -> Vec<(String, Action)> {
    let literal = |text: &str, action| (text.to_owned(), action);
    match step {
        #[cfg(target_os = "android")]
        Step::Folder(stage) => {
            let [_, _, primary, other] = super::files_offer::texts(*stage);
            vec![
                literal(primary, Action::Folder),
                literal(other, Action::FolderLater),
            ]
        }
        #[cfg(any(target_os = "android", target_os = "ios"))]
        Step::Horizon(false) => vec![
            literal("Bring them over", Action::Horizon),
            literal("Skip", Action::HorizonDone),
        ],
        #[cfg(any(target_os = "android", target_os = "ios"))]
        Step::Horizon(true) => vec![
            literal("Next", Action::HorizonDone),
            literal("Pick the folder again", Action::Horizon),
        ],
        #[cfg(target_os = "android")]
        Step::StartupScreen { .. } => vec![
            literal("Game", Action::FinishOnboarding(true)),
            literal("Launcher", Action::FinishOnboarding(false)),
        ],
        Step::Start => vec![
            (tr("setup.microsoft"), Action::SignIn),
            (tr("setup.ely_title"), Action::Ely),
            (tr("setup.offline_title"), Action::Offline),
            (tr("setup.import"), Action::Pick),
        ],
        Step::Offline => vec![
            (tr("setup.offline_title"), Action::PlayOffline),
            (tr("back"), Action::NotOffline),
        ],
        Step::Code { .. } => vec![
            (tr("open"), Action::OpenLink),
            (tr("copy"), Action::CopyCode),
            (tr("cancel"), Action::CancelSignIn),
        ],
        Step::Talking(_) => vec![(tr("cancel"), Action::CancelSignIn)],
        Step::Failed(_) => vec![
            literal("Try again", Action::Retry),
            (tr("setup.import"), Action::Pick),
        ],
        Step::SignInFailed(_) => vec![
            literal("Try again", Action::Retry),
            (tr("back"), Action::AccountBack),
            (tr("setup.offline_title"), Action::Offline),
        ],
        step if waiting(step) && cfg!(target_os = "ios") => Vec::new(),
        step if waiting(step) => vec![
            #[cfg(not(target_os = "ios"))]
            literal("Go fishing", Action::Fish),
            literal("Settings", Action::Settings),
        ],
        _ => Vec::new(),
    }
}
fn tr(key: &str) -> String {
    horizon_client::lang::get(&format!("starling.account.{key}"))
}

/// Words of `text` in lines no wider than `max` dp; a word wider than that (a path) is cut where
/// it reaches the edge.
fn wrap(ui: &Ui<'_>, size: f32, text: &str, max: f32) -> Vec<String> {
    let mut lines = Vec::new();
    for paragraph in text.lines() {
        let mut line = String::new();
        let mut words = Vec::new();
        for word in paragraph.split(' ') {
            let mut piece = String::new();
            for ch in word.chars() {
                piece.push(ch);
                if piece.chars().count() > 1 && ui.measure(Face::Regular, size, &piece) > max {
                    piece.pop();
                    words.push(std::mem::replace(&mut piece, ch.to_string()));
                }
            }
            words.push(piece);
        }
        for word in &words {
            let next = if line.is_empty() {
                word.to_owned()
            } else {
                format!("{line} {word}")
            };
            if !line.is_empty() && ui.measure(Face::Regular, size, &next) > max {
                lines.push(std::mem::replace(&mut line, word.to_owned()));
            } else {
                line = next;
            }
        }
        lines.push(line);
    }
    lines
}


fn launcher_glass(ui:&mut Ui,r:[f32;4],radius:f32,fill:u32,edge:u32){
    let [x,y,w,h]=r;
    ui.rounded(x,y+2.,w,h,radius,color::hex(0x8197bd,35));
    ui.rounded(x,y,w,h,radius,fill);
    ui.border(x,y,w,h,radius,edge);
}

// Cover-crop the approved static image and clip each horizontal strip to its rounded frame.
fn launcher_picture(ui:&mut Ui,name:&str,r:[f32;4],radius:f32){
    let Some(src)=ui.atlas.sprites.get(name).copied() else{return};
    let [x,y,w,h]=r;
    if w<=0.||h<=0. {return}
    let mut uv=src;
    let ratio=src.w as f32/src.h.max(1) as f32;
    let target=w/h;
    if ratio>target {
        let inset=(uv.u1-uv.u0)*(1.-target/ratio)/2.;
        uv.u0+=inset;uv.u1-=inset;
    }else{
        let inset=(uv.v1-uv.v0)*(1.-ratio/target)/2.;
        uv.v0+=inset;uv.v1-=inset;
    }
    let k=ui.density/ui.batch.scale;
    let n=(h*k).ceil().clamp(1.,600.) as usize;
    let rad=radius.min(w/2.).min(h/2.);
    for i in 0..n {
        let y0=h*i as f32/n as f32;
        let y1=h*(i+1) as f32/n as f32;
        let m=(y0+y1)/2.;
        let dy=(rad-m.min(h-m)).max(0.);
        let inset=rad-(rad*rad-dy*dy).max(0.).sqrt();
        let mut part=uv;
        part.u0=uv.u0+(uv.u1-uv.u0)*inset/w;
        part.u1=uv.u1-(uv.u1-uv.u0)*inset/w;
        part.v0=uv.v0+(uv.v1-uv.v0)*y0/h;
        part.v1=uv.v0+(uv.v1-uv.v0)*y1/h;
        ui.batch.rect_uv((x+inset)*k,(y+y0)*k,(w-2.*inset)*k,(y1-y0)*k,part,u32::MAX);
    }
}

// Simple vector line icons. Avoid font-dependent emoji, and align to the exact centre.
fn launcher_icon(ui:&mut Ui,id:u8,x:f32,y:f32,u:f32,c:u32){
    let mut line=|a:[f32;2],b:[f32;2]|{
        let len=((a[0]-b[0]).hypot(a[1]-b[1])*2.).ceil().max(1.) as usize;
        for i in 0..=len{
            let t=i as f32/len as f32;
            ui.rounded(x+(a[0]+(b[0]-a[0])*t)*u-0.9*u,y+(a[1]+(b[1]-a[1])*t)*u-0.9*u,1.8*u,1.8*u,0.9*u,c);
        }
    };
    match id {
        0=>{for (a,b) in [([-10.,-6.],[-10.,8.]),([-10.,8.],[10.,8.]),([10.,8.],[10.,-5.]),([10.,-5.],[0.,-5.]),([0.,-5.],[-3.,-9.]),([-3.,-9.],[-10.,-9.]),([-10.,-9.],[-10.,-6.])]{line(a,b);}},
        1=>{for(a,b)in[([-10.,-4.],[-12.,7.]),([-12.,7.],[-6.,8.]),([-6.,8.],[-3.,4.]),([-3.,4.],[3.,4.]),([3.,4.],[6.,8.]),([6.,8.],[12.,7.]),([12.,7.],[10.,-4.]),([10.,-4.],[-10.,-4.]),([-8.,0.],[-2.,0.]),([-5.,-3.],[-5.,3.]),([5.,0.],[8.,0.])]{line(a,b);}},
        3=>{for(a,b)in[([-11.,0.],[0.,-10.]),([0.,-10.],[11.,0.]),([8.,-2.],[8.,10.]),([8.,10.],[3.,10.]),([3.,10.],[3.,3.]),([3.,3.],[-3.,3.]),([-3.,3.],[-3.,10.]),([-3.,10.],[-8.,10.]),([-8.,10.],[-8.,-2.])]{line(a,b);}},
        4=>{drop(line);ui.border(x-4.*u,y-11.*u,8.*u,8.*u,4.*u,c);ui.border(x-9.*u,y,18.*u,10.*u,5.*u,c);},
        2=>{drop(line);ui.border(x-10.*u,y-10.*u,20.*u,20.*u,10.*u,c);ui.rounded(x-1.*u,y-5.*u,2.*u,2.*u,1.*u,c);ui.rounded(x-1.*u,y-1.*u,2.*u,7.*u,1.*u,c);},
        _=>{drop(line);ui.border(x-9.*u,y-9.*u,18.*u,18.*u,6.*u,c);ui.border(x-3.*u,y-3.*u,6.*u,6.*u,3.*u,c);}
    }
}

impl Loading {
    /// Every frame on the setup: a saved sign-in renewed, the download after a sign-in, the
    /// preparing once the files are there, and the game loaded once they are prepared.
    pub(super) fn poll_setup(&mut self) {
        self.setup.fishing.update(Instant::now());
        if self.setup.form.as_mut().is_some_and(Form::poll) {
            self.setup_action(Action::SubmitForm);
        }
        // iOS: the window's keyboard while a field of the account form has the focus (Android's
        // text editor shows its own).
        #[cfg(target_os = "ios")]
        {
            let typing = self.setup.form.as_ref().is_some_and(Form::typing);
            if typing != self.setup.form_keyboard
                && let Some(window) = &self.window
            {
                window.set_ime_allowed(typing);
                self.setup.form_keyboard = typing;
            }
        }
        if self.setup.offline_saved && matches!(accounts::state(), State::OfflineProfile(_)) {
            self.setup.offline_saved = false;
            if !self.launcher_active() || self.setup.launcher_download {
                accounts::download_files();
            }
        }
        if cfg!(target_os = "ios")
            && self.setup.launcher_flow
            && !self.setup.launcher_download
            && self.setup.form.is_none()
            && !self.setup.offline_asked
            && matches!(accounts::state(), State::SignedIn(_) | State::OfflineProfile(_))
        {
            self.setup.launcher_flow = false;
        }
        // The fishing's sounds, on an output of its own: the game's sounds are not there yet.
        if self.audio.is_none() && self.setup.pond.get().is_some() {
            let mut audio = Audio::with_registry(
                &horizon_assets::resource_source::ResourceSource::directory(
                    self.vanilla_root.clone(),
                ),
                Default::default(),
            );
            audio.master = self.settings.master_volume;
            self.audio = Some(audio);
        }
        for sound in self.setup.fishing.take_sounds() {
            if let Some(audio) = &mut self.audio {
                audio.play_samples(sound.samples(), fishing::RATE, 0.3);
            }
        }
        if !self.setup.resumed {
            self.setup.resumed = true;
            accounts::resume();
        }
        if cfg!(target_os = "ios") && self.failure.is_none() {
            return;
        }
        // The menus in the skin the app carries: their own resources are what is missing.
        if !self.setup.skinned {
            self.setup.skinned = true;
            self.setup.skin = std::thread::Builder::new()
                .name("setup-skin".into())
                .spawn(|| {
                    let root = preparer::skin()?;
                    let source =
                        horizon_assets::resource_source::ResourceSource::directory(root.clone());
                    Some((root, UiResources::load(&source).map_err(|e| e.to_string())))
                })
                .inspect_err(|e| log::warn!("Horizon: the setup's skin did not start: {e}"))
                .ok();
        }
        if self.setup.skin.as_ref().is_some_and(|h| h.is_finished())
            && let Some(handle) = self.setup.skin.take()
        {
            match handle.join() {
                Ok(Some((root, Ok(gui)))) => self.set_ui(gui, root),
                Ok(Some((_, Err(e)))) => log::warn!("Horizon: the setup's skin did not load: {e}"),
                Ok(None) => {}
                Err(_) => log::warn!("Horizon: the setup's skin load panicked"),
            }
        }
        if preparer::stage() == Stage::Done {
            self.setup.prepared = true;
            self.setup.launcher_flow = false;
            self.setup.launcher_download = false;
            self.setup.launcher_page = 0;
            preparer::clear();
            // The game opens its sound output with the sounds just prepared.
            self.audio = None;
            match self.retry() {
                Ok(()) => self.setup.starting = !self.launcher_active(),
                Err(e) => self.failure = Some(e.to_string()),
            }
            return;
        }
        if preparer::running() {
            return;
        }
        if self.launcher_active() && !self.setup.launcher_download {
            return;
        }
        match (accounts::files(), accounts::state()) {
            (Files::Ready, _) if preparer::stage() == Stage::Idle && !self.setup.prepared => {
                preparer::start(self.vanilla_root.clone());
            }
            (Files::Missing, State::SignedIn(_))
                if !self.setup.cancelled && self.setup.form.is_none() =>
            {
                accounts::download_files()
            }
            _ => {}
        }
    }

    pub(super) fn launcher_active(&self) -> bool {
        cfg!(target_os = "ios")
            && !self.setup.launcher_play
            && self.menu.pending.is_none()
            && self.options.as_ref().is_some_and(|o| !o.offscreen)
    }

    pub(super) fn launcher_flow(&self) -> bool {
        // Account forms still use the original keyboard and authentication flow.
        // Transfer progress belongs to the launcher's Game files page.
        self.setup.launcher_flow && !(self.setup.launcher_download
            && self.setup.form.is_none() && !self.setup.offline_asked
            && (matches!(accounts::state(), State::SignedIn(_) | State::OfflineProfile(_))
                || !matches!(accounts::files(), Files::Missing)
                || preparer::running()))
    }

    fn launcher_ready(&self) -> bool {
        self.failure.is_none() && self.vanilla_root.join("horizon-resources.json").is_file()
    }

    pub(super) fn draw_launcher(&self, batch: &mut HudBatch) {
        let atlas = self.gui.as_ref().map_or(&self.boot, |gui| &gui.atlas);
        let mut ui = Ui::new(atlas, batch, (-1., -1.));
        let (w, h) = (ui.w, ui.h);
        let ru = self.settings.language.starts_with("ru");
        let tr = |en: &'static str, ru_text: &'static str| if ru { ru_text } else { en };
        let wide = w > h * 1.15;
        let u = (w / if wide { 1000. } else { 390. }).min(h / if wide { 680. } else { 755. }).clamp(0.35, 3.);
        let width = (w - 36. * u).min(if wide { 1250. * u } else { 440. * u });
        let x = (w - width) / 2.;
        let top = 43. * u;
        let ink = color::hex(0x151f36, 255);
        let muted = color::hex(0x455572, 255);
        let blue = color::hex(0x376dc9, 255);
        let glass = color::hex(0xffffff, 142);
        let edge = color::hex(0xffffff, 235);
        let selected = color::hex(0xb9d3f7, 235);
        let hits = std::cell::RefCell::new(Vec::new());
        self.setup.launcher_scroll_view.set([0.;4]);
        self.setup.launcher_scroll_max.set(0.);
        // Lightweight, deterministic frosted background on iOS 15, with no live game behind it.
        for i in 0..48 {
            let t = i as f32 / 47.;
            let r = (237. - 38. * t) as u32;
            let g = (241. - 29. * t) as u32;
            let b = (251. - 10. * t) as u32;
            ui.fill(0., h * i as f32 / 48., w, h / 48. + 1., color::hex((r << 16) | (g << 8) | b, 255));
        }
        let now = Instant::now();
        let since = self.setup.launcher_since.get().unwrap_or_else(|| {
            self.setup.launcher_since.set(Some(now));
            now
        });
        let elapsed = now.duration_since(since).as_secs_f32();
        if elapsed < 1.25 {
            let alpha = (elapsed / 0.4).min(1.).min(((1.25 - elapsed) / 0.4).max(0.));
            ui.text_centered(Face::Semibold, 38. * u, w / 2., h / 2. - 19. * u, color::with_alpha(ink, alpha), "ZRAZEFINE");
            ui.finish();
            self.setup.launcher_buttons.borrow_mut().clear();
            return;
        }
        let button = |ui: &mut Ui, r: [f32;4], label: &str, action: Action, active: bool| {
            launcher_glass(ui, r, 18. * u, if active { selected } else { glass }, edge);
            ui.text_centered(Face::Semibold, 15. * u, r[0] + r[2]/2., r[1] + (r[3]-15.*u)/2., ink, label);
            hits.borrow_mut().push((r,action));
        };
        let page = self.setup.launcher_page;
        let nav_y = h - 77. * u;
        let body_y = top + 65. * u;
        if page == 0 {
            launcher_picture(&mut ui,"zrazefine/mark",[x,top,53.*u,53.*u],14.*u);
            ui.text(Face::Semibold, 25.*u, x+65.*u, top+2.*u, ink, "ZRAZEFINE");
            ui.text(Face::Regular, 14.*u, x+65.*u, top+32.*u, muted, "Rust Edition");
            let initial = match accounts::state() {
                State::SignedIn(a) => a.name.chars().next(),
                State::OfflineProfile(name) => name.chars().next(),
                _ => None,
            }.unwrap_or('?').to_uppercase().collect::<String>();
            button(&mut ui,[x+width-49.*u,top,49.*u,49.*u],&initial,Action::LauncherProfile,false);
            let hero_y = body_y + 4.*u;
            let hero_h = if wide { 282.*u } else { 184.*u };
            let hero = [x,hero_y,width,hero_h];
            ui.rounded(x,hero_y,width,hero_h,24.*u,color::hex(0xc5d5e8,255));
            launcher_picture(&mut ui,"zrazefine/hero",hero,24.*u);
            ui.border(x,hero_y,width,hero_h,24.*u,edge);
            let dots = [x+width-49.*u,hero_y+12.*u,37.*u,37.*u];
            launcher_glass(&mut ui,dots,15.*u,glass,edge);
            for k in 0..3 {
                ui.rounded(dots[0]+dots[2]/2.+(k as f32-1.)*5.2*u-1.6*u,dots[1]+dots[3]/2.-1.6*u,3.2*u,3.2*u,1.6*u,ink);
            }
            hits.borrow_mut().push((dots,Action::LauncherMore));
            let ready = self.launcher_ready();
            let play = [x+15.*u,hero_y+hero_h-67.*u,if wide {250.*u} else {width-30.*u},52.*u];
            launcher_glass(&mut ui,play,26.*u,color::hex(0xffffff,181),edge);
            ui.text_centered(Face::Semibold,23.*u,play[0]+play[2]/2.,play[1]+14.*u,ink,if ready {tr("Play","Играть")} else {tr("Download","Скачать")});
            hits.borrow_mut().push((play,if ready {Action::LauncherPlay} else {Action::LauncherFiles}));
            let sy = hero_y + hero_h + 12.*u;
            let gap = 9.*u;
            let cw = if wide {(width-2.*gap)/3.} else {width};
            let ch = if wide {71.*u} else {59.*u};
            for (i,(title,detail,action,ic)) in [
                (tr("Game files","Файлы игры"),tr("Download and verify","Скачивание и проверка файлов"),Action::LauncherFiles,0),
                (tr("Controls","Управление"),tr("Buttons and aiming","Настройка кнопок и прицеливания"),Action::LauncherControls,1),
                (tr("Information","Информация"),tr("GitHub, updates, about","GitHub, обновления, о проекте"),Action::LauncherAbout,2),
            ].into_iter().enumerate() {
                let r=[if wide {x+i as f32*(cw+gap)} else {x},if wide {sy} else {sy+i as f32*(ch+gap)},cw,ch];
                launcher_glass(&mut ui,r,19.*u,glass,edge);
                launcher_icon(&mut ui,ic,r[0]+25.*u,r[1]+r[3]/2.,u,ink);
                ui.text(Face::Semibold,16.*u,r[0]+58.*u,r[1]+10.*u,ink,title);
                ui.text(Face::Regular,11.5*u,r[0]+58.*u,r[1]+33.*u,muted,detail);
                ui.text_centered(Face::Regular,22.*u,r[0]+r[2]-22.*u,r[1]+18.*u,ink,"›");
                hits.borrow_mut().push((r,action));
            }
            let ver_y = sy + if wide {ch+12.*u} else {3.*ch+2.*gap+12.*u};
            ui.text_centered(Face::Regular,12.5*u,w/2.,ver_y,muted,"Rust Edition · 26.3");
        } else {
            button(&mut ui,[x,top,40.*u,40.*u],"‹",Action::LauncherHome,false);
            let heading = match page {
                1 => tr("Profile","Профиль"),
                2 => tr("Settings","Настройки"),
                3 => tr("Game files","Файлы игры"),
                4 => tr("Information","Информация"),
                _ => tr("Game content","Содержимое игры"),
            };
            ui.text(Face::Semibold,26.*u,x+52.*u,top,ink,heading);
            if page == 2 {
                ui.text(Face::Regular,12.*u,x+52.*u,top+31.*u,muted,"ZRAZEFINE Control Hub");
                let system = if self.settings.touch.control_style == horizon_client::android_controls::ControlStyle::Mcpe {"MCPE Controls"} else {"GoyControl"};
                if wide {
                    button(&mut ui,[x+width-165.*u,top,165.*u,39.*u],system,Action::LauncherSystem,false);
                }
                let tabs=[tr("Recommended","Рекоменд."),tr("Controls","Управление"),tr("Aiming","Прицеливание"),tr("Buttons","Кнопки"),tr("Advanced","Расшир.")];
                let side=if wide {210.*u} else {0.};
                let tabs_y=body_y;
                if wide {
                    for (i,label) in tabs.into_iter().enumerate() {
                        button(&mut ui,[x,tabs_y+i as f32*49.*u,side-10.*u,43.*u],label,Action::LauncherTab(i as u8),self.setup.launcher_tab==i as u8);
                    }
                } else {
                    launcher_glass(&mut ui,[x,tabs_y,width,58.*u],18.*u,glass,edge);
                    let tw=width/5.;
                    for (i,label) in tabs.into_iter().enumerate() {
                        let r=[x+i as f32*tw+3.*u,tabs_y+4.*u,tw-6.*u,50.*u];
                        if self.setup.launcher_tab==i as u8 {
                            launcher_glass(&mut ui,r,13.*u,selected,edge);
                        }
                        launcher_icon(&mut ui,3+i as u8,r[0]+r[2]/2.,r[1]+16.*u,0.7*u,ink);
                        ui.text_centered(Face::Semibold,8.5*u,r[0]+r[2]/2.,r[1]+32.*u,ink,label);
                        hits.borrow_mut().push((r,Action::LauncherTab(i as u8)));
                    }
                }
                let cx=x+side;
                let cy=if wide {body_y} else {body_y+69.*u};
                let cw=width-side;
                let bottom=nav_y-10.*u;
                let viewport=[cx,cy,cw,(bottom-cy).max(1.)];
                self.setup.launcher_scroll_view.set(viewport);
                let scroll=self.setup.launcher_scroll.get();
                let start=ui.batch.vertices.len();
                let mut y=cy-scroll;
                let st=&self.settings.touch;
                let mut row_hits=Vec::new();
                // Rows use the saved touch settings, not demo values. Complex editors keep
                // their existing implementation until their full launcher equivalent exists.
                let mut row=|ui:&mut Ui,label:&str,detail:&str,kind:u8,val:f32,action:Action| {
                    let hh=if kind==2 {76.*u} else if detail.is_empty(){49.*u}else{63.*u};
                    let r=[cx,y,cw-8.*u,hh];
                    launcher_glass(ui,r,15.*u,glass,edge);
                    let font=if ui.measure(Face::Semibold,15.*u,label)>r[2]-98.*u {12.*u}else{15.*u};
                    ui.text(Face::Semibold,font,r[0]+13.*u,y+10.*u,ink,label);
                    if !detail.is_empty() && kind!=2 {
                        ui.text(Face::Regular,11.*u,r[0]+13.*u,y+32.*u,muted,detail);
                    }
                    if kind==1 {
                        let sx=r[0]+r[2]-51.*u; let sy=y+(hh-24.*u)/2.;
                        ui.rounded(sx,sy,40.*u,24.*u,12.*u,if val>0.5 {blue}else{color::hex(0xa6b3ca,255)});
                        ui.rounded(sx+if val>0.5 {18.*u}else{2.*u},sy+2.*u,20.*u,20.*u,10.*u,color::hex(0xffffff,255));
                        row_hits.push((r,action));
                    } else if kind==2 {
                        let value=detail;
                        ui.text_centered(Face::Medium,11.*u,r[0]+r[2]-39.*u,y+11.*u,muted,value);
                        let bar=[r[0]+17.*u,y+43.*u,r[2]-34.*u,7.*u];
                        ui.rounded(bar[0],bar[1],bar[2],bar[3],3.5*u,color::hex(0xb4c0d8,255));
                        let filled=bar[2]*val.clamp(0.,1.);
                        ui.rounded(bar[0],bar[1],filled,bar[3],3.5*u,blue);
                        ui.rounded(bar[0]+filled-7.*u,bar[1]-3.5*u,14.*u,14.*u,7.*u,color::hex(0xffffff,255));
                        row_hits.push(([bar[0],bar[1]-14.*u,bar[2],35.*u],action));
                    } else {
                        ui.text_centered(Face::Regular,20.*u,r[0]+r[2]-19.*u,y+12.*u,ink,"›");
                        row_hits.push((r,action));
                    }
                    y+=hh+8.*u;
                };
                let percent=|v:f32| format!("{:.0}%",v*100.);
                match self.setup.launcher_tab {
                    0=>{
                        row(&mut ui,tr("3D resolution scale","Масштаб 3D-разрешения"),&format!("{}%",self.settings.horizon.resolution_scale),2,(self.settings.horizon.resolution_scale as f32-25.)/75.,Action::LauncherSlider(0));
                        row(&mut ui,tr("Touch look sensitivity","Чувствительность обзора"),&percent(st.sensitivity),2,(st.sensitivity-0.1)/2.9,Action::LauncherSlider(1));
                        row(&mut ui,tr("Virtual mouse button","Виртуальная мышь"),tr("Pointer in menus and inventory","Указатель в меню и инвентаре"),1,st.virtual_mouse_enabled as u8 as f32,Action::LauncherToggle(0));
                        row(&mut ui,tr("Keyboard button","Кнопка клавиатуры"),"",1,st.keyboard_button as u8 as f32,Action::LauncherToggle(1));
                        row(&mut ui,tr("Virtual mouse speed","Скорость виртуальной мыши"),&percent(st.virtual_mouse_sensitivity),2,(st.virtual_mouse_sensitivity-0.25)/2.75,Action::LauncherSlider(2));
                        row(&mut ui,tr("Control system","Система управления"),system,0,0.,Action::LauncherSystem);
                        row(&mut ui,tr("Customize controls","Настроить раскладку"),tr("Existing layout editor","Редактор раскладки"),0,0.,Action::LauncherEditor);
                        row(&mut ui,tr("Game animations","Игровые анимации"),"",1,(!st.disable_game_animations) as u8 as f32,Action::LauncherToggle(2));
                        row(&mut ui,tr("Pause in background","Пауза в фоне"),"",1,self.settings.file.bool("pauseOnLostFocus") as u8 as f32,Action::LauncherToggle(3));
                    },
                    1=>{
                        row(&mut ui,tr("Control system","Система управления"),system,0,0.,Action::LauncherSystem);
                        row(&mut ui,tr("Customize controls","Настроить раскладку"),"",0,0.,Action::LauncherEditor);
                        row(&mut ui,tr("Control presets","Профили управления"),&st.preset_name,0,0.,Action::LauncherPresets);
                        row(&mut ui,tr("Touch look sensitivity","Чувствительность обзора"),&percent(st.sensitivity),2,(st.sensitivity-0.1)/2.9,Action::LauncherSlider(1));
                        row(&mut ui,tr("Virtual mouse button","Виртуальная мышь"),"",1,st.virtual_mouse_enabled as u8 as f32,Action::LauncherToggle(0));
                        row(&mut ui,tr("Invert Y-axis","Инверсия оси Y"),"",1,st.invert_y as u8 as f32,Action::LauncherToggle(4));
                        row(&mut ui,tr("Split touch","Раздельное управление"),"",1,st.split_controls as u8 as f32,Action::LauncherToggle(5));
                        row(&mut ui,tr("Analog movement","Аналоговое движение"),"",1,st.analog_movement as u8 as f32,Action::LauncherToggle(6));
                        row(&mut ui,tr("Interaction look","Обзор при взаимодействии"),"",1,st.attack_button_look as u8 as f32,Action::LauncherToggle(7));
                    },
                    2=>{
                        row(&mut ui,tr("Movement & aim mode","Режим движения и обзора"),"",0,0.,Action::LauncherToggle(8));
                        row(&mut ui,tr("Joystick active zone","Зона джойстика"),"",0,0.,Action::LauncherToggle(9));
                        row(&mut ui,tr("Virtual mouse button","Виртуальная мышь"),"",1,st.virtual_mouse_enabled as u8 as f32,Action::LauncherToggle(0));
                        row(&mut ui,tr("Virtual mouse speed","Скорость мыши"),&percent(st.virtual_mouse_sensitivity),2,(st.virtual_mouse_sensitivity-0.25)/2.75,Action::LauncherSlider(2));
                        row(&mut ui,tr("Pointer size","Размер указателя"),&percent(st.virtual_mouse_pointer_scale),2,(st.virtual_mouse_pointer_scale-0.5)/1.5,Action::LauncherSlider(3));
                        row(&mut ui,tr("Gyroscope aiming","Гироскоп"),"",1,st.gyroscope as u8 as f32,Action::LauncherToggle(10));
                        row(&mut ui,tr("Gyroscope sensitivity","Чувствительность гироскопа"),&percent(st.gyro_sensitivity),2,(st.gyro_sensitivity-0.1)/2.9,Action::LauncherSlider(4));
                    },
                    3=>{
                        let [lo,hi]=horizon_client::android_controls::pocket::SLOT_MM_RANGE;
                        row(&mut ui,tr("Hotbar size","Размер хотбара"),&format!("{:.1} mm",st.hotbar_mm),2,(st.hotbar_mm-lo)/(hi-lo),Action::LauncherSlider(5));
                        row(&mut ui,tr("Reset sizes","Сбросить размеры"),"",0,0.,Action::LauncherToggle(11));
                        row(&mut ui,tr("Hotbar magnifier","Увеличение слота"),"",1,st.hotbar_magnifier as u8 as f32,Action::LauncherToggle(12));
                        row(&mut ui,tr("Offhand button","Кнопка второй руки"),"",1,st.offhand_button as u8 as f32,Action::LauncherToggle(13));
                        row(&mut ui,tr("Shield button","Кнопка щита"),"",1,st.shield_button as u8 as f32,Action::LauncherToggle(14));
                        row(&mut ui,tr("Global button scale","Масштаб кнопок"),&percent(st.button_scale),2,(st.button_scale-0.5)/1.5,Action::LauncherSlider(6));
                        row(&mut ui,tr("Left-handed layout","Режим для левши"),"",1,st.left_handed as u8 as f32,Action::LauncherToggle(15));
                        row(&mut ui,tr("Toggle sprint","Переключение бега"),"",1,st.sprint_toggle as u8 as f32,Action::LauncherToggle(16));
                        row(&mut ui,tr("Inventory walk controls","Движение в инвентаре"),"",1,st.inventory_controls as u8 as f32,Action::LauncherToggle(17));
                    },
                    _=>{
                        row(&mut ui,tr("UI vibration","Вибрация интерфейса"),"",1,st.ui_vibrate as u8 as f32,Action::LauncherToggle(18));
                        row(&mut ui,tr("Gameplay vibration","Игровая вибрация"),"",1,st.vibrate as u8 as f32,Action::LauncherToggle(19));
                        row(&mut ui,tr("Auto-jump","Автопрыжок"),"",1,st.auto_jump as u8 as f32,Action::LauncherToggle(20));
                        row(&mut ui,tr("Standard button visibility","Стандартная видимость кнопок"),tr("Reset visibility flags","Сбросить флаги видимости"),0,0.,Action::LauncherToggle(21));
                        row(&mut ui,tr("Custom buttons","Пользовательские кнопки"),"",0,0.,Action::LauncherEditor);
                        row(&mut ui,tr("Diagnostics","Диагностика"),"",0,0.,Action::Diagnostics);
                    }
                }
                drop(row);
                let total=(y-cy+scroll).max(0.);
                let max=(total-viewport[3]).max(0.);
                self.setup.launcher_scroll_max.set(max);
                self.setup.launcher_scroll.set(scroll.clamp(0.,max));
                let k=ui.density/ui.batch.scale;
                ui.batch.clip_since(start,cx*k,cy*k,(cx+cw)*k,bottom*k);
                for (mut r,action) in row_hits {
                    let top=r[1].max(cy); let end=(r[1]+r[3]).min(bottom);
                    if end>top {r[1]=top;r[3]=end-top;hits.borrow_mut().push((r,action));}
                }
                if max>0. {
                    let thumb=(viewport[3]*viewport[3]/total).max(24.*u);
                    let offset=(viewport[3]-thumb)*(scroll/max).clamp(0.,1.);
                    ui.rounded(cx+cw-3.*u,cy+offset,2.5*u,thumb,1.25*u,color::hex(0x768cae,180));
                }
            } else {
                let mut y=body_y+9.*u;
                if page==1 {
                    let name=match accounts::state(){State::SignedIn(a)=>a.name,State::OfflineProfile(name)=>name,_=>tr("No profile selected","Профиль не выбран").into()};
                    launcher_glass(&mut ui,[x,y,width,76.*u],20.*u,glass,edge);
                    launcher_icon(&mut ui,4,x+31.*u,y+37.*u,1.2*u,ink);
                    ui.text(Face::Semibold,20.*u,x+65.*u,y+13.*u,ink,&name);
                    ui.text(Face::Regular,12.*u,x+65.*u,y+43.*u,muted,tr("Current profile","Текущий профиль"));
                    y+=87.*u;
                    for (label,action) in [("Microsoft",Action::SignIn),("Ely.by",Action::Ely),(tr("Offline profile","Оффлайн-профиль"),Action::Offline),(tr("Import data","Импорт данных"),Action::LauncherImport)]{
                        button(&mut ui,[x,y,width,49.*u],label,action,false);y+=58.*u;
                    }
                } else if page==3 {
                    let ch=if wide {218.*u}else{210.*u};
                    launcher_glass(&mut ui,[x,y,width,ch],20.*u,glass,edge);
                    launcher_picture(&mut ui,"zrazefine/mark",[x+16.*u,y+15.*u,42.*u,42.*u],12.*u);
                    ui.text(Face::Semibold,19.*u,x+70.*u,y+17.*u,ink,"Rust Edition · 26.3");
                    let stage=preparer::stage();
                    let files=accounts::files();
                    let (status,progress,detail)=match &files {
                        Files::Downloading(p)=>(tr("Downloading the game","Скачивание файлов"),Some(if p.bytes_total==0{0.}else{p.bytes as f32/p.bytes_total as f32}),format!("{} / {} MB · {} / {} files",mb(p.bytes),mb(p.bytes_total),p.files,p.files_total)),
                        Files::Checking=>(tr("Checking files","Проверка файлов"),Some(0.),String::new()),
                        Files::Failed(e)=>(tr("Download failed","Ошибка скачивания"),None,e.chars().take(78).collect()),
                        _ if matches!(&stage,Stage::Failed(_))=>(tr("Preparation failed","Ошибка подготовки"),None,String::new()),
                        _ if self.setup.launcher_download && (preparer::running() || matches!(&files,Files::Ready))=>(tr("Preparing game files","Подготовка файлов игры"),Some(1.),String::new()),
                        _ if self.launcher_ready()=>(tr("Installed","Установлено"),None,tr("Game files are available","Файлы игры доступны").into()),
                        _=>(tr("Not installed","Не установлено"),None,tr("Download the required files","Скачайте необходимые файлы").into()),
                    };
                    ui.text(Face::Semibold,17.*u,x+16.*u,y+70.*u,ink,status);
                    if let Some(v)=progress {
                        let bar=[x+16.*u,y+104.*u,width-32.*u,9.*u];
                        ui.rounded(bar[0],bar[1],bar[2],bar[3],4.5*u,color::hex(0xb0c0db,255));
                        ui.rounded(bar[0],bar[1],bar[2]*v.clamp(0.,1.),bar[3],4.5*u,blue);
                        ui.text(Face::Medium,13.*u,x+16.*u,y+122.*u,ink,&format!("{:.0}%",v*100.));
                    }
                    for (i,line) in wrap(&ui,12.*u,&detail,width-32.*u).iter().take(2).enumerate(){
                        ui.text(Face::Regular,12.*u,x+16.*u,y+148.*u+i as f32*15.*u,muted,line);
                    }
                    y+=ch+12.*u;
                    let busy=matches!(&files,Files::Checking|Files::Downloading(_))||preparer::running();
                    if !busy {
                        let action=if self.setup.launcher_download && (matches!(&stage,Stage::Failed(_))||matches!(&files,Files::Failed(_))) {Action::Retry}else if self.launcher_ready(){Action::LauncherVerify}else{Action::LauncherDownload};
                        button(&mut ui,[x,y,width,51.*u],if action==Action::Retry{tr("Retry","Повторить")}else if self.launcher_ready(){tr("Verify downloaded files","Проверить файлы")}else{tr("Download","Скачать")},action,false);
                        y+=60.*u;
                    }
                    button(&mut ui,[x,y,width,49.*u],tr("Import prepared files","Импорт готовых файлов"),Action::Pick,false);
                } else if page==4 {
                    launcher_glass(&mut ui,[x,y,width,145.*u],20.*u,glass,edge);
                    launcher_picture(&mut ui,"zrazefine/mark",[x+width/2.-28.*u,y+10.*u,56.*u,56.*u],14.*u);
                    ui.text_centered(Face::Semibold,22.*u,x+width/2.,y+75.*u,ink,"ZRAZEFINE");
                    ui.text_centered(Face::Regular,12.*u,x+width/2.,y+106.*u,muted,option_env!("ZRAZEFINE_RELEASE_LABEL").unwrap_or("1.0.0"));
                    y+=157.*u;
                    for (label,action) in [("GitHub",Action::LauncherLink(0)),("YouTube",Action::LauncherLink(2)),("Telegram",Action::LauncherLink(1)),(tr("Updates","Обновления"),Action::LauncherLink(3)),(tr("Diagnostics","Диагностика"),Action::Diagnostics)] {
                        button(&mut ui,[x,y,width,48.*u],label,action,false);y+=55.*u;
                    }
                } else {
                    for (label,action) in [(tr("Mods","Моды"),Action::LauncherMods),(tr("Resource packs","Ресурс-паки"),Action::LauncherPacks),(tr("Language","Язык"),Action::LauncherLanguage),(tr("Import data","Импорт данных"),Action::LauncherImport),(tr("Diagnostics","Диагностика"),Action::Diagnostics)] {
                        button(&mut ui,[x,y,width,49.*u],label,action,false);y+=58.*u;
                    }
                }
            }
        }
        let nav=[x,nav_y,width,62.*u];
        launcher_glass(&mut ui,nav,31.*u,color::hex(0xffffff,166),edge);
        let nw=width/3.;
        for (i,(label,action,ic)) in [(tr("Home","Главная"),Action::LauncherHome,3),(tr("Profile","Профиль"),Action::LauncherProfile,4),(tr("Settings","Настройки"),Action::LauncherSettings,5)].into_iter().enumerate() {
            let r=[x+i as f32*nw+5.*u,nav_y+5.*u,nw-10.*u,52.*u];
            let active=page==i as u8 || (i==0 && page>=3);
            if active {launcher_glass(&mut ui,r,26.*u,selected,edge);}
            launcher_icon(&mut ui,ic,r[0]+r[2]/2.,r[1]+17.*u,0.85*u,if active {blue}else{ink});
            ui.text_centered(Face::Semibold,11.*u,r[0]+r[2]/2.,r[1]+34.*u,ink,label);
            hits.borrow_mut().push((r,action));
        }
        ui.finish();
        *self.setup.launcher_buttons.borrow_mut() = hits.into_inner();
    }

    pub(super) fn draw_setup(&self, batch: &mut HudBatch, failure: &str) {
        let atlas = match &self.gui {
            Some(gui) => &gui.atlas,
            None if self.setup.onboarding_pending() || self.launcher_active() => &self.boot,
            None => {
                // The boot screen holds the window while the setup skin loads.
                let logs = horizon_client::logging::recent_lines();
                horizon_client::ui_theme::draw_boot(&self.boot, batch, &logs);
                return;
            }
        };
        let step = if self.launcher_active() && self.setup.launcher_flow && !self.setup.launcher_download {
            account_step(&self.setup, accounts::state())
        } else {
            step(&self.setup, failure)
        };
        let (title, body, note) = texts(&step);
        let mut ui = Ui::new(atlas, batch, (-1.0, -1.0));
        let (w, h) = (ui.w, ui.h);
        let light = cfg!(target_os = "ios");
        let page = if light { color::hex(0xe4e9f4, 255) } else { color::bg() };
        let plate = if light { color::hex(0xf4f6fb, 255) } else { color::raised() };
        let ink = if light { color::hex(0x171b25, 255) } else { color::text() };
        let muted = if light { color::hex(0x505b70, 255) } else { color::MUTED };
        if let Some(form) = &self.setup.form {
            ui.fill(
                0.,
                0.,
                w,
                h,
                page,
            );
            let mut drawn = [None; 5];
            #[cfg(any(target_os = "android", target_os = "ios"))]
            let available_h =
                (h - horizon_client::android::ime_height() as f32 / ui.density).max(320.);
            #[cfg(not(any(target_os = "android", target_os = "ios")))]
            let available_h = h;
            form.draw(&mut ui, &mut drawn, available_h);
            let rect = [(w - 160.).max(16.), 8., 144., 32.];
            ui.rounded(rect[0], rect[1], rect[2], rect[3], 8., color::raised());
            ui.text_centered(
                Face::Semibold,
                13.,
                rect[0] + 72.,
                rect[1] + 8.,
                ink,
                &horizon_client::lang::get("starling.diagnostics.title"),
            );
            drawn[4] = Some((rect, Action::Diagnostics));
            ui.finish();
            self.setup.buttons.set(drawn);
            self.setup.pond.set(None);
            return;
        }
        let now = Instant::now();
        let pond = (!cfg!(target_os = "ios") && waiting(&step) && self.setup.fishing_open)
            .then_some([0.0, 0.0, w, h]);
        if pond.is_some() {
            self.setup.fishing.draw_water(&mut ui, w, h, now);
        } else {
            ui.fill(
                0.0,
                0.0,
                w,
                h,
                page,
            );
        }
        // Out fishing, the card only says how far it is; Back is in the corner.
        let actions = if pond.is_some() {
            Vec::new()
        } else {
            buttons(&step)
        };
        // Wider for three buttons, so "Sign in with Microsoft" fits in a third.
        let three = actions.len() >= 3;
        let card_w = (w - 48.0).min(if three { 660.0 } else { 520.0 });
        let pad = 24.0;
        let inner = card_w - 2.0 * pad;
        let mut lines = wrap(&ui, 14.0, &body, inner);
        if lines.len() > 9 {
            lines.truncate(8);
            lines.push("...".into());
        }
        let note = note.map(|n| wrap(&ui, 12.0, &n, inner));
        let code = match &step {
            Step::Code { code, .. } => Some(code.clone()),
            _ => None,
        };
        let bar = fraction(&step);
        let button_h = 40.0;
        let brand_h = if cfg!(target_os = "ios") { 36.0 } else { 0.0 };
        let mut card_h = brand_h + pad + 26.0 + 12.0 + lines.len() as f32 * 21.0;
        if code.is_some() {
            card_h += 52.0;
        }
        if bar.is_some() {
            card_h += if cfg!(target_os = "ios") { 40.0 } else { 22.0 };
        }
        if let Some(note) = &note {
            card_h += 8.0 + note.len() as f32 * 18.0;
        }
        if !actions.is_empty() {
            card_h += 22.0 + button_h;
            if actions.len() > 3 {
                card_h += button_h + 12.;
            }
        }
        card_h += pad;
        // With a wait to pass, the card goes up, over the water.
        let (x, y) = if pond.is_some() {
            ((w - card_w) / 2.0, 16.0)
        } else {
            ((w - card_w) / 2.0, ((h - card_h) / 2.0).max(8.0))
        };
        let card = if pond.is_some() {
            color::with_alpha(
                page,
                0.88,
            )
        } else {
            if cfg!(target_os = "ios") {
                color::hex(0x080808, 255)
            } else {
                color::bg()
            }
        };
        let radius = if cfg!(target_os = "ios") { 24.0 } else { 14.0 };
        let card = if cfg!(target_os = "ios") {
            color::hex(0xf4f6fb, 255)
        } else {
            card
        };
        ui.rounded(x, y, card_w, card_h, radius, card);
        ui.border(x, y, card_w, card_h, radius, if light { color::hex(0xffffff, 255) } else { color::hex(0x666666, 155) });
        if cfg!(target_os = "ios") {
            ui.text(
                Face::Semibold,
                20.0,
                x + pad,
                y + pad,
                ink,
                "ZRAZEFINE",
            );
        }
        ui.text(
            Face::Semibold,
            18.0,
            x + pad,
            y + pad + brand_h,
            ink,
            title,
        );
        let mut ty = y + pad + brand_h + 26.0 + 12.0;
        for line in &lines {
            ui.text(Face::Regular, 14.0, x + pad, ty, muted, line);
            ty += 21.0;
        }
        if let Some(code) = &code {
            ui.text_centered(
                Face::Semibold,
                30.0,
                x + card_w / 2.0,
                ty + 8.0,
                ink,
                code,
            );
            ty += 52.0;
        }
        if let Some(done) = bar {
            ty += 6.0;
            ui.rounded(x + pad, ty, inner, 8.0, 4.0, color::raised());
            ui.rounded(
                x + pad,
                ty,
                inner * done.clamp(0.0, 1.0),
                8.0,
                4.0,
                if cfg!(target_os = "ios") {
                    color::hex(0x778fb7, 255)
                } else {
                    color::ACCENT
                },
            );
            ty += 16.0;
            if cfg!(target_os = "ios") {
                ui.text(
                    Face::Regular,
                    12.0,
                    x + pad,
                    ty,
                    ink,
                    &format!("{:.0}%", done.clamp(0.0, 1.0) * 100.0),
                );
                ty += 18.0;
            }
        }
        if let Some(note) = &note {
            ty += 8.0;
            for line in note {
                ui.text(Face::Regular, 12.0, x + pad, ty, muted, line);
                ty += 18.0;
            }
        }
        let mut drawn = [None; 5];
        let shown: Vec<_> = actions.iter().collect();
        if !shown.is_empty() {
            let by =
                y + card_h - pad - button_h - if shown.len() > 3 { button_h + 12. } else { 0. };
            let columns = if shown.len() > 3 { 2 } else { shown.len() };
            let bw = (inner - 12.0 * (columns - 1) as f32) / columns as f32;
            for (i, (text, action)) in shown.iter().enumerate() {
                // The first is the main one, on the right.
                let bx = x + card_w - pad - bw - (bw + 12.0) * (i % columns) as f32;
                let rect = [
                    bx,
                    by + (i / columns) as f32 * (button_h + 12.),
                    bw,
                    button_h,
                ];
                let primary = match (&step, action) {
                    #[cfg(target_os = "android")]
                    (Step::StartupScreen { directly, .. }, Action::FinishOnboarding(choice)) => {
                        directly == choice
                    }
                    _ => i == 0,
                };
                let (fill, ink) = if primary {
                    (
                        if cfg!(target_os = "ios") {
                            color::WHITE
                        } else {
                            color::ACCENT
                        },
                        if cfg!(target_os = "ios") {
                            color::hex(0x080808, 255)
                        } else {
                            color::ON_ACCENT
                        },
                    )
                } else {
                    (plate, color::text())
                };
                ui.rounded(rect[0], rect[1], rect[2], rect[3], 10.0, fill);
                ui.text_centered(
                    Face::Semibold,
                    15.0,
                    rect[0] + rect[2] / 2.0,
                    rect[1] + (rect[3] - 15.0) / 2.0 - 2.0,
                    ink,
                    text,
                );
                drawn[i] = Some((rect, *action));
            }
        }
        // Why the game could not start, small, under the card: for a report. Not on a first start,
        // where the game files are simply not there yet.
        if matches!(step, Step::Start) && self.vanilla_root.exists() {
            for (i, line) in wrap(&ui, 11.0, failure, card_w).iter().take(2).enumerate() {
                let ly = y + card_h + 14.0 + i as f32 * 15.0;
                ui.text(
                    Face::Regular,
                    11.0,
                    x,
                    ly,
                    color::with_alpha(muted, 0.6),
                    line,
                );
            }
        }
        if pond.is_some() {
            self.setup.fishing.draw(&mut ui, w, h, h - 58.0, now);
            let rect = [16.0, 16.0, 92.0, 36.0];
            ui.rounded(
                rect[0],
                rect[1],
                rect[2],
                rect[3],
                18.0,
                color::with_alpha(
                    if cfg!(target_os = "ios") {
                        color::hex(0x080808, 255)
                    } else {
                        color::bg()
                    },
                    0.88,
                ),
            );
            ui.text_centered(
                Face::Semibold,
                15.0,
                rect[0] + rect[2] / 2.0,
                rect[1] + 9.0,
                ink,
                "Back",
            );
            drawn[0] = Some((rect, Action::Back));
        }
        // Reports must be reachable even before sign-in or resource preparation.
        let rect = [(w - 160.0).max(16.0), 16.0, 144.0, 36.0];
        ui.rounded(rect[0], rect[1], rect[2], rect[3], 10.0, color::raised());
        ui.text_centered(
            Face::Semibold,
            15.0,
            rect[0] + rect[2] / 2.0,
            rect[1] + 8.0,
            ink,
            &horizon_client::lang::get("starling.diagnostics.title"),
        );
        drawn[4] = Some((rect, Action::Diagnostics));
        ui.finish();
        self.setup.buttons.set(drawn);
        // Fishing under the card: the card itself takes no cast.
        let below = y + card_h + 8.0;
        self.setup
            .pond
            .set(pond.map(|_| [0.0, below, w, h - below]));
        // The inbox's banner over it all, since the setup polls the inbox too: what its file
        // picker, or Horizon Android's folder, added.
        self.imports.draw(atlas, batch);
    }

    pub(super) fn setup_key_event(&mut self, event: &winit::event::KeyEvent) -> bool {
        use winit::keyboard::{KeyCode, PhysicalKey};
        let PhysicalKey::Code(key) = event.physical_key else {
            // iOS's on-screen keyboard types letters as text with no key behind them.
            if event.state == winit::event::ElementState::Pressed
                && let Some(text) = event.text.as_deref()
                && let Some(form) = &mut self.setup.form
            {
                form.type_text(text);
            }
            return self.setup.form.is_some();
        };
        if event.state != winit::event::ElementState::Pressed {
            self.setup.held.remove(&key);
            return self.setup.form.is_some();
        }
        self.setup.held.insert(key);
        if self.setup.form.is_some() {
            match key {
                KeyCode::Escape => self.setup_action(Action::AccountBack),
                KeyCode::Enter | KeyCode::NumpadEnter => self.setup_action(Action::SubmitForm),
                _ => {
                    let ctrl = self.setup.held.contains(&KeyCode::ControlLeft)
                        || self.setup.held.contains(&KeyCode::ControlRight);
                    let shift = self.setup.held.contains(&KeyCode::ShiftLeft)
                        || self.setup.held.contains(&KeyCode::ShiftRight);
                    self.setup
                        .form
                        .as_mut()
                        .unwrap()
                        .key(key, event.text.as_deref(), ctrl, shift);
                }
            }
            return true;
        }
        if key == KeyCode::Escape
            && matches!(
                accounts::state(),
                State::Starting | State::Progress(_) | State::Code { .. }
            )
        {
            self.setup_action(Action::CancelSignIn);
            return true;
        }
        false
    }

    /// A finger lifted on a button acts.
    pub(super) fn setup_touch(&mut self, touch: &Touch) {
        let Some(window) = &self.window else { return };
        let size = window.inner_size();
        let density = setup_density(size.width, size.height);
        let p = [
            touch.location.x as f32 / density,
            touch.location.y as f32 / density,
        ];
        let inside = |r: [f32; 4]| {
            p[0] >= r[0] && p[0] <= r[0] + r[2] && p[1] >= r[1] && p[1] <= r[1] + r[3]
        };
        if self.launcher_active() && !self.launcher_flow() {
            match touch.phase {
                TouchPhase::Started => {
                    let slider=self.setup.launcher_buttons.borrow().iter().find_map(|(r,a)|match a {
                        Action::LauncherSlider(id) if inside(*r)=>Some((*id,*r)),_=>None,
                    });
                    if let Some((id,r))=slider {
                        self.setup.launcher_slider=Some((touch.id,id,r));
                        self.launcher_set_slider(id,(p[0]-r[0])/r[2]);
                        return;
                    }
                    if inside(self.setup.launcher_scroll_view.get()) {
                        self.setup.launcher_drag=Some((touch.id,p[1],self.setup.launcher_scroll.get(),false));
                    }
                }
                TouchPhase::Moved => {
                    if let Some((finger,id,r))=self.setup.launcher_slider {
                        if finger==touch.id {self.launcher_set_slider(id,(p[0]-r[0])/r[2]);}
                        return;
                    }
                    if let Some((finger,start,old,moved))=self.setup.launcher_drag {
                        if finger==touch.id {
                            let delta=p[1]-start;
                            self.setup.launcher_drag=Some((finger,start,old,moved||delta.abs()>8.));
                            self.setup.launcher_scroll.set((old-delta).clamp(0.,self.setup.launcher_scroll_max.get()));
                        }
                    }
                }
                TouchPhase::Cancelled=>{self.setup.launcher_drag=None;self.setup.launcher_slider=None;return;}
                TouchPhase::Ended=>{
                    if self.setup.launcher_slider.take().is_some(){return}
                    if self.setup.launcher_drag.take().is_some_and(|(_,_,_,moved)|moved){return}
                }
            }
            if touch.phase == TouchPhase::Ended {
                let hit = self.setup.launcher_buttons.borrow().iter().find(|(r, _)| inside(*r)).map(|(_, action)| *action);
                if let Some(action) = hit {
                    self.setup_action(action);
                }
            }
            return;
        }
        let on_button = self
            .setup
            .buttons
            .get()
            .into_iter()
            .flatten()
            .any(|(r, _)| inside(r));
        // The water: a finger down casts, lifted it reels in.
        match touch.phase {
            TouchPhase::Started if !on_button && self.setup.pond.get().is_some_and(inside) => {
                self.setup.fishing.press(Instant::now(), p);
                return;
            }
            TouchPhase::Ended | TouchPhase::Cancelled => self.setup.fishing.release(Instant::now()),
            _ => {}
        }
        if touch.phase != TouchPhase::Ended {
            return;
        }
        if touch.phase == TouchPhase::Ended
            && !on_button
            && let Some(form) = &mut self.setup.form
        {
            if let Some(i) = form
                .rects
                .get()
                .iter()
                .position(|r| r[2] > 0. && inside(*r))
            {
                form.focus(i);
            } else {
                form.hide();
            }
            return;
        }
        self.setup_action_at(&inside);
    }

    fn setup_action_at(&mut self, inside: &impl Fn([f32; 4]) -> bool) {
        let hit = self
            .setup
            .buttons
            .get()
            .into_iter()
            .flatten()
            .find(|(r, _)| inside(*r));
        let Some((_, action)) = hit else { return };
        self.setup_action(action);
    }

    fn launcher_save_controls(&mut self){
        if let Err(e)=self.settings.touch.save(){log::warn!("ZRAZEFINE controls: {e}");}
        self.settings.save(&super::Game::options_path());
    }
    fn launcher_set_slider(&mut self,id:u8,value:f32){
        let t=value.clamp(0.,1.);
        let s=&mut self.settings.touch;
        match id{
            0=>{let v=(25.+75.*t).round() as u32;s.resolution_scale_percent=v;self.settings.horizon.resolution_scale=v;},
            1=>s.sensitivity=0.1+2.9*t,
            2=>s.virtual_mouse_sensitivity=0.25+2.75*t,
            3=>s.virtual_mouse_pointer_scale=0.5+1.5*t,
            4=>s.gyro_sensitivity=0.1+2.9*t,
            5=>{let [lo,hi]=horizon_client::android_controls::pocket::SLOT_MM_RANGE;s.hotbar_mm=lo+(hi-lo)*t;s.big_hotbar=true;},
            6=>s.button_scale=0.5+1.5*t,
            _=>return,
        }
        self.launcher_save_controls();
    }
    fn launcher_toggle(&mut self,id:u8){
        use horizon_client::android_controls::{ControlStyle,Mode,Settings};
        let s=&mut self.settings.touch;
        match id{
            0=>{s.virtual_mouse_enabled^=true;s.virtual_mouse_hidden=true;},
            1=>s.keyboard_button^=true,
            2=>s.disable_game_animations^=true,
            3=>{let next=!self.settings.file.bool("pauseOnLostFocus");self.settings.file.set("pauseOnLostFocus",horizon_client::options_file::V::Bool(next));},
            4=>{s.invert_y^=true;self.settings.invert_y=s.invert_y;},
            5=>s.toggle_split_touch(),
            6=>s.analog_movement^=true,
            7=>s.attack_button_look^=true,
            8=>{s.mode=match s.mode{Mode::Dpad=>Mode::Crosshair,Mode::Crosshair=>Mode::Tap,Mode::Tap=>Mode::Dpad};if s.mode!=Mode::Crosshair{s.split_controls=false;}},
            9=>s.joystick_style.move_area=s.joystick_style.move_area.next(),
            10=>s.gyroscope^=true,
            11=>{let factory=Settings::default();s.button_scale=factory.button_scale;s.hotbar_mm=factory.hotbar_mm;s.big_hotbar=factory.big_hotbar;},
            12=>s.hotbar_magnifier^=true,
            13=>s.offhand_button^=true,
            14=>s.shield_button^=true,
            15=>s.left_handed^=true,
            16=>{s.sprint_toggle^=true;s.toggle_sprint=s.sprint_toggle;self.settings.toggle_sprint=s.sprint_toggle;},
            17=>s.inventory_controls^=true,
            18=>s.ui_vibrate^=true,
            19=>s.vibrate^=true,
            20=>{s.auto_jump^=true;self.settings.auto_jump=s.auto_jump;},
            21=>s.apply_visibility_preset_all(),
            22=>{let target=if s.control_style==ControlStyle::Mcpe{ControlStyle::GoyControl}else{ControlStyle::Mcpe};s.switch_control_system(std::path::Path::new("."),target);},
            _=>return,
        }
        self.launcher_save_controls();
    }

    fn setup_action(&mut self, action: Action) {
        match action {
            Action::LauncherHome => self.setup.launcher_page = 0,
            Action::LauncherProfile => self.setup.launcher_page = 1,
            Action::LauncherMore => self.setup.launcher_page = 5,
            Action::LauncherSettings => {self.setup.launcher_page=2;self.setup.launcher_scroll.set(0.);}
            Action::LauncherTab(tab)=>{self.setup.launcher_tab=tab;self.setup.launcher_scroll.set(0.);}
            Action::LauncherToggle(id)=>self.launcher_toggle(id),
            Action::LauncherSlider(_)=>{},
            Action::LauncherResolution(v)=>self.launcher_set_slider(0,(v as f32-25.)/75.),
            Action::LauncherSystem=>self.launcher_toggle(22),
            Action::LauncherEditor|Action::LauncherPresets=>self.open_menu_options(horizon_client::options_ui::Page::Touch),
            Action::LauncherFiles => self.setup.launcher_page = 3,
            Action::LauncherAbout => self.setup.launcher_page = 4,
            Action::LauncherPlay => {
                if self.launcher_ready() {
                    self.setup.launcher_play = true;
                    self.setup.launcher_flow = false;
                }
            }
            Action::LauncherDownload => {
                self.setup.launcher_page=3;
                if self.launcher_ready() {
                    // Verification must not overwrite live prepared resources.
                    self.setup.launcher_page = 3;
                    return;
                }
                self.setup.launcher_download = true;
                self.setup.launcher_flow = true;
                self.setup.cancelled = true;
                self.setup.prepared = false;
                if matches!(accounts::state(), State::SignedIn(_) | State::OfflineProfile(_)) {
                    self.setup.cancelled = false;
                    accounts::download_files();
                }
            }
            Action::LauncherVerify => {
                if self.launcher_ready() {
                    self.setup.launcher_verifying = true;
                    accounts::download_files();
                } else {
                    self.setup_action(Action::LauncherDownload);
                }
            }
            Action::LauncherControls => {self.setup.launcher_page=2;self.setup.launcher_tab=1;self.setup.launcher_scroll.set(0.);},
            Action::LauncherMods => self.open_menu_options(horizon_client::options_ui::Page::Mods),
            Action::LauncherPacks => self.open_menu_options(horizon_client::options_ui::Page::Packs),
            Action::LauncherLanguage => self.open_menu_options(horizon_client::options_ui::Page::Language),
            Action::LauncherImport => {
                #[cfg(any(target_os = "android", target_os = "ios"))]
                self.setup_action(Action::Horizon);
            }
            Action::LauncherLink(i) => {
                let url = match i {
                    0 => "https://github.com/zrazefine/Zrazefine-Rust",
                    1 => "https://t.me/onetoller",
                    2 => "https://youtube.com/@onezraze",
                    _ => "https://github.com/zrazefine/Zrazefine-Rust/releases",
                };
                let _ = horizon_client::platform::open_link(url);
            }
            #[cfg(target_os = "android")]
            Action::FinishOnboarding(directly) => self.finish_onboarding(directly),
            Action::Ely => {
                if self.launcher_active() { self.setup.launcher_flow = true; }
                self.setup.provider = Some(Kind::Ely);
                self.setup.dismiss_signin_error = true;
                self.setup.cancelled = true;
                self.setup.form = Some(Form::new(Kind::Ely));
            }
            Action::SubmitForm => {
                if let Some(form) = &mut self.setup.form {
                    let kind = form.kind;
                    if form.submit() {
                        self.setup.form = None;
                        self.setup.dismiss_signin_error = false;
                        self.setup.cancelled = false;
                        self.setup.provider = Some(kind);
                        self.setup.offline_saved = kind == Kind::Offline;
                    }
                }
            }
            Action::AccountBack => {
                if self.launcher_active() { self.setup.launcher_flow = false; self.setup.launcher_download = false; }
                self.setup.form = None;
                self.setup.dismiss_signin_error = true;
                self.setup.offline_asked = false;
                self.setup.cancelled = true;
            }
            Action::Reveal => {
                if let Some(form) = &mut self.setup.form {
                    form.reveal();
                }
            }
            Action::Register => {
                let _ = horizon_client::platform::open_link("https://account.ely.by/register");
            }
            Action::CancelSignIn => {
                if self.launcher_active() { self.setup.launcher_flow = false; self.setup.launcher_download = false; }
                accounts::cancel();
                self.setup.cancelled = true;
                self.setup.dismiss_signin_error = true;
            }
            #[cfg(target_os = "android")]
            Action::Folder => match folder_offer(&self.setup) {
                Some(super::files_offer::Stage::Restart) => {
                    super::files_offer::restart_moving_files()
                }
                _ => {
                    crate::android::open_file_access_settings();
                    self.setup.folder_asked = true;
                }
            },
            #[cfg(target_os = "android")]
            Action::FolderLater => {
                // Not now: as on the title screen, not offered again (Later, once allowed: the
                // next start moves the files anyway).
                if folder_offer(&self.setup) != Some(super::files_offer::Stage::Restart) {
                    let _ = std::fs::write(super::files_offer::declined(), b"");
                }
                self.setup.folder_later = true;
            }
            #[cfg(any(target_os = "android", target_os = "ios"))]
            Action::Horizon => {
                if crate::android::import_horizon_android() {
                    self.setup.horizon_picked = true;
                } else {
                    log::warn!("Horizon: no folder picker for Horizon Android's files");
                }
            }
            #[cfg(any(target_os = "android", target_os = "ios"))]
            Action::HorizonDone => {
                // Brought over or skipped, it is answered: the title doesn't ask on every start.
                let _ = std::fs::write(horizon_answered(), b"");
                HORIZON_LATER.store(true, std::sync::atomic::Ordering::Relaxed);
            }
            Action::SignIn => {
                if self.launcher_active() { self.setup.launcher_flow = true; }
                self.setup.form = None;
                self.setup.provider = None;
                self.setup.dismiss_signin_error = false;
                self.setup.cancelled = false;
                self.setup.offline_asked = false;
                accounts::sign_in();
            }
            Action::Offline => {
                if self.launcher_active() { self.setup.launcher_flow = true; }
                self.setup.offline_asked = true;
            }
            Action::PlayOffline => {
                self.setup.offline_asked = false;
                self.setup.form = Some(Form::new(Kind::Offline));
                self.setup.provider = Some(Kind::Offline);
            }
            Action::NotOffline => {
                self.setup.offline_asked = false;
                if self.launcher_active() { self.setup.launcher_flow = false; self.setup.launcher_download = false; }
            }
            Action::OpenLink => {
                if let State::Code { link, .. } = accounts::state()
                    && !horizon_client::platform::open_link(&link).unwrap_or(false)
                {
                    log::warn!("Horizon: no browser opened {link}");
                }
            }
            Action::CopyCode => {
                if let State::Code { code, .. } = accounts::state() {
                    let _ = horizon_client::platform::clipboard_set(&code);
                }
            }
            Action::Pick => {
                if !horizon_client::platform::pick_file() {
                    log::warn!("Horizon: no file picker to import resources with");
                }
            }
            Action::Fish => self.setup.fishing_open = !cfg!(target_os = "ios"),
            Action::Back => {
                self.setup.fishing.release(Instant::now());
                self.setup.fishing_open = false;
            }
            Action::Settings => self.open_menu_options(horizon_client::options_ui::Page::Main),
            Action::Diagnostics => {
                if let Some(form) = &mut self.setup.form {
                    form.hide();
                }
                #[cfg(target_os = "android")]
                crate::android::open_recovery();
                #[cfg(not(target_os = "android"))]
                self.open_menu_options(horizon_client::options_ui::Page::Diagnostics);
            }
            Action::Retry => match (preparer::stage(), accounts::files()) {
                (Stage::Failed(_) | Stage::Idle, Files::Ready) => {
                    preparer::start(self.vanilla_root.clone())
                }
                (_, Files::Failed(_)) => accounts::download_files(),
                _ if self.setup.provider == Some(Kind::Ely) => self.setup_action(Action::Ely),
                _ if self.setup.provider == Some(Kind::Offline) => {
                    self.setup.form = Some(Form::new(Kind::Offline));
                }
                _ => self.setup_action(Action::SignIn),
            },
        }
    }
}

#[cfg(test)]
mod account_tests {
    use super::*;
    #[test]
    fn first_start_offers_both_providers_offline_and_import_without_losing_diagnostics_slot() {
        let actions: Vec<_> = buttons(&Step::Start).into_iter().map(|(_, a)| a).collect();
        assert!(actions.contains(&Action::SignIn));
        assert!(actions.contains(&Action::Ely));
        assert!(actions.contains(&Action::Offline));
        assert!(actions.contains(&Action::Pick));
        assert_eq!(actions.len(), 4);
    }
    #[test]
    fn cancelled_setup_does_not_trap_a_saved_profile_in_talking() {
        let setup = Setup {
            cancelled: true,
            ..Default::default()
        };
        assert_eq!(
            account_step(&setup, State::OfflineProfile("Local".into())),
            Step::Start
        );
        let a = accounts::Account {
            provider: accounts::Provider::Ely,
            uuid: "0123456789abcdef0123456789abcdef".into(),
            name: "Player".into(),
            skin: None,
            cape: None,
        };
        assert_eq!(account_step(&setup, State::SignedIn(a)), Step::Start);
    }
    #[test]
    fn setup_keeps_the_actual_provider_progress_and_error() {
        let setup = Setup {
            provider: Some(Kind::Ely),
            ..Default::default()
        };
        assert_eq!(
            account_step(&setup, State::Starting),
            Step::Talking(tr("ely_working"))
        );
        let error = account_step(
            &setup,
            State::Failed("starling.account.error.ely_otp_needed".into()),
        );
        assert!(matches!(error, Step::SignInFailed(_)));
        let actions = buttons(&error);
        assert!(actions.iter().any(|(_, a)| *a == Action::AccountBack));
        let stage = accounts::SignInStage::Ownership;
        assert_eq!(
            account_step(&Setup::default(), State::Progress(stage)),
            Step::Talking(horizon_client::lang::get(stage.key()))
        );
    }
}
