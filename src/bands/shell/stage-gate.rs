use crate::bands::xenia_discovery::XeniaStatusService;
use axum::extract::State;
use crate::bands::contracts::AppState;
use axum::Json;
use axum::body::Body;
use axum::http::{header, HeaderValue, Method, StatusCode, Uri};
use axum::response::{Html, IntoResponse, Response};
use crate::bands::caduceus::caduceus_http;
use super::document_1::shell_document_1;
use super::document_2::CROWN_VENDOR_HEAD;
use super::document_4_tail::crown_drive_templates;
use super::render::{
    crown_chrome_js, crown_theme_js, CROWN_CONTENT_SECURITY_POLICY, CROWN_HTMX_SCRIPT_PATH,
    render_crown_face_body, shell_ux_css,
};

pub(crate) const CROWN_STAGE_SCRIPT_PATH: &str = "/static/crown/stage.js";

const CROWN_STAGE_LOADER_JS: &str = include_str!("stage-gate.js");

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FaceStage {
    Face,
    Vault,
}

pub(crate) async fn face_stage() -> FaceStage {
    let named = caduceus_http(
        "POST",
        "/api/v1/appliance/exousia-attendance/status-vault-unlock-and-pin-required-in-one-read",
    ).await;
    if named.ok {
        if let Some(unlock_required) = named
            .body
            .get("vault")
            .and_then(|vault| vault.get("unlock_required"))
            .and_then(serde_json::Value::as_bool)
        {
            return if unlock_required { FaceStage::Vault } else { FaceStage::Face };
        }
    }
    let readback = caduceus_http("GET", "/api/v1/access/gate").await;
    if !readback.ok
        || readback
            .body
            .get("vault")
            .and_then(|vault| vault.get("unlock_required"))
            .and_then(serde_json::Value::as_bool)
            != Some(true)
    {
        return FaceStage::Face;
    }
    FaceStage::Vault
}

pub(crate) async fn face_stage_async() -> FaceStage {
    face_stage().await
}

pub(crate) async fn face_stage_fallback(method: Method, uri: Uri) -> Response {
    if matches!(face_stage_async().await, FaceStage::Vault) {
        return face_stage_locked_response();
    }
    let normalized = uri.path().to_string();
    if normalized.starts_with("/api/") {
        return (
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({
                "schema": "coronatio.api.error.v1",
                "error": "api route not found",
                "path": normalized,
                "method": method.as_str(),
                "policy": "API clients receive JSON 404; website endpoints must be explicitly registered Rust routes"
            })),
        )
            .into_response();
    }
    (
        StatusCode::NOT_FOUND,
        [(header::CACHE_CONTROL, "no-store")],
        "Not Found",
    )
        .into_response()
}

fn face_stage_exempts_gate(method: &Method, path: &str) -> bool {
    path == "/static"
        || path.starts_with("/static/")
        || (*method == Method::GET && matches!(path, "/" | "/health" | "/stage" | "/favicon.ico"))
        || (*method == Method::POST && path == "/api/v1/storage/vault/unlock")
}

pub(crate) async fn face_stage_route_gate(request: axum::http::Request<Body>, next: axum::middleware::Next) -> Response {
    if face_stage_exempts_gate(request.method(), request.uri().path()) {
        return next.run(request).await;
    }
    if matches!(face_stage_async().await, FaceStage::Vault) {
        return face_stage_locked_response();
    }
    next.run(request).await
}

fn face_stage_locked_response() -> Response {
    (
        StatusCode::LOCKED,
        Json(serde_json::json!({ "code": "face-stage-vault" })),
    )
        .into_response()
}

pub(crate) fn face_stage_html_response(markup: String) -> Response {
    let mut response = Html(markup).into_response();
    response.headers_mut().insert(
        header::CONTENT_SECURITY_POLICY,
        HeaderValue::from_static(CROWN_CONTENT_SECURITY_POLICY),
    );
    response
        .headers_mut()
        .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    response
}

pub(crate) async fn crown_stage_route(State(state): State<AppState>) -> Response {
    let markup = match face_stage().await {
        FaceStage::Vault => render_stage_fragment(),
        FaceStage::Face => render_crown_face_fragment(&state.xenia_status).await,
    };
    let mut response = face_stage_html_response(markup);
    // A document may have been locked since the previous binary was running.
    // Give the loader the asset URLs that go with this fresh face fragment.
    response.headers_mut().insert(
        "x-coronatio-crown-chrome",
        HeaderValue::from_str(&crown_chrome_js().path).expect("hashed chrome path is a valid header"),
    );
    response.headers_mut().insert(
        "x-coronatio-crown-theme",
        HeaderValue::from_str(&crown_theme_js().path).expect("hashed theme path is a valid header"),
    );
    response
}

