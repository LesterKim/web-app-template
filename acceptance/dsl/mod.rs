use crate::drivers::InProcessGreetings;
use greeting_boundaries::input_boundary::ListGreetingsError;
use greeting_boundaries::output_boundary::GreetingItem;

#[derive(Debug, Default, cucumber::World)]
pub struct GreetingScenario {
    driver: InProcessGreetings,
    received: Option<Result<Vec<GreetingItem>, ListGreetingsError>>,
}

impl GreetingScenario {
    pub fn greeting_exists(&mut self, identifier: u64, message: String) {
        self.driver.set_greeting(identifier, message);
    }

    pub fn no_greetings_exist(&mut self) {
        self.driver.clear_greetings();
    }

    pub fn greetings_are_unavailable(&mut self) {
        self.driver.make_unavailable();
    }

    pub async fn request_greetings(&mut self) {
        self.received = Some(self.driver.request().await);
    }

    pub fn assert_greeting(&self, identifier: u64, message: String) {
        self.assert_list(&[GreetingItem {
            identifier,
            message,
        }]);
    }

    pub fn assert_empty_list(&self) {
        self.assert_list(&[]);
    }

    fn assert_list(&self, expected: &[GreetingItem]) {
        let greetings = self
            .received
            .as_ref()
            .expect("the visitor requested the greetings")
            .as_ref()
            .expect("available greetings should be readable");
        assert_eq!(
            greetings, expected,
            "the visitor should receive the stored greetings"
        );
        self.driver.assert_success_trace(expected.len() as i64);
    }

    pub fn assert_unavailable(&self) {
        assert_eq!(
            self.received,
            Some(Err(ListGreetingsError)),
            "the visitor should receive a retrieval failure"
        );
        self.driver.assert_unavailable_trace();
    }
}
