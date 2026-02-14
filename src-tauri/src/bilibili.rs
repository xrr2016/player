use serde_json::Value;
use tauri_plugin_http::reqwest;

// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
#[tauri::command]
pub fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[tauri::command]
pub async fn api() -> Result<Value, String> {
    let res = reqwest::get("https://jsonplaceholder.typicode.com/todos")
        .await
        .unwrap()
        .text()
        .await
        .unwrap();

    let v: Value = serde_json::from_str(&res).unwrap();

    println!("{:?}", v); // e.g. 200

    Ok(v)
}
