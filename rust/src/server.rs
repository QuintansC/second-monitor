use axum::{
    body::{Body, Bytes},
    extract::{Form, Query, Request, State},
    http::{header, HeaderValue, StatusCode},
    middleware::{self, Next},
    response::{Html, IntoResponse, Redirect, Response},
    routing::{get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::sync::Arc;
use tokio::sync::RwLock;
use tokio::time::MissedTickBehavior;
use tokio_stream::wrappers::ReceiverStream;
use uuid::Uuid;
use anyhow::Result;

use crate::{capture, cursor, encoder, input};

const INDEX_HTML: &str = include_str!("../templates/index.html");
const LOGIN_HTML: &str = include_str!("../templates/login.html");

#[derive(Clone)]
pub struct AppState {
    pub password: String,
    pub sessions: Arc<RwLock<HashSet<String>>>,
    pub frame_rx: tokio::sync::watch::Receiver<Option<capture::Frame>>,
    pub input_tx: std::sync::mpsc::SyncSender<input::InputEvent>,
}

pub async fn run(
    port:     u16,
    password: String,
    frame_rx: tokio::sync::watch::Receiver<Option<capture::Frame>>,
    input_tx: std::sync::mpsc::SyncSender<input::InputEvent>,
) -> Result<()> {
    let state = AppState {
        password,
        sessions: Arc::new(RwLock::new(HashSet::new())),
        frame_rx,
        input_tx,
    };

    let protected = Router::new()
        .route("/", get(index_handler))
        .route("/api/monitors", get(monitors_handler))
        .route("/stream", get(stream_handler))
        .route("/api/input", post(input_handler))
        .route_layer(middleware::from_fn_with_state(
            state.clone(),
            auth_middleware,
        ));

    let app = Router::new()
        .route("/login", get(login_get_handler).post(login_post_handler))
        .merge(protected)
        .with_state(state);

    let addr = format!("0.0.0.0:{}", port);
    let listener = tokio::net::TcpListener::bind(&addr).await?;

    tracing::info!("Servidor escutando em http://{}", addr);

    axum::serve(listener, app).await?;

    Ok(())
}

async fn auth_middleware(
    State(state): State<AppState>,
    req: Request,
    next: Next,
) -> Response {
    let token = req
        .headers()
        .get(header::COOKIE)
        .and_then(|v| v.to_str().ok())
        .and_then(parse_session_cookie);

    if let Some(token) = token {
        let sessions = state.sessions.read().await;
        if sessions.contains(&token) {
            return next.run(req).await;
        }
    }

    Redirect::to("/login").into_response()
}

fn parse_session_cookie(cookie_str: &str) -> Option<String> {
    cookie_str
        .split(';')
        .find_map(|part| {
            part.trim()
                .strip_prefix("session=")
                .map(|v| v.to_string())
        })
}

async fn index_handler() -> Html<&'static str> {
    Html(INDEX_HTML)
}

async fn login_get_handler() -> Html<&'static str> {
    Html(LOGIN_HTML)
}

#[derive(Deserialize)]
struct LoginForm {
    password: String,
}

async fn login_post_handler(
    State(state): State<AppState>,
    Form(form): Form<LoginForm>,
) -> Response {
    if form.password != state.password {
        return Redirect::to("/login?error=1").into_response();
    }

    let token = Uuid::new_v4().to_string();
    state.sessions.write().await.insert(token.clone());

    let cookie = format!(
        "session={}; Path=/; HttpOnly; SameSite=Strict",
        token
    );

    axum::http::Response::builder()
        .status(StatusCode::SEE_OTHER)
        .header(header::LOCATION, "/")
        .header(
            header::SET_COOKIE,
            HeaderValue::from_str(&cookie).expect("UUID é sempre ASCII válido"),
        )
        .body(axum::body::Body::empty())
        .expect("resposta de login é sempre válida")
}

#[derive(Serialize)]
struct MonitorInfo {
    index:  usize,
    width:  u32,
    height: u32,
}

async fn monitors_handler() -> impl IntoResponse {
    match capture::list_monitors() {
        Ok(monitors) => {
            let infos: Vec<MonitorInfo> = monitors
                .iter()
                .map(|m| MonitorInfo { index: m.index, width: m.width, height: m.height })
                .collect();
            Json(infos).into_response()
        }
        Err(e) => {
            tracing::error!("Falha ao listar monitores: {:#}", e);
            (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response()
        }
    }
}

#[derive(Deserialize)]
struct StreamParams {
    fps:        Option<u32>,
    quality:    Option<u8>,
    resolution: Option<String>,
}

fn parse_resolution(s: &str) -> Option<(u32, u32)> {
    let (w, h) = s.split_once('x')?;
    Some((w.parse().ok()?, h.parse().ok()?))
}

async fn stream_handler(
    State(state): State<AppState>,
    Query(params): Query<StreamParams>,
) -> impl IntoResponse {
    let fps     = params.fps.unwrap_or(30).clamp(1, 60);
    let quality = params.quality.unwrap_or(75).clamp(10, 95);
    let target  = params.resolution.as_deref().and_then(parse_resolution);

    let frame_rx = state.frame_rx.clone();
    let (tx, rx) = tokio::sync::mpsc::channel::<Result<Bytes, std::io::Error>>(4);

    tokio::spawn(async move {
        let period = std::time::Duration::from_millis(1000 / fps as u64);
        let mut ticker = tokio::time::interval(period);
        ticker.set_missed_tick_behavior(MissedTickBehavior::Skip);

        loop {
            ticker.tick().await;

            let frame = frame_rx.borrow().clone();
            let Some(frame) = frame else { continue; };

            // Lê o cursor antes de mover para spawn_blocking
            let cursor_state = cursor::get_cursor_info();

            // Encode é CPU-intensivo: delega para o thread pool de blocking
            // para não bloquear o runtime async do tokio
            let encode_result = tokio::task::spawn_blocking(move || {
                encoder::encode_jpeg(
                    &frame.data,
                    frame.width,
                    frame.height,
                    quality,
                    target,
                    cursor_state.as_ref(),
                )
            }).await;

            let jpeg = match encode_result {
                Ok(Ok(j))  => j,
                Ok(Err(e)) => { tracing::error!("Encode falhou: {}", e); continue; }
                Err(_)     => { tracing::error!("Encode thread panicked"); continue; }
            };

            let boundary = format!(
                "--frame\r\nContent-Type: image/jpeg\r\nContent-Length: {}\r\n\r\n",
                jpeg.len()
            );

            if tx.send(Ok(Bytes::from(boundary.into_bytes()))).await.is_err() { break; }
            if tx.send(Ok(Bytes::from(jpeg))).await.is_err() { break; }
            if tx.send(Ok(Bytes::from_static(b"\r\n"))).await.is_err() { break; }
        }

        tracing::debug!("Stream encerrado (cliente desconectou)");
    });

    let body = Body::from_stream(ReceiverStream::new(rx));

    axum::http::Response::builder()
        .header("Content-Type",  "multipart/x-mixed-replace; boundary=frame")
        .header("Cache-Control", "no-store, no-cache, must-revalidate")
        .header("Connection",    "close")
        .body(body)
        .expect("resposta MJPEG é sempre válida")
}

async fn input_handler(
    State(state): State<AppState>,
    Json(event): Json<input::InputEvent>,
) -> impl IntoResponse {
    // try_send: não bloqueia se o canal estiver cheio — descarta o evento
    // (preferível a bloquear uma thread async com input de alta frequência)
    let _ = state.input_tx.try_send(event);
    StatusCode::OK
}
