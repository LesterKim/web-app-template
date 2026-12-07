mod drivers;
mod dsl;

use cucumber::{given, then, when, World as _};
use dsl::GreetingScenario;

#[given(expr = "greeting {int} says {string}")]
fn available(scenario: &mut GreetingScenario, identifier: u64, message: String) {
    scenario.greeting_exists(identifier, message);
}

#[given("there are no greetings")]
fn empty(scenario: &mut GreetingScenario) {
    scenario.no_greetings_exist();
}

#[given("the greetings cannot be retrieved")]
fn unavailable(scenario: &mut GreetingScenario) {
    scenario.greetings_are_unavailable();
}

#[when("the visitor requests the greetings")]
async fn request(scenario: &mut GreetingScenario) {
    scenario.request_greetings().await;
}

#[then(expr = "the visitor receives greeting {int} saying {string}")]
fn received(scenario: &mut GreetingScenario, identifier: u64, message: String) {
    scenario.assert_greeting(identifier, message);
}

#[then("the visitor receives an empty list")]
fn received_empty(scenario: &mut GreetingScenario) {
    scenario.assert_empty_list();
}

#[then("the visitor learns the greetings are unavailable")]
fn failed(scenario: &mut GreetingScenario) {
    scenario.assert_unavailable();
}

#[tokio::main]
async fn main() {
    GreetingScenario::cucumber()
        .fail_on_skipped()
        .run_and_exit(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../specifications/features/greetings"
        ))
        .await;
}
