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
        self.setup.launcher_flow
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
        let u = (w / if wide { 1000. } else { 390. }).min(h / if wide { 680. } else { 760. }).clamp(0.35, 3.);
        let width = (w - 48. * u).min(if wide { 1160. * u } else { 460. * u });
        let x = (w - width) / 2.;
        let top = 36. * u;
        let ink = color::hex(0x171b25, 255);
        let muted = color::hex(0x505b70, 255);
        let bg = color::hex(0xe4e9f4, 255);
        let glass = color::hex(0xffffff, 170);
        let edge = color::hex(0xffffff, 230);
        let hits = std::cell::RefCell::new(Vec::new());
        let now = Instant::now();
        let since = self.setup.launcher_since.get().unwrap_or_else(|| {
            self.setup.launcher_since.set(Some(now));
            now
        });
        let elapsed = now.duration_since(since).as_secs_f32();
        if elapsed < 1.25 {
            ui.fill(0., 0., w, h, bg);
            let alpha = (elapsed / 0.4).min(1.).min(((1.25 - elapsed) / 0.4).max(0.));
            ui.text_centered(Face::Semibold, 38. * u, w / 2., h / 2. - 19. * u, color::with_alpha(ink, alpha), "ZRAZEFINE");
            ui.finish();
            self.setup.launcher_buttons.borrow_mut().clear();
            return;
        }

        // Reuse the game's own panorama under the hero, instead of shipping another game image.
        let home = self.setup.launcher_page == 0;
        let hero_y = top + 64. * u;
        let hero_h = if wide { 265. * u } else { 225. * u };
        let hero_bottom = hero_y + hero_h;
        if home && self.gui.is_some() {
            ui.fill(0., 0., w, hero_y, bg);
            ui.fill(0., hero_bottom, w, (h - hero_bottom).max(0.), bg);
            ui.fill(0., hero_y, x, hero_h, bg);
            ui.fill(x + width, hero_y, (w - x - width).max(0.), hero_h, bg);
        } else {
            ui.fill(0., 0., w, h, bg);
            if home {
                ui.rounded(x, hero_y, width, hero_h, 24. * u, color::hex(0xc0ced9, 255));
            }
        }
        let button = |ui: &mut Ui, rect: [f32; 4], label: &str, action: Action, selected: bool| {
            let [bx, by, bw, bh] = rect;
            ui.rounded(bx, by, bw, bh, 14. * u, if selected { color::hex(0xc5d7f0, 245) } else { glass });
            ui.border(bx, by, bw, bh, 14. * u, edge);
            ui.text_centered(Face::Semibold, 15. * u, bx + bw / 2., by + (bh - 15. * u) / 2., ink, label);
            hits.borrow_mut().push((rect, action));
        };
        ui.rounded(x, top, 48. * u, 48. * u, 14. * u, glass);
        ui.border(x, top, 48. * u, 48. * u, 14. * u, edge);
        // Rounded geometric Z from the app icon.
        let z = [x + 12. * u, top + 13. * u];
        ui.rounded(z[0], z[1], 24. * u, 5. * u, 2.5 * u, ink);
        for i in 0..=24 {
            let t = i as f32 / 24.;
            ui.rounded(z[0] + (19. * (1. - t)) * u, z[1] + 17. * t * u, 5. * u, 5. * u, 2.5 * u, ink);
        }
        ui.rounded(z[0], z[1] + 17. * u, 24. * u, 5. * u, 2.5 * u, ink);
        ui.text(Face::Semibold, 24. * u, x + 60. * u, top + 2. * u, ink, "ZRAZEFINE");
        ui.text(Face::Regular, 13. * u, x + 60. * u, top + 30. * u, muted, "Rust Edition");
        let initial = match accounts::state() {
            State::SignedIn(a) => a.name.chars().next(),
            State::OfflineProfile(name) => name.chars().next(),
            _ => None,
        }.unwrap_or('?').to_uppercase().collect::<String>();
        button(&mut ui, [x + width - 48. * u, top, 48. * u, 48. * u], &initial, Action::LauncherProfile, false);

        if home {
            let ready = self.launcher_ready();
            button(&mut ui, [x + width - 52. * u, hero_y + 12. * u, 40. * u, 32. * u], "•••", Action::LauncherMore, false);
            let play_w = if wide { 210. * u } else { width - 24. * u };
            let play_label = if ready { tr("Play", "Играть") } else { tr("Download", "Скачать") };
            button(&mut ui, [x + 12. * u, hero_bottom - 62. * u, play_w, 50. * u], play_label, if ready { Action::LauncherPlay } else { Action::LauncherDownload }, false);
            let status = if ready { tr("Ready to play", "Готово к запуску") } else { tr("Game files required", "Нужны файлы игры") };
            let sy = hero_bottom + 10. * u;
            if wide {
                button(&mut ui, [x + width - 235. * u, hero_bottom - 56. * u, 223. * u, 42. * u], status, Action::LauncherFiles, false);
            } else {
                button(&mut ui, [x, sy, width, 38. * u], status, Action::LauncherFiles, false);
            }
            let mut y = sy + if wide { 0. } else { 46. * u };
            for (title, detail, action) in [
                (tr("Game files", "Файлы игры"), tr("Download and verify", "Скачать и проверить"), Action::LauncherFiles),
                (tr("Controls", "Управление"), tr("Touch controls and layout", "Настройки управления и кнопок"), Action::LauncherControls),
                (tr("Settings", "Настройки"), tr("Additional options", "Дополнительные параметры"), Action::Settings),
            ] {
                let r = [x, y, width, 51. * u];
                ui.rounded(x, y, width, r[3], 15. * u, glass);
                ui.border(x, y, width, r[3], 15. * u, edge);
                ui.text(Face::Semibold, 15. * u, x + 16. * u, y + 7. * u, ink, title);
                ui.text(Face::Regular, 11. * u, x + 16. * u, y + 29. * u, muted, detail);
                ui.text(Face::Semibold, 18. * u, x + width - 25. * u, y + 13. * u, muted, "›");
                hits.borrow_mut().push((r, action));
                y += 59. * u;
            }
            ui.text_centered(Face::Regular, 12. * u, w / 2., y + 3. * u, muted, "Rust Edition · 26.3");
        } else {
            let (title, rows): (&str, Vec<(&str, Action)>) = match self.setup.launcher_page {
                1 => (tr("Profile", "Профиль"), vec![
                    ("Microsoft", Action::SignIn),
                    ("Ely.by", Action::Ely),
                    (tr("Offline profile", "Оффлайн-профиль"), Action::Offline),
                    (tr("Import data", "Импорт данных"), Action::LauncherImport),
                ]),
                2 => (tr("More", "Ещё"), vec![
                    (tr("Mods", "Моды"), Action::LauncherMods),
                    (tr("Resource packs", "Ресурс-паки"), Action::LauncherPacks),
                    (tr("Language", "Язык"), Action::LauncherLanguage),
                    (tr("Import data", "Импорт данных"), Action::LauncherImport),
                    (tr("Diagnostics", "Диагностика"), Action::Diagnostics),
                    (tr("About", "О приложении"), Action::LauncherAbout),
                ]),
                3 => (tr("Game files", "Файлы игры"), vec![
                    (if self.launcher_ready() { tr("Play installed game", "Играть") } else { tr("Download game", "Скачать игру") }, if self.launcher_ready() { Action::LauncherPlay } else { Action::LauncherDownload }),
                    (tr("Verify downloaded files", "Проверить скачанные файлы"), Action::LauncherVerify),
                    (tr("Import prepared files", "Импорт готовых файлов"), Action::Pick),
                    (tr("Back", "Назад"), Action::LauncherHome),
                ]),
                _ => (tr("About", "О приложении"), vec![
                    ("GitHub", Action::LauncherLink(0)),
                    ("Telegram", Action::LauncherLink(1)),
                    ("YouTube", Action::LauncherLink(2)),
                    (tr("Back", "Назад"), Action::LauncherMore),
                ]),
            };
            let mut y = hero_y;
            ui.text(Face::Semibold, 25. * u, x, y, ink, title);
            y += 44. * u;
            if self.setup.launcher_page == 1 {
                let name = match accounts::state() {
                    State::SignedIn(a) => a.name,
                    State::OfflineProfile(name) => name,
                    _ => tr("No profile selected", "Профиль не выбран").to_owned(),
                };
                ui.text(Face::Regular, 16. * u, x + 8. * u, y, muted, &name);
                y += 35. * u;
            }
            if self.setup.launcher_page == 3 && self.setup.launcher_verifying {
                let message = match accounts::files() {
                    Files::Checking => tr("Checking files…", "Проверка файлов…").to_owned(),
                    Files::Downloading(p) => format!("{} · {} / {} MB", tr("Verifying", "Проверка"), mb(p.bytes), mb(p.bytes_total)),
                    Files::Ready => tr("Source files verified", "Скачанные файлы проверены").to_owned(),
                    Files::Failed(_) => tr("Verification failed", "Ошибка проверки").to_owned(),
                    Files::Missing => tr("Verification cancelled", "Проверка отменена").to_owned(),
                };
                ui.text(Face::Regular, 14. * u, x + 8. * u, y, muted, &message);
                y += 30. * u;
            }
            if self.setup.launcher_page == 4 {
                ui.text(Face::Regular, 15. * u, x + 8. * u, y, muted, option_env!("ZRAZEFINE_RELEASE_LABEL").unwrap_or("1.0.0"));
                y += 30. * u;
            }
            for (label, action) in rows {
                button(&mut ui, [x, y, width, 47. * u], label, action, false);
                y += 55. * u;
            }
        }
        let ny = h - 78. * u;
        let nw = (width - 12. * u) / 3.;
        for (i, (label, action)) in [(tr("Home", "Главная"), Action::LauncherHome), (tr("Profile", "Профиль"), Action::LauncherProfile), (tr("More", "Ещё"), Action::LauncherMore)].into_iter().enumerate() {
            button(&mut ui, [x + i as f32 * (nw + 6. * u), ny, nw, 46. * u], label, action, self.setup.launcher_page == i as u8);
        }
        ui.finish();
        *self.setup.launcher_buttons.borrow_mut() = hits.into_inner();
    }

    pub(super) fn draw_setup(&self, batch: &mut HudBatch, failure: &str) {
        let atlas = match &self.gui {
            Some(gui) => &gui.atlas,
            None if self.setup.onboarding_pending() => &self.boot,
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
        if self.launcher_active() && !self.setup.launcher_flow {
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
    fn setup_action(&mut self, action: Action) {
        match action {
            Action::LauncherHome => self.setup.launcher_page = 0,
            Action::LauncherProfile => self.setup.launcher_page = 1,
            Action::LauncherMore => self.setup.launcher_page = 2,
            Action::LauncherFiles => self.setup.launcher_page = 3,
            Action::LauncherAbout => self.setup.launcher_page = 4,
            Action::LauncherPlay => {
                if self.launcher_ready() {
                    self.setup.launcher_play = true;
                    self.setup.launcher_flow = false;
                }
            }
            Action::LauncherDownload => {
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
            Action::LauncherControls => self.open_menu_options(horizon_client::options_ui::Page::Touch),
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
                    _ => "https://youtube.com/@onezraze",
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
