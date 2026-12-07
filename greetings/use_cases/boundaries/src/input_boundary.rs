use crate::output_boundary::ListGreetingsOutputBoundary;
use crate::BoxFuture;

#[derive(Debug, PartialEq, Eq)]
pub struct ListGreetingsError;

impl std::fmt::Display for ListGreetingsError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("greetings are unavailable")
    }
}

impl std::error::Error for ListGreetingsError {}

pub trait ListGreetingsInputBoundary: Send + Sync {
    fn execute<'a>(
        &'a self,
        presenter: &'a mut dyn ListGreetingsOutputBoundary,
    ) -> BoxFuture<'a, Result<(), ListGreetingsError>>;
}
