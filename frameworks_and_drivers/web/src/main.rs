mod configuration;
mod greeting_list_page;
mod http;

use greeting_boundaries::GreetingGateway;
use greeting_entities::Greeting;
use greeting_gateways::postgres::PostgresGreetingGateway;
use greeting_gateways::MemoryGreetingGateway;
use list_greetings::ListGreetingsInteractor;
use opentelemetry_sdk::{trace::SdkTracerProvider, Resource};
use std::error::Error;
use std::sync::Arc;
use web::telemetry::OpenTelemetryGreetings;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let configuration = configuration::Configuration::from_environment();

    let gateway: Arc<dyn GreetingGateway> = match configuration.database_url {
        Some(url) => Arc::new(PostgresGreetingGateway::connect(&url).await?),
        None => Arc::new(MemoryGreetingGateway::new(vec![Greeting::new(
            1,
            "Hello from Clean Architecture",
        )])),
    };
    let exporter = opentelemetry_otlp::SpanExporter::builder()
        .with_http()
        .build()?;
    let provider = SdkTracerProvider::builder()
        .with_resource(
            Resource::builder()
                .with_service_name("greetings-web")
                .build(),
        )
        .with_batch_exporter(exporter)
        .build();
    let telemetry = Arc::new(OpenTelemetryGreetings::new(&provider));
    let list_greetings = Arc::new(ListGreetingsInteractor::new(gateway, telemetry));
    let listener = tokio::net::TcpListener::bind(configuration.address).await?;
    axum::serve(listener, http::router(list_greetings))
        .with_graceful_shutdown(shutdown_signal())
        .await?;
    provider.shutdown()?;
    Ok(())
}

async fn shutdown_signal() {
    #[cfg(unix)]
    {
        let mut termination =
            tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
                .expect("register SIGTERM handler");
        tokio::select! {
            _ = tokio::signal::ctrl_c() => (),
            _ = termination.recv() => (),
        }
    }
    #[cfg(not(unix))]
    tokio::signal::ctrl_c()
        .await
        .expect("register shutdown handler");
}
