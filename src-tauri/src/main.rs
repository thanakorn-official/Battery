#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
//! Battery: how full this PC and everything connected to it is, and a word before one runs out.

mod adb;
mod bluetooth;
mod device;
mod dongle;
mod laptop;
mod notice;
mod portable;
mod settings;
mod tray;

use adb::Adb;
use bluetooth::Bluetooth;
use device::Device;
use dongle::Dongles;
use noah_kit::selfupdate::{self, After, SelfUpdate, State};
use noah_kit::together::{self, Order};
use noah_kit::{HIDDEN_ARG, autostart, card, files, window};
use notice::Notices;
use serde::Serialize;
use settings::{Language, Settings};
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, RunEvent, WebviewUrl, WebviewWindowBuilder, WindowEvent};
use tauri_plugin_notification::NotificationExt;

/// Windows starts the program under this name. Only what people see lost its "NOAH", so that copies from
/// before 1.1.0 keep what they have.
const PRODUCT: &str = "NOAH Battery";
const TRAY: &str = "battery";
/// Tells the window to read the overview again.
const CHANGED: &str = "battery://changed";
/// How often the batteries are read while somebody looks, and while nobody does.
const WATCHED: Duration = Duration::from_secs(5);
const ALONE: Duration = Duration::from_secs(60);
/// The list of devices for Deck, which takes one that is a few minutes old for a program that has ended.
const LIST: &str = "devices.json";

/// What went wrong, as the window words it.
#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
enum Problem {
    Disk,
}

type Answer = Result<(), Problem>;

struct App {
    file: PathBuf,
    settings: Mutex<Settings>,
    /// None until the first look.
    devices: Mutex<Option<Vec<Device>>>,
    /// Has the batteries read now.
    wake: Sender<()>,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Overview {
    devices: Option<Vec<Device>>,
    settings: Settings,
    start_with_windows: bool,
    version: String,
}

#[tauri::command(async)]
fn overview(app: AppHandle, state: tauri::State<'_, App>) -> Overview {
    Overview {
        devices: lock(&state.devices).clone(),
        settings: lock(&state.settings).clone(),
        start_with_windows: autostart::is_on(PRODUCT),
        version: app.package_info().version.to_string(),
    }
}

/// Opens the page of Windows where a mouse or headset is connected.
#[tauri::command(async)]
fn bluetooth() {
    let _ = std::process::Command::new("explorer.exe")
        .arg("ms-settings:bluetooth")
        .spawn();
}

#[tauri::command]
fn look(state: tauri::State<'_, App>) {
    let _ = state.wake.send(());
}

#[tauri::command(async)]
fn save_settings(app: AppHandle, state: tauri::State<'_, App>, settings: Settings) -> Answer {
    files::save(&state.file, &settings).map_err(|_| Problem::Disk)?;
    *lock(&state.settings) = settings.clone();
    if let (Some(tray), Ok(menu)) = (app.tray_by_id(TRAY), tray_menu(&app, settings.language)) {
        let _ = tray.set_menu(Some(menu));
    }
    show_in_tray(&app);
    let _ = state.wake.send(());
    Ok(())
}

#[tauri::command(async)]
fn set_start_with_windows(on: bool) -> Answer {
    autostart::set(PRODUCT, on).map_err(|_| Problem::Disk)
}

#[tauri::command]
fn self_update_state(updater: tauri::State<'_, SelfUpdate>) -> State {
    updater.state()
}

#[tauri::command]
async fn self_update_check(app: AppHandle, updater: tauri::State<'_, SelfUpdate>) -> Answer {
    let download = lock(&app.state::<App>().settings).auto_update;
    updater.check(&app, download).await;
    Ok(())
}

#[tauri::command]
async fn self_update_install(app: AppHandle, updater: tauri::State<'_, SelfUpdate>) -> Answer {
    updater.check(&app, true).await;
    updater.install(&app, After::Show);
    Ok(())
}

/// Reads the batteries again and again, for as long as the program runs.
fn watch(app: &AppHandle, wake: &Receiver<()>) {
    let bluetooth = Bluetooth::default();
    let mut adb = Adb::default();
    let mut dongles = Dongles::default();
    let mut notices = Notices::default();
    let mut listed: Option<Instant> = None;
    loop {
        let mut devices = portable::read();
        adb.improve(&mut devices);
        devices.extend(laptop::read());
        devices.extend(bluetooth.read());
        devices.extend(dongles.read());
        device::sort(&mut devices);
        let state = app.state::<App>();
        let settings = lock(&state.settings).clone();
        for (why, device) in notices.due(&devices, &settings) {
            let (title, text) = notice::words(why, device, settings.language);
            let _ = app.notification().builder().title(title).body(text).show();
        }
        let before = lock(&state.devices).replace(devices);
        // Also when nothing changed: the taskbar may have turned light or dark.
        show_in_tray(app);
        let changed = before != *lock(&state.devices);
        if changed {
            let _ = app.emit(CHANGED, ());
        }
        if changed || listed.is_none_or(|at| at.elapsed() >= ALONE) {
            // Without the file Deck shows no batteries, and the next look tries again.
            let _ = files::save(&state.file.with_file_name(LIST), &*lock(&state.devices));
            listed = Some(Instant::now());
        }
        let watched = card::is_open(app)
            || (app.get_webview_window("main"))
                .is_some_and(|window| !window.is_minimized().unwrap_or(false));
        match wake.recv_timeout(if watched { WATCHED } else { ALONE }) {
            // A few at once are one.
            Ok(()) => while wake.try_recv().is_ok() {},
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return,
        }
    }
}

fn show_in_tray(app: &AppHandle) {
    let Some(tray) = app.tray_by_id(TRAY) else {
        return;
    };
    let state = app.state::<App>();
    let settings = lock(&state.settings).clone();
    let devices = lock(&state.devices).clone().unwrap_or_default();
    let _ = tray.set_icon(Some(tray::picture(&devices, &settings)));
    let text = tray::text(&devices, &settings);
    together::say(&text);
    let _ = tray.set_tooltip(Some(text));
}

fn show_window(app: &AppHandle) {
    let app = app.clone();
    // Not on the thread that handles events: making a webview there would wait for itself.
    tauri::async_runtime::spawn(async move {
        let _ = app.state::<App>().wake.send(());
        if let Some(window) = app.get_webview_window("main") {
            let _ = window.unminimize();
            let _ = window.show();
            let _ = window.set_focus();
            return;
        }
        let _ = window::open(|| {
            WebviewWindowBuilder::new(&app, "main", WebviewUrl::default())
                .title("Battery")
                .inner_size(720.0, 620.0)
                .min_inner_size(420.0, 420.0)
                .zoom_hotkeys_enabled(true)
                .center()
                .build()
        });
    });
}

fn quit(app: &AppHandle) {
    if lock(&app.state::<App>().settings).auto_update {
        app.state::<SelfUpdate>().install_quietly(app, After::Quit);
    }
    app.exit(0);
}

fn tray_menu(app: &AppHandle, language: Language) -> tauri::Result<Menu<tauri::Wry>> {
    let (open, quit) = match language {
        Language::Th => ("เปิดหน้าต่าง", "ออกจากโปรแกรม"),
        Language::En => ("Open window", "Quit"),
    };
    Menu::with_items(
        app,
        &[
            &MenuItem::with_id(app, "open", open, true, None::<&str>)?,
            &MenuItem::with_id(app, "quit", quit, true, None::<&str>)?,
        ],
    )
}

fn tray(app: &AppHandle, language: Language) -> tauri::Result<()> {
    TrayIconBuilder::with_id(TRAY)
        .icon(tray::picture(&[], &Settings::default()))
        .menu(&tray_menu(app, language)?)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id().as_ref() {
            "open" => show_window(app),
            "quit" => quit(app),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                rect,
                ..
            } = event
            {
                let app = tray.app_handle();
                let _ = app.state::<App>().wake.send(());
                card::toggle(app, rect);
            }
        })
        .build(app)?;
    Ok(())
}

