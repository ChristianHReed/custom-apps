use axum::{
    extract::Json,
    http::StatusCode,
    response::Html,
    routing::{get, post},
    Router,
};
use custom_apps::{calculate, Calculation, DEFAULT_TARGET_HOURS};
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
struct CalculateRequest {
    hours: Vec<f64>,
    #[serde(default = "default_target")]
    target: f64,
}

fn default_target() -> f64 {
    DEFAULT_TARGET_HOURS
}

#[derive(Serialize)]
struct ApiCalculation {
    total: f64,
    difference: f64,
    suggested_hours: Vec<f64>,
    adjustments: Vec<f64>,
}

impl From<Calculation> for ApiCalculation {
    fn from(value: Calculation) -> Self {
        Self {
            total: value.total,
            difference: value.difference,
            suggested_hours: value.suggested_hours,
            adjustments: value.adjustments,
        }
    }
}

async fn index() -> Html<&'static str> {
    Html(include_str!("index.html"))
}

async fn calculate_hours(
    Json(request): Json<CalculateRequest>,
) -> Result<Json<ApiCalculation>, StatusCode> {
    if !(1.0..=168.0).contains(&request.target) {
        return Err(StatusCode::BAD_REQUEST);
    }
    if request.hours.len() != 5
        || request
            .hours
            .iter()
            .any(|hours| !hours.is_finite() || *hours < -1.0)
    {
        return Err(StatusCode::BAD_REQUEST);
    }

    Ok(Json(calculate(&request.hours, request.target).into()))
}

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/", get(index))
        .route("/api/calculate", post(calculate_hours));

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .expect("could not bind to 127.0.0.1:3000");

    println!("40-Hour Calculator running at http://127.0.0.1:3000");
    axum::serve(listener, app)
        .await
        .expect("server stopped unexpectedly");
}
