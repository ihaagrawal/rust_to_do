#[macro_use] extern crate rocket;

mod models;
mod routes;

use routes::tasks::{fetch_tasks, create_task};

#[launch]
fn rocket() -> _ {
    rocket::build().mount("/", routes![
        fetch_tasks,
        create_task
    ])
}