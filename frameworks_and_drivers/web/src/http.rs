use axum::routing::get;
use axum::Router;
use greeting_boundaries::input_boundary::ListGreetingsInputBoundary;
use std::sync::Arc;
use tower_http::services::ServeDir;

use crate::greeting_list_page;

pub fn router(list_greetings: Arc<dyn ListGreetingsInputBoundary>) -> Router {
    Router::new()
        .route("/", get(greeting_list_page::show))
        .with_state(list_greetings)
        .nest_service(
            "/static",
            ServeDir::new("frameworks_and_drivers/web/static"),
        )
}
