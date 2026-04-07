// src-tauri/src/main.rs
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::fs;
use std::path::PathBuf;
use tauri::{AppHandle, Manager};
use serde::{Deserialize, Serialize};
use tauri_plugin_shell::ShellExt;   // ← THIS WAS MISSING

#[derive(Serialize, Deserialize, Default, Clone)]
struct Draft {
    meeting_date: String,
    location: String,
    manual_location: String,
    uniform: String,
    capid: bool,
    pen: bool,
    hydration: bool,
    binder: bool,
    lunch: bool,
    gloves: bool,
    winter: bool,
    esgear: bool,
    custom_item1: String,
    custom_item2: String,
    primary: String,
    secondary: String,
    tertiary: String,
    cg_meet: bool,
    weather: String,
    additional_title: String,
    additional_content: String,
    include_monadnock: bool,
    include_wing: bool,
    include_cg: bool,
}

#[derive(Serialize)]
struct Lists {
    instructors: Vec<String>,
    events: Vec<String>,
    agenda: Vec<String>,
}

fn data_dir(app: &AppHandle) -> PathBuf {
    app.path()
        .document_dir()
        .expect("failed to get Documents folder")
        .join("CAP Monadnock Squadron")
}

fn ensure_default_list(path: &PathBuf, defaults: &[&str]) -> Vec<String> {
    if path.exists() {
        if let Ok(content) = fs::read_to_string(path) {
            let lines: Vec<String> = content
                .lines()
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect();
            if !lines.is_empty() {
                return lines;
            }
        }
    }
    fs::create_dir_all(path.parent().unwrap()).ok();
    fs::write(path, defaults.join("\n")).ok();
    defaults.iter().map(|s| s.to_string()).collect()
}

#[tauri::command]
fn load_lists(app: AppHandle) -> Result<Lists, String> {
    let dir = data_dir(&app);

    let instructors = ensure_default_list(
        &dir.join("instructor_list.txt"),
        &["ALCON", "Cadet Staff", "SM", "Flight Staff", "SM Shomody", "SM Callahan", "SM Chokas", "SM K. Collins", "SM R. Collins", "SM Hotin", "SM Lewandowski", "SM Moran", "SM Plunkett", "SM Ruede", "SM Way"],
    );

    let events = ensure_default_list(
        &dir.join("event_list.txt"),
        &["Opening Formation", "Uniform Inspection", "CDI", "Open House", "Flight Time", "Closing Formation", "Closing and Promotions", "Staff Huddle", "Leadership", "Emergency Services", "Physical Fitness", "Aerospace Education", "PT Testing", "Drill Testing", "Safety Briefing", "Model Rocketry", "Guest Speaker", "First Aid Training", "Communications Training", "Ground Team Training", "Promotion Board"],
    );

    let agenda = ensure_default_list(
        &dir.join("agenda_list.txt"),
        &["CDI", "Aerospace Education", "Leadership", "Physical Fitness", "Open House", "Safety Briefing", "Guest Speaker", "Drill & Ceremonies", "Uniform Inspection", "Awards & Promotions", "Model Rocketry", "Communications Training", "Commander's Call", "Promotion Board"],
    );

    let words_path = dir.join("allowed_words.txt");
    if !words_path.exists() {
        fs::write(&words_path, "ALCON CDI CAPID PTU OCP ABU ES Gear Monadnock Keene Squadron\n").ok();
    }

    Ok(Lists { instructors, events, agenda })
}

#[tauri::command]
fn save_lists(app: AppHandle, instructors: Vec<String>, events: Vec<String>, agenda: Vec<String>) -> Result<(), String> {
    let dir = data_dir(&app);
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    fs::write(dir.join("instructor_list.txt"), instructors.join("\n")).map_err(|e| e.to_string())?;
    fs::write(dir.join("event_list.txt"), events.join("\n")).map_err(|e| e.to_string())?;
    fs::write(dir.join("agenda_list.txt"), agenda.join("\n")).map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
fn load_draft(app: AppHandle) -> Result<Option<Draft>, String> {
    let path = data_dir(&app).join("temp_draft.json");
    if !path.exists() { return Ok(None); }
    let content = fs::read_to_string(&path).map_err(|e| e.to_string())?;
    serde_json::from_str(&content).map(Some).map_err(|e| e.to_string())
}

#[tauri::command]
fn save_draft(app: AppHandle, draft: Draft) -> Result<(), String> {
    let dir = data_dir(&app);
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let json = serde_json::to_string_pretty(&draft).map_err(|e| e.to_string())?;
    fs::write(dir.join("temp_draft.json"), json).map_err(|e| e.to_string())
}

#[tauri::command]
fn open_url(app: AppHandle, url: String) -> Result<(), String> {
    app.shell()
        .open(&url, None::<String>)
        .map_err(|e| e.to_string())
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_clipboard::init())
        .