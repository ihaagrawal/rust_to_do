# Rust To-Do Backend

A simple **REST API backend written in Rust using Rocket** that manages tasks stored in a CSV file.
This project demonstrates a clean backend architecture using **models and routes separation**.

---

## Features

* REST API using **Rocket**
* JSON request/response
* CSV-based persistence
* Modular Rust project structure
* Simple task management backend

Supported API operations:

* `GET /tasks` → Fetch all tasks
* `POST /tasks` → Create a new task

---

## Project Structure

```
rust_to_do
│
├── Cargo.toml
├── tasks.csv
│
└── src
    ├── main.rs
    │
    ├── models
    │   ├── mod.rs
    │   └── tasks.rs
    │
    └── routes
        ├── mod.rs
        └── tasks.rs
```

### Description

| File              | Purpose                           |
| ----------------- | --------------------------------- |
| `main.rs`         | Application entry point           |
| `models/tasks.rs` | Task struct and CSV storage logic |
| `routes/tasks.rs` | API routes                        |
| `tasks.csv`       | Data storage                      |

---

## Installation

### 1. Install Rust

Install Rust from:

https://www.rust-lang.org/tools/install

Verify installation:

```
rustc --version
cargo --version
```

---

### 2. Clone the Repository

```
git clone https://github.com/yourusername/rust_to_do.git
cd rust_to_do
```

---

### 3. Run the Server

```
cargo run
```

Server will start at:

```
http://127.0.0.1:8000
```

---

## API Endpoints

### Get All Tasks

```
GET /tasks
```

Example:

```
curl http://localhost:8000/tasks
```

Response:

```json
[
  {
    "task_name": "blockchain",
    "task_description": "create project",
    "task_complete": false
  }
]
```

---

### Create Task

```
POST /tasks
```

Example:

```
curl -X POST http://localhost:8000/tasks \
-H "Content-Type: application/json" \
-d '{
  "task_name": "learn rust",
  "task_description": "build rocket backend",
  "task_complete": false
}'
```

Response:

```json
{
  "task_name": "learn rust",
  "task_description": "build rocket backend",
  "task_complete": false
}
```

---

## Data Storage

Tasks are stored in a CSV file:

```
tasks.csv
```

Example format:

```
task_name,task_description,task_complete
blockchain,create project,false
smart_contract,learn it,true
```

---

## Dependencies

* Rocket
* Serde
* CSV

Defined in `Cargo.toml`:

```toml
rocket = { version = "0.5.1", features = ["json"] }
serde = { version = "1.0", features = ["derive"] }
csv = "1.4.0"
```

---

## Future Improvements

Planned features:

* Add `DELETE /tasks/<id>`
* Add `PUT /tasks/<id>`
* Switch CSV storage to **SQLite/PostgreSQL**
* Add validation and error handling
* Add logging and middleware

---

## Development

Run with auto-reload:

```
cargo install cargo-watch
cargo watch -x run
```

---

## Example Request Flow

```
Client
   ↓
Rocket Router
   ↓
Routes
   ↓
Models
   ↓
CSV Storage
```

---

## License

This project is open source and available under the **MIT License**.

---

## Author
Iha Agrawal