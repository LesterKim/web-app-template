#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GreetingItem {
    pub identifier: u64,
    pub message: String,
}

#[derive(Debug, PartialEq, Eq)]
pub struct ListGreetingsOutputData {
    pub greetings: Vec<GreetingItem>,
}

pub trait ListGreetingsOutputBoundary: Send {
    fn present(&mut self, output: ListGreetingsOutputData);
}
