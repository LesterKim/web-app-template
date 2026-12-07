#[derive(Clone, Debug)]
pub struct GreetingListViewModel {
    pub title: String,
    pub greetings: Vec<GreetingListItem>,
    pub empty_message: String,
}

impl Default for GreetingListViewModel {
    fn default() -> Self {
        Self {
            title: "Greetings".to_string(),
            greetings: Vec::new(),
            empty_message: "No greetings yet.".to_string(),
        }
    }
}

#[derive(Clone, Debug)]
pub struct GreetingListItem {
    pub id: u64,
    pub message: String,
}
