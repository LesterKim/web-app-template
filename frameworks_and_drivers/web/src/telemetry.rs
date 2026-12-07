use greeting_boundaries::telemetry::{GreetingListSpan, GreetingTelemetry};
use opentelemetry::trace::{Span as _, Status, Tracer as _, TracerProvider as _};
use opentelemetry::KeyValue;
use opentelemetry_sdk::trace::{SdkTracer, SdkTracerProvider, Span};

pub struct OpenTelemetryGreetings(SdkTracer);

impl OpenTelemetryGreetings {
    pub fn new(provider: &SdkTracerProvider) -> Self {
        Self(provider.tracer("greetings"))
    }
}

impl GreetingTelemetry for OpenTelemetryGreetings {
    fn start_list_greetings(&self) -> Box<dyn GreetingListSpan> {
        Box::new(OpenTelemetryGreetingSpan(self.0.start("list_greetings")))
    }
}

struct OpenTelemetryGreetingSpan(Span);

impl GreetingListSpan for OpenTelemetryGreetingSpan {
    fn listed(mut self: Box<Self>, count: usize) {
        self.0.set_attribute(KeyValue::new("outcome", "succeeded"));
        self.0
            .set_attribute(KeyValue::new("greeting.count", count as i64));
        self.0.add_event("greetings.listed", vec![]);
        self.0.set_status(Status::Ok);
        self.0.end();
    }

    fn unavailable(mut self: Box<Self>) {
        self.0
            .set_attribute(KeyValue::new("outcome", "unavailable"));
        self.0.add_event("greetings.unavailable", vec![]);
        self.0.set_status(Status::error("unavailable"));
        self.0.end();
    }
}
