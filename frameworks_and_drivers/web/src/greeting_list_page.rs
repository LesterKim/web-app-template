use askama::Template;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::{Html, IntoResponse};
use greeting_boundaries::input_boundary::ListGreetingsInputBoundary;
use greeting_presentation::{list_greetings, GreetingListViewModel};
use std::sync::Arc;

#[derive(Template)]
#[template(path = "greeting_list.html")]
struct GreetingListPage {
    view_model: GreetingListViewModel,
}

pub async fn show(State(input): State<Arc<dyn ListGreetingsInputBoundary>>) -> impl IntoResponse {
    let Ok(view_model) = list_greetings(input.as_ref()).await else {
        return (StatusCode::INTERNAL_SERVER_ERROR, "use case error").into_response();
    };
    match (GreetingListPage { view_model }).render() {
        Ok(body) => Html(body).into_response(),
        Err(_) => (StatusCode::INTERNAL_SERVER_ERROR, "template error").into_response(),
    }
}
