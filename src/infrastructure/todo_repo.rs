mod todo;
use crate::infrastructure::repo::Repository;

type Store = Mutex<Vec<todo::models::Todo>>;

pub struct TodoRepo(Repository);

impl TodoRepo {
    pub fn new(store: Store) -> Self {
        Self(Repository::new(store))
    }
}