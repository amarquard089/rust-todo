
use serde::{Deserialize, Serialize};
use crate::todo::models::{TodoId, Status, Todo};
use crate::todo::errors::TodoError;

#[derive(Debug, Clone, Deserialize)]
pub struct CreateTodoDto {
    pub title: String,
    pub description: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct PublicTodoDto {
    pub id: TodoId,
    pub title: String,
    pub description: String,
    pub status: Status,
}

impl TryFrom<CreateTodoDto> for Todo {
    type Error = TodoError;

    fn try_from(value: CreateTodoDto) -> Result<Self, Self::Error> {
        Ok(Todo::new(value.title, value.description)?)
    }

}

impl From<&Todo> for PublicTodoDto {
    fn from(value: &Todo) -> Self {
        PublicTodoDto {
            id: value.id().clone(),
            title: value.title().as_str().to_owned(),
            description: value.description().clone(),
            status: value.status().clone(),
        }
    }
}

