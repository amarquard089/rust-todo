
pub trait Repository<R> {
    type Item;

    fn create(&self, item: Self::Item) -> R;
    fn read(&self, id: &str) -> R;
    fn update(&self, id: &str, item: Self::Item) -> R;
    fn delete(&self, id: &str) -> R;
}

