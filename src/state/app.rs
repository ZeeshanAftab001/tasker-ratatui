use crate::models::todo::Todo;

#[derive(Debug, Default)]
pub struct App {
    todos: Vec<Todo>,
}
