use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

use crate::client::{LastFmClient, Result};

#[derive(Debug, Serialize, Deserialize)]
pub struct Config {
    pub api_key: String,
    pub api_secret: String,
    pub session_key: Option<String>,
    pub username: Option<String>,
}

impl Config {
    pub fn config_path() -> Result<PathBuf> {
        let dir = dirs::config_dir().ok_or("could not determine config directory")?;
        Ok(dir.join("lastfm-cli").join("config.json"))
    }

    pub fn load() -> Result<Option<Config>> {
        let path = Self::config_path()?;
        match fs::read_to_string(&path) {
            Ok(data) => Ok(Some(serde_json::from_str(&data)?)),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(e.into()),
        }
    }

    pub fn save(&self) -> Result<()> {
        let path = Self::config_path()?;
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let data = serde_json::to_string_pretty(self)?;
        fs::write(path, data)?;
        Ok(())
    }
}

pub async fn login_desktop(client: &LastFmClient) -> Result<(String, String)> {
    // Bind a local server to receive the callback
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let port = listener.local_addr()?.port();
    let callback_url = format!("http://127.0.0.1:{port}/callback");

    // Open browser using the web auth flow with a custom callback
    let auth_url = format!(
        "https://www.last.fm/api/auth/?api_key={}&cb={}",
        client.api_key,
        urlencod(&callback_url)
    );

    println!("Opening browser for Last.fm authorization...");
    println!("If it doesn't open, visit: {auth_url}");
    open::that(&auth_url).ok();
    println!("Waiting for authorization...");

    // Wait for the callback with the token
    let token = wait_for_callback(listener).await?;

    // Exchange token for session via auth.getSession
    let mut params = BTreeMap::new();
    params.insert("method".to_string(), "auth.getSession".to_string());
    params.insert("api_key".to_string(), client.api_key.clone());
    params.insert("token".to_string(), token);
    let api_sig = client.sign_call(&params);
    params.insert("api_sig".to_string(), api_sig);

    let resp: Value = client.get_signed(&params).await?;
    let session_key = resp["session"]["key"]
        .as_str()
        .ok_or("missing session key in auth.getSession response")?
        .to_string();
    let username = resp["session"]["name"]
        .as_str()
        .ok_or("missing username in auth.getSession response")?
        .to_string();

    Ok((session_key, username))
}

async fn wait_for_callback(listener: TcpListener) -> Result<String> {
    let (mut stream, _) = listener.accept().await?;

    let mut buf = vec![0u8; 4096];
    let n = stream.read(&mut buf).await?;
    let request = String::from_utf8_lossy(&buf[..n]);

    // Parse token from: GET /callback?token=xxx HTTP/1.1
    let token = request
        .lines()
        .next()
        .and_then(|line| line.split_whitespace().nth(1))
        .and_then(|path| {
            path.split('?')
                .nth(1)?
                .split('&')
                .find(|p| p.starts_with("token="))
                .map(|p| p.trim_start_matches("token=").to_string())
        })
        .ok_or("No token received in callback")?;

    let html = r#"<!DOCTYPE html>
<html>
<head><title>Last.fm CLI</title></head>
<body style="font-family: -apple-system, sans-serif; display: flex; justify-content: center; align-items: center; height: 100vh; margin: 0; background: #1b1b1b; color: #fff;">
<div style="text-align: center;">
<h1>&#10003; Authorized!</h1>
<p>You can close this tab and return to the terminal.</p>
</div>
</body>
</html>"#;

    let response = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        html.len(),
        html
    );
    stream.write_all(response.as_bytes()).await?;
    stream.shutdown().await?;

    Ok(token)
}

fn urlencod(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char);
            }
            _ => {
                out.push_str(&format!("%{b:02X}"));
            }
        }
    }
    out
}

pub async fn login_mobile(
    client: &LastFmClient,
    username: &str,
    password: &str,
) -> Result<(String, String)> {
    let mut params = BTreeMap::new();
    params.insert("method".to_string(), "auth.getMobileSession".to_string());
    params.insert("api_key".to_string(), client.api_key.clone());
    params.insert("username".to_string(), username.to_string());
    params.insert("password".to_string(), password.to_string());
    let api_sig = client.sign_call(&params);
    params.insert("api_sig".to_string(), api_sig);

    let resp: Value = client.post_form(&params).await?;
    let session_key = resp["session"]["key"]
        .as_str()
        .ok_or("missing session key in auth.getMobileSession response")?
        .to_string();
    let name = resp["session"]["name"]
        .as_str()
        .ok_or("missing username in auth.getMobileSession response")?
        .to_string();

    Ok((session_key, name))
}
