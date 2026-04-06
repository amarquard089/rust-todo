mod domains;
use domains::todo;

mod api;
// use api::v1::todos::router::router as todos_router;
use api::health::router as health_router;
use utoipa::OpenApi;
use utoipa_axum::router::OpenApiRouter;
use utoipa_redoc::{Redoc, Servable};
use utoipa_swagger_ui::SwaggerUi;


static TODO_TAG: &str = "todos";
static HEALTH_TAG: &str = "health";

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt().with_max_level(tracing::Level::DEBUG).init();

    #[derive(utoipa::OpenApi)]
    #[openapi(
        tags(
            (name = TODO_TAG, description = "Todo management endpoints."),
            (name = HEALTH_TAG, description = "Health check endpoint.")
        )
    )]
    struct ApiDoc;

    let (router, api) = OpenApiRouter::with_openapi(ApiDoc::openapi())
        .nest("/api/health", health_router())
        .split_for_parts();
    // .nest("api/v1/todos", todos_router())

    let router = router
        .merge(SwaggerUi::new("/swagger-ui").url("/api-docs/openapi.json", api.clone()))
        .merge(Redoc::with_url("/redoc", api.clone()));

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, router.into_make_service()).await.unwrap();
}


