use serde::{Deserialize, Serialize};
use uuid::Uuid;
use crate::todo::errors::{TodoError};

#[derive(Clone, Debug, Copy, Eq, Hash, PartialEq)]
pub struct TodoId(Uuid);

impl Serialize for TodoId {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
        where
            S: serde::Serializer {
        serializer.serialize_str(&self.0.to_string())
    }
}

impl TodoId {
    pub fn new() -> Self {
        TodoId(Uuid::new_v4())
    }

    pub fn from_uuid(uuid: Uuid) -> Self {
        TodoId(uuid)
    }

    pub fn as_uuid(&self) -> Uuid {
        self.0  
    }
}

#[derive(Clone, Debug)]
pub struct Title(String);

impl Title {
    pub fn new(title: String) -> Result<Self, TodoError> {
        if title.trim().is_empty() {
            Err(TodoError::EmptyTitle)
        } else {
            Ok(Title(title))
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Status {
    NotStarted,
    InProgress,
    Completed,
}

impl Default for Status {
    fn default() -> Self {
        Status::NotStarted
    }
}

#[derive(Debug, Clone)]
pub struct Todo {
    id: TodoId,
    title: Title,
    description: String,
    status: Status,
}

impl Todo {
    pub fn new(title: String, description: String) -> Result<Self, TodoError> {
        Ok(Todo {
            id: TodoId::new(),
            title: Title::new(title)?,
            description,
            status: Status::default(),
        })
    }

    pub fn id(&self) -> &TodoId {
        &self.id
    }

    pub fn title(&self) -> &Title {
        &self.title
    }

    pub fn description(&self) -> &String {
        &self.description
    }

    pub fn status(&self) -> &Status {
        &self.status
    }

    pub fn update_status(&mut self, new_status: Status) {
        self.status = new_status;
    }

    pub fn in_progress(&mut self) {
        self.status = Status::InProgress
    }

    pub fn complete(&mut self) {
        self.status = Status::Completed
    }

    pub fn rename(&mut self, new_title: String) -> Result<(), TodoError> {
        self.title = Title::new(new_title)?;
        Ok(())
    }
}





