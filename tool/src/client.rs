use crate::paths::Day;
use anyhow::{bail, Context, Result};
use reqwest::{blocking::Client as Http, header, redirect::Policy, StatusCode};
use std::{path::PathBuf, time::Duration};

pub struct Client {
    http: Http,
}

fn session_file() -> Option<PathBuf> {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| {
            std::env::var_os("HOME")
                .or_else(|| std::env::var_os("USERPROFILE"))
                .map(|h| PathBuf::from(h).join(".config"))
        })?;
    Some(base.join("aoc").join("session"))
}

/// The session cookie is read from `AOC_SESSION`, else from `~/.config/aoc/session`
/// (outside the repo on purpose). It is never written anywhere by this tool.
fn load_session() -> Result<String> {
    if let Ok(s) = std::env::var("AOC_SESSION") {
        if !s.trim().is_empty() {
            return Ok(s.trim().to_string());
        }
    }
    if let Some(p) = session_file() {
        if let Ok(s) = std::fs::read_to_string(&p) {
            if !s.trim().is_empty() {
                return Ok(s.trim().to_string());
            }
        }
    }
    let where_ = session_file()
        .map(|p| p.display().to_string())
        .unwrap_or_else(|| "~/.config/aoc/session".into());
    bail!("no session cookie found: set AOC_SESSION or put it in {where_}")
}

impl Client {
    pub fn new() -> Result<Self> {
        let session = load_session()?;
        if !session.chars().all(|c| c.is_ascii_alphanumeric()) {
            bail!("session cookie looks malformed (expected only letters and digits)");
        }
        let mut cookie = header::HeaderValue::from_str(&format!("session={session}"))
            .context("invalid session cookie")?;
        cookie.set_sensitive(true);
        let mut headers = header::HeaderMap::new();
        headers.insert(header::COOKIE, cookie);

        // AoC asks automated tools to identify themselves with contact info.
        let ua = std::env::var("AOC_USER_AGENT").unwrap_or_else(|_| {
            "aoc-scaffold (set AOC_USER_AGENT to your repo URL or email)".to_string()
        });

        let http = Http::builder()
            .user_agent(ua)
            .default_headers(headers)
            .redirect(Policy::none())
            .timeout(Duration::from_secs(20))
            .build()?;
        Ok(Self { http })
    }

    fn get(&self, url: &str) -> Result<String> {
        let resp = self
            .http
            .get(url)
            .send()
            .with_context(|| format!("request to {url} failed"))?;
        match resp.status() {
            StatusCode::OK => Ok(resp.text()?),
            StatusCode::NOT_FOUND => {
                bail!("404 for {url}: the puzzle isn't unlocked yet, or that day doesn't exist")
            }
            StatusCode::BAD_REQUEST | StatusCode::INTERNAL_SERVER_ERROR => bail!(
                "{} for {url}: your session cookie is probably missing or expired",
                resp.status()
            ),
            s => bail!("unexpected status {s} for {url}"),
        }
    }

    pub fn input(&self, d: &Day) -> Result<String> {
        self.get(&format!(
            "https://adventofcode.com/{}/day/{}/input",
            d.year, d.day
        ))
    }

    pub fn puzzle_page(&self, d: &Day) -> Result<String> {
        self.get(&format!(
            "https://adventofcode.com/{}/day/{}",
            d.year, d.day
        ))
    }
}
