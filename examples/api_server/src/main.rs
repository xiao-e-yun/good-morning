use axum::{
    extract::Json,
    response::Html,
    routing::get,
    Router,
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::Mutex;

use good_morning::GoodMorning;

#[derive(Debug, Serialize, Deserialize)]
struct GenerateRequest {
    required: Option<Vec<String>>,
    variables: HashMap<String, String>,
}

#[derive(Debug, Serialize, Deserialize)]
struct GenerateResponse {
    text: String,
}

// Shared state
type AppState = Arc<Mutex<GoodMorning>>;

#[tokio::main]
async fn main() {
    // Initialize GoodMorning with templates
    let mut gm = GoodMorning::new();
    if let Err(e) = gm.load_templates_from_file("assets/templates.txt") {
        eprintln!("Failed to load templates: {}", e);
    }

    let state = Arc::new(Mutex::new(gm));

    // Build router
    let app = Router::new()
        .route("/", get(get_root).post(post_generate))
        .route("/modifiers", get(get_modifiers))
        .route("/variables", get(get_variables))
        .route("/templates", get(get_templates))
        .with_state(state);

    // Start server
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000")
        .await
        .unwrap();

    println!("Server running at http://127.0.0.1:3000");
    axum::serve(listener, app).await.unwrap();
}

// GET / - Serve index.html (API Playground)
async fn get_root() -> Html<&'static str> {
    let html = include_str!("../assets/index.html");
    Html(html)
}

// POST / - Generate text with required and variables
async fn post_generate(
    axum::extract::State(state): axum::extract::State<AppState>,
    Json(payload): Json<GenerateRequest>,
) -> Json<GenerateResponse> {
    let gm = state.lock().await;

    let text = match payload.required {
        Some(required) => gm.execute_with_required(&payload.variables, required),
        None => gm.execute(&payload.variables),
    }.unwrap_or_else(|e| format!("Error: {}", e));

    Json(GenerateResponse { text })
}

// GET /modifiers - List all available modifiers
async fn get_modifiers(axum::extract::State(state): axum::extract::State<AppState>) -> Json<Vec<String>> {
    let gm = state.lock().await;
    let modifiers: Vec<String> = gm
        .modifiers
        .keys()
        .map(|k| k.to_string())
        .collect();

    Json(modifiers)
}

// GET /variables - List all variables used in templates
async fn get_variables(axum::extract::State(state): axum::extract::State<AppState>) -> Json<Vec<String>> {
    let gm = state.lock().await;
    let mut variables: std::collections::HashSet<String> = std::collections::HashSet::new();

    for template in &gm.templates {
        for node in template.nodes() {
            match node {
                good_morning::template::TemplateNode::Variable { name, .. } => {
                    variables.insert(name.clone());
                }
                _ => {}
            }
        }
    }

    let mut vars: Vec<String> = variables.into_iter().collect();
    vars.sort();
    Json(vars)
}

// GET /templates - List all templates
async fn get_templates(axum::extract::State(state): axum::extract::State<AppState>) -> Json<Vec<String>> {
    let gm = state.lock().await;
    let templates: Vec<String> = gm
        .templates
        .iter()
        .map(|t| t.to_string())
        .collect();

    Json(templates)
}