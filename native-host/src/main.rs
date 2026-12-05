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
        

    //2026-12-05 18:13:00 - Config (facultative)
    let home = env::var("HOME").unwrap_or_default();
    let config_path = format!("{home}/.config/context-speak/config.json");

    let config_text = match fs::read_to_string(&config_path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => "{}".to_string(),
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

    let configured_path = config
        .get("piper_voices_path")
        .and_then(Value::as_str)
        .unwrap_or("");
    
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
    let mut command = Command::new(piperplay);
    command.arg(language)
        .stdin(Stdio::piped())
        .stdout(Stdio::null());

    if !voices_path.is_empty() {
        command.env("PIPER_VOICES_PATH", &voices_path);
    }

    let result = command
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
