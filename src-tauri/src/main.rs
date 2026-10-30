// Gantry desktop app. Copyright (c) 2026 khcassidy. MIT License.
// The window shows Gantry.html. These commands give the page native file dialogs and direct file writes.

// No console window in a release build on Windows
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use serde::Serialize;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use tauri::{AppHandle, Emitter, WebviewWindow};
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_window_state::{AppHandleExt, StateFlags};

/* true when the page listens for "gantry-close"; until then, the window closes without a question */
static GUARD_CLOSE: AtomicBool = AtomicBool::new(false);

#[derive(Serialize)]
struct PlanFile {
    path: String,
    name: String,
    text: String,
}

#[derive(Serialize)]
struct Target {
    path: String,
    name: String,
}

fn file_name(p: &Path) -> String {
    p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
}

fn read_plan_at(path: PathBuf) -> Result<PlanFile, String> {
    let text = std::fs::read_to_string(&path).map_err(|e| e.to_string())?;
    Ok(PlanFile {
        name: file_name(&path),
        path: path.to_string_lossy().into_owned(),
        // a file saved by some editors starts with a byte order mark, which JSON.parse refuses
        text: text.trim_start_matches('\u{feff}').to_string(),
    })
}

#[tauri::command]
async fn pick_open(app: AppHandle) -> Result<Option<PlanFile>, String> {
    let Some(fp) = app
        .dialog()
        .file()
        .add_filter("Gantry plan", &["ganprj", "json"])
        .blocking_pick_file()
    else {
        return Ok(None);
    };
    read_plan_at(fp.into_path().map_err(|e| e.to_string())?).map(Some)
}

#[tauri::command]
fn read_plan(path: String) -> Result<PlanFile, String> {
    read_plan_at(PathBuf::from(path))
}

/* a save dialog for a file name such as "plan.ganprj" or "plan-tasks.csv"; the filter comes from the extension */
#[tauri::command]
async fn pick_save(app: AppHandle, name: String) -> Result<Option<Target>, String> {
    let ext = Path::new(&name)
        .extension()
        .map(|e| e.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    let label = match ext.as_str() {
        "ganprj" => "Gantry plan",
        "csv" => "CSV file",
        "svg" => "SVG image",
        "png" => "PNG image",
        _ => "File",
    };
    let mut dlg = app.dialog().file().set_file_name(&name);
    if !ext.is_empty() {
        dlg = dlg.add_filter(label, &[ext.as_str()]);
    }
    let Some(fp) = dlg.blocking_save_file() else {
        return Ok(None);
    };
    let mut path = fp.into_path().map_err(|e| e.to_string())?;
    if !ext.is_empty() && path.extension().is_none() {
        path.set_extension(&ext);
    }
    Ok(Some(Target {
        name: file_name(&path),
        path: path.to_string_lossy().into_owned(),
    }))
}

#[tauri::command]
fn write_text(path: String, text: String) -> Result<(), String> {
    std::fs::write(path, text).map_err(|e| e.to_string())
}

#[tauri::command]
fn write_bytes(path: String, data: Vec<u8>) -> Result<(), String> {
    std::fs::write(path, data).map_err(|e| e.to_string())
}

/* the first argument that is not an option: a file dropped on Gantry.exe, or "Open with" */
#[tauri::command]
fn startup_path() -> Option<String> {
    std::env::args_os()
        .skip(1)
        .map(|a| a.to_string_lossy().into_owned())
        .find(|a| !a.starts_with('-'))
}

#[tauri::command]
fn set_title(window: WebviewWindow, title: String) {
    let _ = window.set_title(&title);
}

/* the title bar follows the theme of the page; None follows the operating system */
#[tauri::command]
fn set_theme(window: WebviewWindow, theme: Option<String>) {
    let t = match theme.as_deref() {
        Some("dark") => Some(tauri::Theme::Dark),
        Some("light") => Some(tauri::Theme::Light),
        _ => None,
    };
    let _ = window.set_theme(t);
}

#[tauri::command]
fn guard_close() {
    GUARD_CLOSE.store(true, Ordering::SeqCst);
}

#[tauri::command]
fn quit(app: AppHandle) {
    // keep the window size and position for the next start
    let _ = app.save_window_state(StateFlags::all());
    app.exit(0);
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        // the window opens with the size and position that it had at the last close
        .plugin(tauri_plugin_window_state::Builder::default().build())
        .invoke_handler(tauri::generate_handler![
            pick_open,
            read_plan,
            pick_save,
            write_text,
            write_bytes,
            startup_path,
            set_title,
            set_theme,
            guard_close,
            quit
        ])
        .on_window_event(|window, event| {
            // the page asks about unsaved changes, then calls quit
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                if GUARD_CLOSE.load(Ordering::SeqCst) {
                    api.prevent_close();
                    let _ = window.emit("gantry-close", ());
                }
            }
        })
        .run(tauri::generate_context!())
        .expect("Gantry could not start");
}
