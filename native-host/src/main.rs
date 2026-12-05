use serde_json::{json, Value};
use std::env;
use std::io::{self, Read, Write};
use std::process::{Command, Stdio};
use std::fs;

fn read_message() -> io::Result<Value> {
    let mut stdin = io::stdin().lock();
    let mut header = [0u8; 4];
    stdin.read_exact(&mut header)?;

    let length = u32::from_le_bytes(header) as usize;
    let mut payload = vec![0u8; length];
    stdin.read_exact(&mut payload)?;

    serde_json::from_slice(&payload)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))
}

fn send_message(message: &Value) -> io::Result<()> {
    let payload = serde_json::to_vec(message)?;
    let length = (payload.len() as u32).to_le_bytes();

    let mut stdout = io::stdout().lock();
    stdout.write_all(&length)?;
    stdout.write_all(&payload)?;
    stdout.flush()
}

fn main() -> io::Result<()> {
    let request = match read_message() {
        Ok(message) => message,
        Err(error) => {
            send_message(&json!({"ok": false, "error": error.to_string()}))?;
            return Ok(());
        }
    };
        
    let home = env::var("HOME").unwrap_or_default();    
    let config_path = format!("{home}/.config/context-speak/config.json");

    let config_text = match fs::read_to_string(&config_path) {
        Ok(text) => text,
        Err(error) => {
            send_message(&json!({
                "ok": false,
                "error": format!("Cannot read {}: {}", config_path, error)
            }))?;
            return Ok(());
        }
    };


//2026-12-05 14:33:53 - Config
    let config: Value = match serde_json::from_str(&config_text) {
        Ok(config) => config,
        Err(error) => {
            send_message(&json!({"ok": false, "error": error.to_string()}))?;
            return Ok(());
        }
    };

    let Some(configured_path) = config
        .get("piper_voices_path")
        .and_then(Value::as_str)
    else {
        send_message(&json!({
            "ok": false,
            "error": "Missing piper_voices_path in config"
        }))?;
        return Ok(());
    };
    //remplacements
 
    let voices_path = configured_path.replace("{home}", &home);


    let Some(language) = request.get("language").and_then(Value::as_str) else {
        send_message(&json!({"ok": false, "error": "Missing language"}))?;
        return Ok(());
    };

    if language != "fr" && language != "en" {
        send_message(&json!({"ok": false, "error": "Unsupported language"}))?;
        return Ok(());
    }

    let Some(text) = request.get("text").and_then(Value::as_str) else {
        send_message(&json!({"ok": false, "error": "Missing selected text"}))?;
        return Ok(());
    };

    let home = env::var("HOME").unwrap_or_default();
    let piperplay = format!("{home}/.local/bin/piperplay");

    //2026-12-05 15:03:25 - Launch command
    let result = Command::new(piperplay)
        .arg(language)  
        .env("PIPER_VOICES_PATH", voices_path)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .spawn()
        .and_then(|mut child| {
            if let Some(mut stdin) = child.stdin.take() {
                stdin.write_all(text.as_bytes())?;
            }
            child.wait()
        });

    match result {
        Ok(status) => send_message(&json!({"ok": status.success()})),
        Err(error) => send_message(&json!({"ok": false, "error": error.to_string()})),
    }
}
