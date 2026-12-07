use futures::executor::block_on;
use greeting_boundaries::input_boundary::ListGreetingsInputBoundary;
use greeting_boundaries::output_boundary::GreetingItem;
use greeting_boundaries::output_boundary::{ListGreetingsOutputBoundary, ListGreetingsOutputData};
use greeting_boundaries::telemetry::{GreetingListSpan, GreetingTelemetry};
use greeting_boundaries::{BoxFuture, GreetingGateway, GreetingGatewayError};
use list_greetings::ListGreetingsInteractor;
use std::sync::Arc;

struct StoredGreetings(Result<Vec<GreetingItem>, GreetingGatewayError>);

impl GreetingGateway for StoredGreetings {
    fn list_greetings(&self) -> BoxFuture<'_, Result<Vec<GreetingItem>, GreetingGatewayError>> {
        Box::pin(async { self.0.clone() })
    }
}

#[derive(Default)]
struct CapturingPresenter(Option<ListGreetingsOutputData>);

impl ListGreetingsOutputBoundary for CapturingPresenter {
    fn present(&mut self, output: ListGreetingsOutputData) {
        self.0 = Some(output);
    }
}

struct DiscardedTrace;

impl GreetingTelemetry for DiscardedTrace {
    fn start_list_greetings(&self) -> Box<dyn GreetingListSpan> {
        Box::new(DiscardedTrace)
    }
}

impl GreetingListSpan for DiscardedTrace {
    fn listed(self: Box<Self>, _count: usize) {}
    fn unavailable(self: Box<Self>) {}
}

#[test]
fn list_greetings_sends_output_to_presenter() {
    let repository = StoredGreetings(Ok(vec![GreetingItem {
        identifier: 1,
        message: "Hello".into(),
    }]));
    let mut presenter = CapturingPresenter::default();
    let interactor = ListGreetingsInteractor::new(Arc::new(repository), Arc::new(DiscardedTrace));

    block_on(interactor.execute(&mut presenter)).expect("stored greetings should be available");

    let output = presenter.0.expect("the visitor should receive the list");
    assert_eq!(
        output.greetings,
        [GreetingItem {
            identifier: 1,
            message: "Hello".into()
        }],
        "retain the identifier and message"
    );
}

#[test]
fn visitor_receives_a_generic_error_when_greetings_cannot_be_loaded() {
    let repository = StoredGreetings(Err(GreetingGatewayError("private storage diagnostic")));
    let mut presenter = CapturingPresenter::default();
    let interactor = ListGreetingsInteractor::new(Arc::new(repository), Arc::new(DiscardedTrace));

    let error =
        block_on(interactor.execute(&mut presenter)).expect_err("an unavailable list must fail");

    assert_eq!(
        error.to_string(),
        "greetings are unavailable",
        "keep storage diagnostics private"
    );
}
