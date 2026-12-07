pub trait GreetingTelemetry: Send + Sync {
    fn start_list_greetings(&self) -> Box<dyn GreetingListSpan>;
}

// Only the outcome and count cross this port. A greeting or storage error cannot
// accidentally become a telemetry attribute.
pub trait GreetingListSpan: Send {
    fn listed(self: Box<Self>, count: usize);
    fn unavailable(self: Box<Self>);
}
