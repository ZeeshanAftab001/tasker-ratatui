use crate::models::todo::Todo;
use std::sync::{Arc, Mutex};

pub struct App {
    todos: Vec<Todo>,
}
