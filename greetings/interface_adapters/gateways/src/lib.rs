pub mod postgres;

use greeting_boundaries::output_boundary::GreetingItem;
use greeting_boundaries::{BoxFuture, GreetingGateway, GreetingGatewayError};
use greeting_entities::Greeting;

pub struct MemoryGreetingGateway {
    greetings: Vec<Greeting>,
}

impl MemoryGreetingGateway {
    pub fn new(greetings: Vec<Greeting>) -> Self {
        Self { greetings }
    }
}

impl GreetingGateway for MemoryGreetingGateway {
    fn list_greetings(&self) -> BoxFuture<'_, Result<Vec<GreetingItem>, GreetingGatewayError>> {
        Box::pin(async {
            Ok(self
                .greetings
                .iter()
                .map(|greeting| GreetingItem {
                    identifier: greeting.id.0,
                    message: greeting.message.clone(),
                })
                .collect())
        })
    }
}