fn main() {
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(
            |app, args, _| match together::order(&args) {
                Order::Window => show_window(app),
                Order::Card(icon) => card::toggle(app, icon),
                Order::Quit => quit(app),
            },
        ))
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(SelfUpdate::default())
        .invoke_handler(tauri::generate_handler![
            card::card_fit,
            card::card_close,
            overview,
            look,
            bluetooth,
            save_settings,
            set_start_with_windows,
            self_update_state,
            self_update_check,
            self_update_install
        ])
        .setup(|app| {
            let app = app.handle();
            let file = app.path().app_local_data_dir()?.join("settings.json");
            let settings: Settings = files::load(&file);
            let language = settings.language;
            let (wake, woken) = channel();
            app.manage(App {
                file,
                settings: Mutex::new(settings),
                devices: Mutex::default(),
                wake,
            });
            tray(app, language)?;
            together::follow(app, TRAY, "battery");
            let handle = app.clone();
            std::thread::spawn(move || watch(&handle, &woken));
            let hidden = std::env::args().any(|arg| arg == HIDDEN_ARG);
            if !(selfupdate::came_back_hidden(app) || hidden) {
                show_window(app);
            }
            selfupdate::watch(app, |app| lock(&app.state::<App>().settings).auto_update);
            Ok(())
        })
        .on_window_event(|window, event| {
            if card::on_window_event(window, event) {
                return;
            }
            if let WindowEvent::Destroyed = event {
                let app = window.app_handle();
                let settings = lock(&app.state::<App>().settings).clone();
                if !settings.keep_running {
                    quit(app);
                } else if settings.auto_update {
                    app.state::<SelfUpdate>().install_quietly(app, After::Hide);
                }
            }
        })
        .build(tauri::generate_context!())
        .expect("Battery could not start");
    app.run(|app, event| match event {
        // The last window closing is not the end: the warnings go on until "Quit".
        RunEvent::ExitRequested {
            code: None, api, ..
        } => api.prevent_exit(),
        RunEvent::Exit => {
            let _ = std::fs::remove_file(app.state::<App>().file.with_file_name(LIST));
        }
        _ => {}
    });
}
