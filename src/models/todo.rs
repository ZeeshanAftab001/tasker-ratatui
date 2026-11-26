#[derive(Debug, Clone)]
pub enum TodoStatus {
    COMPLETED,
    ONGOING,
}
#[derive(Debug, Clone)]
pub struct Todo {
    id: usize,
    title: String,
    description: String,
    status: TodoStatus,
}
