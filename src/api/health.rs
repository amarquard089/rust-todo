use utoipa_axum::{router::OpenApiRouter, routes};
use crate::HEALTH_TAG;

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
    // Here you would implement your actual database health check logic.
    // For demonstration purposes, we'll just return "OK".
    "OK"
}
