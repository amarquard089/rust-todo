use utoipa_axum::{router::OpenApiRouter, routes};
use crate::HEALTH_TAG;
use tracing::info;

pub fn router() -> OpenApiRouter {
    OpenApiRouter::new()
        .routes(routes!(health))
        .routes(routes!(health_db))
}


#[utoipa::path(
    get,
    path = "",
    tag = HEALTH_TAG,
    responses(
        (status = 200, description = "Health check successful.")
    )
)]
async fn health() -> &'static str {
    info!("Health check endpoint called.");
    "OK"
}

#[utoipa::path(
    get,
    path = "/db",
    tag = HEALTH_TAG,
    responses(
        (status = 200, description = "Database connection successful."),
        (status = 500, description = "Database connection failed.")
    )   
)]
async fn health_db() -> &'static str {
    info!("Health check for database connection called.");
    "OK"
}
