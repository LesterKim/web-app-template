use greeting_boundaries::input_boundary::{ListGreetingsError, ListGreetingsInputBoundary};
use greeting_boundaries::output_boundary::{ListGreetingsOutputBoundary, ListGreetingsOutputData};
use greeting_boundaries::telemetry::GreetingTelemetry;
use greeting_boundaries::{BoxFuture, GreetingGateway};
use std::sync::Arc;

pub struct ListGreetingsInteractor {
    gateway: Arc<dyn GreetingGateway>,
    telemetry: Arc<dyn GreetingTelemetry>,
}

impl ListGreetingsInteractor {
    pub fn new(gateway: Arc<dyn GreetingGateway>, telemetry: Arc<dyn GreetingTelemetry>) -> Self {
        Self { gateway, telemetry }
    }

    async fn list_greetings(
        &self,
        presenter: &mut dyn ListGreetingsOutputBoundary,
    ) -> Result<(), ListGreetingsError> {
        let span = self.telemetry.start_list_greetings();
        match self.gateway.list_greetings().await {
            Ok(greetings) => {
                let count = greetings.len();
                presenter.present(ListGreetingsOutputData { greetings });
                span.listed(count);
                Ok(())
            }
            Err(_) => {
                span.unavailable();
                Err(ListGreetingsError)
            }
        }
    }
}

impl ListGreetingsInputBoundary for ListGreetingsInteractor {
    fn execute<'a>(
        &'a self,
        presenter: &'a mut dyn ListGreetingsOutputBoundary,
    ) -> BoxFuture<'a, Result<(), ListGreetingsError>> {
        Box::pin(self.list_greetings(presenter))
    }
}
