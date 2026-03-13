use rocket::serde::json::Json;
use crate::models::tasks::{Task, load_tasks, save_tasks};

#[get("/tasks")]
pub fn fetch_tasks() -> Json<Vec<Task>> {
    Json(load_tasks())
}

#[post("/tasks", data = "<task>")]
pub fn create_task(task: Json<Task>) -> Json<Task> {
    let mut tasks = load_tasks();

    tasks.push(task.into_inner());

    save_tasks(&tasks);

    Json(tasks.last().unwrap().clone())
}