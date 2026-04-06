use crate::TODO_TAG;

// pub fn router() -> OpenApiRouter {
//     let repo = Arc::new(TodoRepo::new(Mutex::new(Vec::new())));

//     OpenApiRouter::new()
//         .routes(routes!(
//             get_todos,
//             create_todo,
//         ))
// }

// async fn root() -> &'static str {
//     "Hello World"
// }

// fn get_todos_from_global() -> Vec<todo::models::Todo> {
//     let todos = TODOS.lock().unwrap();
//     todos.clone()
// }

// fn push_todo_into_global(todo: todo::models::Todo) {
//     let mut todos = TODOS.lock().unwrap();
//     todos.push(todo);
// }

// async fn get_todos() -> (StatusCode, Json<Vec<todo::dtos::PublicTodoDto>>) {
//     let todos = get_todos_from_global();
//     (StatusCode::OK, Json(todos.iter().map(|todo| todo.into()).collect()))
// }

// fn create_todo_item(todo: todo::dtos::CreateTodoDto) -> todo::models::Todo {
//     todo.try_into().unwrap()
// }

// async fn create_todo(Json(payload): Json<todo::dtos::CreateTodoDto>,) -> (StatusCode, Json<todo::dtos::PublicTodoDto>) {
//     let new_todo = create_todo_item(payload);
//     push_todo_into_global(new_todo);
//     let todos = get_todos_from_global();
//     let last_item = todos.last().unwrap();
//     (StatusCode::CREATED, Json(last_item.into()))
// }


