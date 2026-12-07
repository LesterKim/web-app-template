use crate::list_greetings_presenter::ListGreetingsPresenter;
use crate::GreetingListViewModel;
use greeting_boundaries::input_boundary::{ListGreetingsError, ListGreetingsInputBoundary};

pub async fn list_greetings(
    input: &dyn ListGreetingsInputBoundary,
) -> Result<GreetingListViewModel, ListGreetingsError> {
    let mut presenter = ListGreetingsPresenter::default();
    input.execute(&mut presenter).await?;
    Ok(presenter.view_model)
}
