use std::collections::BTreeMap;

use md5::{Digest, Md5};

pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

const API_ROOT: &str = "https://ws.audioscrobbler.com/2.0/";

pub struct LastFmClient {
    pub api_key: String,
    api_secret: String,
    session_key: Option<String>,
    http: reqwest::Client,
}

impl LastFmClient {
    pub fn new(api_key: String, api_secret: String) -> Result<Self> {
        let http = reqwest::Client::builder()
            .user_agent("lastfm-cli/0.1.0")
            .build()
            .map_err(|e| -> Box<dyn std::error::Error> {
                format!("failed to build HTTP client: {e}").into()
            })?;

        Ok(Self {
            api_key,
            api_secret,
            session_key: None,
            http,
        })
    }

    pub fn with_session(mut self, sk: String) -> Self {
        self.session_key = Some(sk);
        self
    }

    pub fn sign_call(&self, params: &BTreeMap<String, String>) -> String {
        let mut sig = String::new();
        for (k, v) in params {
            if k == "format" || k == "callback" {
                continue;
            }
            sig.push_str(k);
            sig.push_str(v);
        }
        sig.push_str(&self.api_secret);

        let hash = Md5::digest(sig.as_bytes());
        format!("{hash:x}")
    }

    pub async fn get(&self, params: &[(&str, &str)]) -> Result<serde_json::Value> {
        let mut query: Vec<(&str, &str)> = params.to_vec();
        let api_key = self.api_key.clone();
        query.push(("api_key", &api_key));
        query.push(("format", "json"));

        let resp = self.http.get(API_ROOT).query(&query).send().await?;
        let status = resp.status();
        let body = resp.text().await?;
        let json: serde_json::Value = serde_json::from_str(&body)
            .map_err(|_| format!("HTTP {status}: {}", &body[..body.len().min(200)]))?;

        if let Some(err) = json.get("error") {
            let msg = json
                .get("message")
                .and_then(|m| m.as_str())
                .unwrap_or("unknown error");
            return Err(format!("Last.fm API error {err}: {msg}").into());
        }

        Ok(json)
    }

    pub async fn get_auth(&self, params: &[(&str, &str)]) -> Result<serde_json::Value> {
        let sk = self
            .session_key
            .as_ref()
            .ok_or("Not logged in. Run `lastfm-cli login` first.")?;
        let mut map = BTreeMap::new();
        for (k, v) in params {
            map.insert(k.to_string(), v.to_string());
        }
        map.insert("api_key".to_string(), self.api_key.clone());
        map.insert("sk".to_string(), sk.clone());
        let sig = self.sign_call(&map);
        map.insert("api_sig".to_string(), sig);
        map.insert("format".to_string(), "json".to_string());

        let resp = self.http.get(API_ROOT).query(&map).send().await?;
        let status = resp.status();
        let body = resp.text().await?;
        let json: serde_json::Value = serde_json::from_str(&body)
            .map_err(|_| format!("HTTP {status}: {}", &body[..body.len().min(200)]))?;

        if let Some(err) = json.get("error") {
            let msg = json
                .get("message")
                .and_then(|m| m.as_str())
                .unwrap_or("unknown error");
            return Err(format!("Last.fm API error {err}: {msg}").into());
        }

        Ok(json)
    }

    pub async fn get_signed(&self, params: &BTreeMap<String, String>) -> Result<serde_json::Value> {
        let mut query: Vec<(String, String)> =
            params.iter().map(|(k, v)| (k.clone(), v.clone())).collect();
        query.push(("format".to_string(), "json".to_string()));

        let resp = self.http.get(API_ROOT).query(&query).send().await?;
        let status = resp.status();
        let body = resp.text().await?;
        let json: serde_json::Value = serde_json::from_str(&body)
            .map_err(|_| format!("HTTP {status}: {}", &body[..body.len().min(200)]))?;

        if let Some(err) = json.get("error") {
            let msg = json
                .get("message")
                .and_then(|m| m.as_str())
                .unwrap_or("unknown error");
            return Err(format!("Last.fm API error {err}: {msg}").into());
        }

        Ok(json)
    }

    pub async fn post_form(&self, params: &BTreeMap<String, String>) -> Result<serde_json::Value> {
        let mut map = params.clone();
        map.insert("format".to_string(), "json".to_string());

        let resp = self.http.post(API_ROOT).form(&map).send().await?;
        let status = resp.status();
        let body = resp.text().await?;
        let json: serde_json::Value = serde_json::from_str(&body)
            .map_err(|_| format!("HTTP {status}: {}", &body[..body.len().min(200)]))?;

        if let Some(err) = json.get("error") {
            let msg = json
                .get("message")
                .and_then(|m| m.as_str())
                .unwrap_or("unknown error");
            return Err(format!("Last.fm API error {err}: {msg}").into());
        }

        Ok(json)
    }

    pub async fn post_signed(&self, params: &[(&str, &str)]) -> Result<serde_json::Value> {
        let mut map = BTreeMap::new();
        for (k, v) in params {
            map.insert(k.to_string(), v.to_string());
        }
        map.insert("api_key".to_string(), self.api_key.clone());
        if let Some(sk) = &self.session_key {
            map.insert("sk".to_string(), sk.clone());
        }

        let sig = self.sign_call(&map);
        map.insert("api_sig".to_string(), sig);
        map.insert("format".to_string(), "json".to_string());

        let resp = self.http.post(API_ROOT).form(&map).send().await?;
        let status = resp.status();
        let body = resp.text().await?;
        let json: serde_json::Value = serde_json::from_str(&body)
            .map_err(|_| format!("HTTP {status}: {}", &body[..body.len().min(200)]))?;

        if let Some(err) = json.get("error") {
            let msg = json
                .get("message")
                .and_then(|m| m.as_str())
                .unwrap_or("unknown error");
            return Err(format!("Last.fm API error {err}: {msg}").into());
        }

        Ok(json)
    }
}
