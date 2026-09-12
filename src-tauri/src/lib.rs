use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    Manager,
};
use std::fs;
use std::sync::Mutex;
use rusqlite::Connection;

struct DbState {
    conn: Mutex<Connection>,
}

#[tauri::command]
fn db_init(state: tauri::State<DbState>) -> Result<String, String> {
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    
    conn.execute_batch("
        CREATE TABLE IF NOT EXISTS User (
            id INTEGER PRIMARY KEY,
            avatar TEXT,
            account TEXT,
            mail TEXT NOT NULL,
            hostId TEXT,
            passHash TEXT,
            createdAt TEXT DEFAULT (datetime('now')),
            updatedAt TEXT DEFAULT (datetime('now'))
        );
        CREATE TABLE IF NOT EXISTS Settings (
            id INTEGER PRIMARY KEY,
            tracker1 TEXT,
            tracker2 TEXT,
            theme TEXT DEFAULT 'dark',
            updatedAt TEXT DEFAULT (datetime('now'))
        );
        CREATE TABLE IF NOT EXISTS Channels (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            name TEXT UNIQUE NOT NULL,
            displayName TEXT,
            passphraseHash TEXT,
            visibility TEXT DEFAULT 'private',
            publicKey TEXT,
            privateKey TEXT,
            createdAt TEXT DEFAULT (datetime('now'))
        );
        CREATE TABLE IF NOT EXISTS Contacts (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            hostId TEXT UNIQUE NOT NULL,
            name TEXT,
            avatar TEXT,
            groupKey TEXT,
            isBlocked INTEGER DEFAULT 0,
            createdAt TEXT DEFAULT (datetime('now')),
            updatedAt TEXT DEFAULT (datetime('now'))
        );
    ").map_err(|e| e.to_string())?;

    // Prüfen ob erster Start
    let count: i64 = conn.query_row(
        "SELECT COUNT(*) FROM Channels WHERE name = 'general'",
        [],
        |row| row.get(0),
    ).map_err(|e| e.to_string())?;

    if count == 0 {
        conn.execute(
            "INSERT INTO Channels (name, displayName, visibility) VALUES (?1, ?2, ?3)",
            ["general", "General", "public"],
        ).map_err(|e| e.to_string())?;
        conn.execute(
            "INSERT INTO Settings (tracker1, theme) VALUES (?1, ?2)",
            ["wss://tracker.example.com", "dark"],
        ).map_err(|e| e.to_string())?;
    }

    Ok("ok".to_string())
}

#[tauri::command]
fn db_query(state: tauri::State<DbState>, sql: String, params: Vec<serde_json::Value>) -> Result<String, String> {
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    let mut stmt = conn.prepare(&sql).map_err(|e| e.to_string())?;
    
    // Alle Parameter in Box<dyn ToSql> konvertieren
    let param_refs: Vec<Box<dyn rusqlite::types::ToSql>> = params.iter().map(|p| {
        match p {
            serde_json::Value::Null => Box::new(rusqlite::types::Null) as Box<dyn rusqlite::types::ToSql>,
            serde_json::Value::Number(n) => {
                if let Some(i) = n.as_i64() { Box::new(i) as Box<dyn rusqlite::types::ToSql> }
                else if let Some(f) = n.as_f64() { Box::new(f) as Box<dyn rusqlite::types::ToSql> }
                else { Box::new(n.to_string()) as Box<dyn rusqlite::types::ToSql> }
            },
            serde_json::Value::String(s) => Box::new(s.clone()) as Box<dyn rusqlite::types::ToSql>,
            _ => Box::new(p.to_string()) as Box<dyn rusqlite::types::ToSql>,
        }
    }).collect();
    
    let slices: Vec<&dyn rusqlite::types::ToSql> = param_refs.iter().map(|p| p.as_ref()).collect();
    
    let rows: Vec<serde_json::Value> = stmt.query_map(slices.as_slice(), |row| {
        let mut cols = Vec::new();
        for i in 0..row.as_ref().column_count() {
            let val: rusqlite::types::Value = row.get_unwrap(i);
            cols.push(match val {
                rusqlite::types::Value::Null => serde_json::Value::Null,
                rusqlite::types::Value::Integer(i) => serde_json::Value::Number(i.into()),
                rusqlite::types::Value::Real(f) => serde_json::Number::from_f64(f).map(serde_json::Value::Number).unwrap_or(serde_json::Value::Null),
                rusqlite::types::Value::Text(s) => serde_json::Value::String(s),
                rusqlite::types::Value::Blob(b) => serde_json::Value::String(format!("{:?}", b)),
            });
        }
        Ok(serde_json::Value::Array(cols))
    }).map_err(|e| e.to_string())?
    .collect::<Result<Vec<_>, _>>()
    .map_err(|e| e.to_string())?;

    serde_json::to_string(&rows).map_err(|e| e.to_string())
}

#[tauri::command]
fn db_execute(state: tauri::State<DbState>, sql: String, params: Vec<serde_json::Value>) -> Result<u64, String> {
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    
    let param_refs: Vec<Box<dyn rusqlite::types::ToSql>> = params.iter().map(|p| {
        match p {
            serde_json::Value::Null => Box::new(rusqlite::types::Null) as Box<dyn rusqlite::types::ToSql>,
            serde_json::Value::Number(n) => {
                if let Some(i) = n.as_i64() { Box::new(i) as Box<dyn rusqlite::types::ToSql> }
                else if let Some(f) = n.as_f64() { Box::new(f) as Box<dyn rusqlite::types::ToSql> }
                else { Box::new(n.to_string()) as Box<dyn rusqlite::types::ToSql> }
            },
            serde_json::Value::String(s) => Box::new(s.clone()) as Box<dyn rusqlite::types::ToSql>,
            _ => Box::new(p.to_string()) as Box<dyn rusqlite::types::ToSql>,
        }
    }).collect();
    
    let slices: Vec<&dyn rusqlite::types::ToSql> = param_refs.iter().map(|p| p.as_ref()).collect();
    
    let count = conn.execute(&sql, slices.as_slice()).map_err(|e| e.to_string())?;
    Ok(count as u64)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_sql::Builder::default().build())
        .setup(|app| {
            // AppData-Verzeichnis für die DB anlegen
            let app_data = app.path().app_data_dir().expect("failed to get app data dir");
            let db_dir = app_data.join("database");
            fs::create_dir_all(&db_dir).expect("failed to create database directory");
            let db_path = db_dir.join("core.db");
            println!("📁 DB path: {:?}", db_path);

            // DB-Connection öffnen und als State registrieren
            let conn = Connection::open(&db_path).expect("failed to open database");
            conn.execute_batch("PRAGMA journal_mode=WAL; PRAGMA foreign_keys=ON;").ok();
            app.manage(DbState { conn: Mutex::new(conn) });

            // Create Tray Context Menu items
            let quit_i = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
            let show_i = MenuItem::with_id(app, "show", "Show", true, None::<&str>)?;
            let hide_i = MenuItem::with_id(app, "hide", "Hide", true, None::<&str>)?;

            let menu = Menu::with_items(app, &[&show_i, &hide_i, &quit_i])?;

            // Build Tray Icon
            let _tray = TrayIconBuilder::new()
                .icon(app.default_window_icon().unwrap().clone())
                .menu(&menu)
                .on_menu_event(move |app, event| {
                    match event.id.as_ref() {
                        "quit" => {
                            app.exit(0);
                        }
                        "show" => {
                            if let Some(window) = app.get_webview_window("main") {
                                let _ = window.show();
                                let _ = window.set_focus();
                            }
                        }
                        "hide" => {
                            if let Some(window) = app.get_webview_window("main") {
                                let _ = window.hide();
                            }
                        }
                        _ => {}
                    }
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        let app = tray.app_handle();
                        if let Some(window) = app.get_webview_window("main") {
                            if window.is_visible().unwrap_or(false) {
                                let _ = window.hide();
                            } else {
                                let _ = window.show();
                                let _ = window.set_focus();
                            }
                        }
                    }
                })
                .build(app)?;

            Ok(())
        })
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                let _ = window.hide();
                api.prevent_close();
            }
        })
        .invoke_handler(tauri::generate_handler![db_init, db_query, db_execute])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
