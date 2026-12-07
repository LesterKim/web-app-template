use crate::greeting_list_view_model::{GreetingListItem, GreetingListViewModel};
use greeting_boundaries::output_boundary::{ListGreetingsOutputBoundary, ListGreetingsOutputData};

#[derive(Default)]
pub struct ListGreetingsPresenter {
    pub view_model: GreetingListViewModel,
}

impl ListGreetingsOutputBoundary for ListGreetingsPresenter {
    fn present(&mut self, output: ListGreetingsOutputData) {
        self.view_model.greetings = output
            .greetings
            .into_iter()
            .map(|greeting| GreetingListItem {
                id: greeting.identifier,
                message: greeting.message,
            })
            .collect();
    }
}