pub(crate) async fn crown_stage_script_route() -> impl IntoResponse {
    (
        [(header::CONTENT_TYPE, "application/javascript; charset=utf-8")],
        CROWN_STAGE_LOADER_JS,
    )
}

fn render_stage_fragment() -> String {
    use maud::{html, Render};
    use xenia_kit::fragment::DataSeat;
    use xenia_kit::composite::{PaneFrame, PaneTone};
    use xenia_kit::ux::{Button, ButtonTone, Form, Input, Size};

    let seat = |name| DataSeat::new(name, None).expect("valid Vault stage data seat");
    let form = Form {
        method_post: true,
        autocomplete: Some("off".into()),
        seats: vec![seat("data-stage-vault-form")],
        body: html! {
            label for="face-stage-vault-password" { "Vault password" }
            (Input {
                id: Some("face-stage-vault-password".into()),
                label: None,
                kind: Some("password".into()),
                size: Some(Size::Medium),
                autocomplete: Some("current-password".into()),
                seats: vec![seat("data-stage-vault-password")],
                allow_password_manager: true,
                ..Input::default()
            })
            (Button {
                tone: Some(ButtonTone::Primary),
                size: Some(Size::Medium),
                full_width: false,
                disabled: true,
                button_type: false,
                seats: vec![seat("data-stage-vault-submit")],
                ..Button::new("Unlock Vault")
            })
        },
        ..Form::default()
    }
    .render();
    let frame = PaneFrame {
        tone: PaneTone::Accent,
        title: Some("Unlock encrypted storage".into()),
        body: html! {
            p { "Unlock the vault to continue to HOMESERVER." }
            p { small {
                "On your first boot, enter your Appliance Skeleton Key passphrase or see the "
                a href="https://docs.home.arpa/" target="_blank" rel="noopener noreferrer" { "local manual" }
                "."
            } }
            (form)
            p class="vault-unlock-result" data-stage-vault-result aria-live="polite" {}
        },
        ..PaneFrame::default()
    }
    .render()
    .into_string();

    format!(
        r#"<section class="pane active stage-vault" data-face-stage="vault" aria-label="Vault unlock">
  <div class="vault-unlock-panel">
    {frame}
  </div>
</section>"#,
    )
}

fn stage_theme_properties() -> &'static str {
    static PROPERTIES: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    PROPERTIES.get_or_init(|| {
        let Ok(catalog) = serde_json::from_str::<serde_json::Value>(xenia_kit::style::THEME_CATALOG) else {
            return String::new();
        };
        let Some(theme) = catalog.get("default").and_then(|value| value.as_str())
            .and_then(|default| catalog.get("themes")?.get(default)?.as_object()) else {
            return String::new();
        };
        let mut properties = String::new();
        for (key, value) in theme {
            if let Some(value) = value.as_str() {
                properties.push_str(&format!("      --theme-{key}: {value};\n"));
            }
        }
        properties.push_str("      --theme-accent-soft: color-mix(in srgb, var(--theme-accent) 16%, transparent);\n");
        for (key, property) in [("primary", "primary-rgb"), ("background", "background-rgb")] {
            if let Some(hex) = theme.get(key).and_then(|value| value.as_str()).map(str::trim).and_then(|value| value.strip_prefix('#')).filter(|value| value.len() == 6 && value.bytes().all(|byte| byte.is_ascii_hexdigit())) {
                if let Ok(number) = u32::from_str_radix(hex, 16) {
                    properties.push_str(&format!("      --theme-{property}: {}, {}, {};\n", (number >> 16) & 255, (number >> 8) & 255, number & 255));
                }
            }
        }
        properties
    })
}

pub(crate) fn render_stage_document() -> String {
    let mut document = shell_document_1().to_string();
    // The locked stage paints from the kit before the face's theme script runs.
    document.push_str("  <style>\n    :root {\n");
    document.push_str(stage_theme_properties());
    document.push_str(r#"    }
    .pane.active.stage-vault { display: block; opacity: 1; transform: none; }
"#);
    let css = &shell_ux_css().path;
    document.push_str(&format!(
        r#"  </style>
  <link rel="stylesheet" href="{css}">
{CROWN_VENDOR_HEAD}</head>
<body>
  <div class="stage-app" data-stage-root data-admin-mode="false">
"#,
    ));
    document.push_str(&render_stage_fragment());
    document.push_str(
        &format!(
            "\n  </div>\n  <script defer src=\"{}\" data-htmx-organ=\"2.0.10\"></script>\n  <script defer src=\"{}\" data-coronatio-stage-loader></script>\n</body>\n</html>",
            CROWN_HTMX_SCRIPT_PATH, CROWN_STAGE_SCRIPT_PATH
        ),
    );
    document
}

async fn render_crown_face_fragment(xenia_status: &XeniaStatusService) -> String {
    let body = render_crown_face_body(xenia_status).await;
    let drive_templates = crown_drive_templates();
    format!("{}\n  {drive_templates}", body.trim())
}
