use axum::{
    extract::{Query, State},
    routing::get,
    Json, Router,
};
use serde::{Deserialize, Serialize};
use std::{fs, io, net::SocketAddr, sync::Arc, time::Duration};
use tokio::sync::RwLock;

const PAGE_URL: &str = "https://prts.wiki/w/%E9%87%87%E8%B4%AD%E4%B8%AD%E5%BF%83";
const CHECK_INTERVAL: Duration = Duration::from_secs(24 * 60 * 60);
const DEFAULT_PORT: u16 = 33399;

#[derive(Clone)]
struct AppState {
    page_content: Arc<RwLock<String>>,
}

#[derive(Deserialize)]
struct HaveQuery {
    have: Option<String>,
}

#[derive(Serialize)]
struct HaveResponse {
    message: &'static str,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let watch_terms = load_watch_terms()?;
    let state = AppState {
        page_content: Arc::new(RwLock::new(String::new())),
    };
    let client = reqwest::Client::builder()
        .user_agent("mizuki-gohome-listener/0.1")
        .build()?;

    tokio::spawn(run_monitor(state.clone(), client, watch_terms.clone()));

    let app = Router::new().route("/have", get(have)).with_state(state);

    let port = std::env::var("PORT")
        .ok()
        .and_then(|value| value.parse::<u16>().ok())
        .unwrap_or(DEFAULT_PORT);
    let host = std::env::var("HOST").unwrap_or_else(|_| "127.0.0.1".to_string());
    let addr: SocketAddr = format!("{host}:{port}").parse()?;
    let listener = tokio::net::TcpListener::bind(addr).await?;

    println!("server listening on http://{addr}");
    println!("watching: {}", watch_terms.join(", "));
    println!("try: http://{addr}/have?have={}", watch_terms.join(","));

    axum::serve(listener, app).await?;
    Ok(())
}

async fn have(Query(query): Query<HaveQuery>, State(state): State<AppState>) -> Json<HaveResponse> {
    let page_content = state.page_content.read().await;
    let needles = query
        .have
        .as_deref()
        .map(parse_have_list)
        .unwrap_or_default();
    let found = needles.iter().any(|needle| page_content.contains(needle));

    Json(HaveResponse {
        message: if found { "true" } else { "false" },
    })
}

async fn run_monitor(state: AppState, client: reqwest::Client, watch_terms: Vec<String>) {
    loop {
        match fetch_page(&client).await {
            Ok(content) => {
                let matched_terms = watch_terms
                    .iter()
                    .filter(|term| content.contains(term.as_str()))
                    .collect::<Vec<_>>();
                *state.page_content.write().await = content;

                if matched_terms.is_empty() {
                    println!("checked {PAGE_URL}: 未发现 {}", watch_terms.join(", "));
                } else {
                    for term in matched_terms {
                        println!("console.log(\"{term} 已出现在 {PAGE_URL}\")");
                    }
                }
            }
            Err(error) => {
                eprintln!("failed to check {PAGE_URL}: {error}");
            }
        }

        tokio::time::sleep(CHECK_INTERVAL).await;
    }
}

async fn fetch_page(client: &reqwest::Client) -> reqwest::Result<String> {
    client
        .get(PAGE_URL)
        .send()
        .await?
        .error_for_status()?
        .text()
        .await
}

fn load_watch_terms() -> io::Result<Vec<String>> {
    let raw_have = std::env::var("HAVE")
        .or_else(|_| std::env::var("have"))
        .or_else(|_| read_have_from_dotenv())?;

    let terms = parse_have_list(&raw_have);
    if terms.is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "HAVE must contain at least one item",
        ));
    }

    Ok(terms)
}

fn read_have_from_dotenv() -> io::Result<String> {
    let content = fs::read_to_string(".env").map_err(|error| {
        io::Error::new(
            error.kind(),
            format!("failed to read HAVE env var or .env in current directory: {error}"),
        )
    })?;

    content
        .lines()
        .filter_map(parse_env_line)
        .find_map(|(key, value)| key.eq_ignore_ascii_case("have").then_some(value))
        .ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                "missing HAVE=... or have=... in .env",
            )
        })
}

fn parse_env_line(line: &str) -> Option<(String, String)> {
    let trimmed = line.trim();
    if trimmed.is_empty() || trimmed.starts_with('#') {
        return None;
    }

    let (key, value) = trimmed.split_once('=')?;
    let value = value.trim();
    let value = value
        .strip_prefix('"')
        .and_then(|inner| inner.strip_suffix('"'))
        .or_else(|| {
            value
                .strip_prefix('\'')
                .and_then(|inner| inner.strip_suffix('\''))
        })
        .unwrap_or(value);

    Some((key.trim().to_string(), value.to_string()))
}

fn parse_have_list(value: &str) -> Vec<String> {
    value
        .split(',')
        .map(str::trim)
        .filter(|item| !item.is_empty())
        .map(ToString::to_string)
        .collect()
}
