use std::fmt;


#[derive(Debug)]
pub enum TodoError {
    NotFound,
    EmptyTitle,
    InvalidId,
}

impl fmt::Display for TodoError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TodoError::NotFound => write!(f, "Todo not found"),
            TodoError::EmptyTitle => write!(f, "Todo title cannot be empty"),
            TodoError::InvalidId => write!(f, "Invalid Todo ID"),   
        }
    }
}

impl std::error::Error for TodoError {}