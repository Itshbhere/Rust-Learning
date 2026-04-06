use std::io;

pub enum Status {
    Pending,
    Completed,
}

pub struct Todo {
    title: String,
    status: Status,
    task_id: u32,
    task_created_at: std::time::Instant,
}

use std::sync::atomic::{AtomicU32, Ordering};

static TASK_ID_COUNTER: AtomicU32 = AtomicU32::new(1);

impl Todo {
    pub fn new(title: String) -> Todo {
        Todo {
            title,
            status: Status::Pending,
            task_id: TASK_ID_COUNTER.fetch_add(1, Ordering::SeqCst),
            task_created_at: std::time::Instant::now(),
        }
    }

    pub fn change_status(&mut self) {
        match self.status {
            Status::Pending => self.status = Status::Completed,
            Status::Completed => self.status = Status::Pending,
        }
    }

    pub fn get_task_id(&self) -> u32 {
        self.task_id
    }

    pub fn get_title(&self) -> &str {
        &self.title
    }

    pub fn get_status(&self) -> &str {
        match self.status {
            Status::Pending => "Pending",
            Status::Completed => "Completed",
        }
    }

    pub fn get_task_created_at(&self) -> std::time::Instant {
        self.task_created_at
    }

    pub fn create_task() -> Todo {
        let mut title = String::new();
        println!("Enter the title of the task!!!");
        io::stdin()
            .read_line(&mut title)
            .expect("Failed to read line");
        Todo::new(title.trim().to_string())
    }

    pub fn update_task() -> Todo {
        Todo::update_task()
    }
}
