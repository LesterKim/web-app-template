use crate::output_boundary::GreetingItem;
use std::future::Future;
use std::pin::Pin;

pub mod input_boundary;
pub mod output_boundary;
pub mod telemetry;

pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

#[derive(Clone, Debug)]
pub struct GreetingGatewayError(pub &'static str);

impl std::fmt::Display for GreetingGatewayError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.0)
    }
}

impl std::error::Error for GreetingGatewayError {}

pub trait GreetingGateway: Send + Sync {
    fn list_greetings(&self) -> BoxFuture<'_, Result<Vec<GreetingItem>, GreetingGatewayError>>;
}
