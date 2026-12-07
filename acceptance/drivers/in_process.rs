use greeting_boundaries::input_boundary::{ListGreetingsError, ListGreetingsInputBoundary};
use greeting_boundaries::output_boundary::{
    GreetingItem, ListGreetingsOutputBoundary, ListGreetingsOutputData,
};
use greeting_boundaries::{BoxFuture, GreetingGateway, GreetingGatewayError};
use list_greetings::ListGreetingsInteractor;
use opentelemetry::trace::{SpanId, Status};
use opentelemetry::KeyValue;
use opentelemetry_sdk::trace::{InMemorySpanExporter, SdkTracerProvider};
use std::sync::Arc;
use web::telemetry::OpenTelemetryGreetings;

#[derive(Debug, Clone)]
struct ScenarioStorage(Result<Vec<GreetingItem>, GreetingGatewayError>);

impl GreetingGateway for ScenarioStorage {
    fn list_greetings(&self) -> BoxFuture<'_, Result<Vec<GreetingItem>, GreetingGatewayError>> {
        Box::pin(async { self.0.clone() })
    }
}

#[derive(Default)]
struct VisitorOutput(Option<Vec<GreetingItem>>);

impl ListGreetingsOutputBoundary for VisitorOutput {
    fn present(&mut self, output: ListGreetingsOutputData) {
        self.0 = Some(output.greetings);
    }
}

#[derive(Debug)]
pub struct InProcessGreetings {
    storage: ScenarioStorage,
    spans: InMemorySpanExporter,
    provider: SdkTracerProvider,
}

impl Default for InProcessGreetings {
    fn default() -> Self {
        let spans = InMemorySpanExporter::default();
        let provider = SdkTracerProvider::builder()
            .with_simple_exporter(spans.clone())
            .build();
        Self {
            storage: ScenarioStorage(Ok(Vec::new())),
            spans,
            provider,
        }
    }
}

impl InProcessGreetings {
    pub fn set_greeting(&mut self, identifier: u64, message: String) {
        self.storage = ScenarioStorage(Ok(vec![GreetingItem {
            identifier,
            message,
        }]));
    }

    pub fn clear_greetings(&mut self) {
        self.storage = ScenarioStorage(Ok(vec![]));
    }

    pub fn make_unavailable(&mut self) {
        self.storage = ScenarioStorage(Err(GreetingGatewayError("private storage diagnostic")));
    }

    pub async fn request(&self) -> Result<Vec<GreetingItem>, ListGreetingsError> {
        let telemetry = Arc::new(OpenTelemetryGreetings::new(&self.provider));
        let interactor = ListGreetingsInteractor::new(Arc::new(self.storage.clone()), telemetry);
        let mut visitor = VisitorOutput::default();
        interactor.execute(&mut visitor).await?;
        Ok(visitor.0.expect("the visitor should receive the list"))
    }

    pub fn assert_success_trace(&self, count: i64) {
        self.assert_trace(
            &[
                KeyValue::new("outcome", "succeeded"),
                KeyValue::new("greeting.count", count),
            ],
            "greetings.listed",
            Status::Ok,
        );
    }

    pub fn assert_unavailable_trace(&self) {
        self.assert_trace(
            &[KeyValue::new("outcome", "unavailable")],
            "greetings.unavailable",
            Status::error("unavailable"),
        );
    }

    fn assert_trace(&self, attributes: &[KeyValue], event_name: &str, status: Status) {
        let spans = self
            .spans
            .get_finished_spans()
            .expect("read scenario traces");
        let [span] = spans.as_slice() else {
            panic!(
                "a greeting request must emit one trace span, found {}",
                spans.len()
            );
        };
        assert_eq!(span.name, "list_greetings", "identify the use case");
        assert_eq!(
            span.parent_span_id,
            SpanId::INVALID,
            "the greeting request starts a trace"
        );
        assert_eq!(
            span.status, status,
            "report the outcome without private diagnostics"
        );
        let permitted = span.attributes.len() == attributes.len()
            && attributes
                .iter()
                .all(|attribute| span.attributes.contains(attribute));
        assert!(
            permitted,
            "expected only approved attributes {attributes:?}, found {:?}",
            span.attributes
        );
        let [event] = span.events.events.as_slice() else {
            panic!("record exactly one completion event");
        };
        assert_eq!(event.name, event_name, "record the outcome");
        assert!(
            event.attributes.is_empty(),
            "greeting text and diagnostics are private"
        );
    }
}
