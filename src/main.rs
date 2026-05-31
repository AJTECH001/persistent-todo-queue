mod todo;
mod queue;
mod storage;
mod cli;
mod error;

use todo::{Todo, Priority};
use queue::Queue;
use cli::{Cli, Command};
use error::TodoResult;
use std::time::{SystemTime, UNIX_EPOCH};
use clap::Parser;
use log::{info, warn};

const STORAGE_PATH: &str = "todos.bin";

fn format_timestamp(timestamp: u64) -> String {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    
    let diff = now.saturating_sub(timestamp);
    
    if diff < 60 {
        format!("{}s ago", diff)
    } else if diff < 3600 {
        format!("{}m ago", diff / 60)
    } else if diff < 86400 {
        format!("{}h ago", diff / 3600)
    } else {
        format!("{}d ago", diff / 86400)
    }
}

fn main() -> TodoResult<()> {
    // Initialize logger
    env_logger::init_from_env(env_logger::Env::default().default_filter_or("info"));
    info!("Starting Todo application");

    // 1. Load the existing queue from disk
    let mut queue: Queue<Todo> = storage::load_from_disk(STORAGE_PATH)?;

    // 2. Parse command line arguments using clap
    let cli = Cli::parse();

    // 3. Execute the command
    match cli.command {
        Command::Add { description, priority } => {
            let id = queue.iter().map(|t| t.id).max().unwrap_or(0) + 1;
            let now = SystemTime::now()
                .duration_since(UNIX_EPOCH)?
                .as_secs();
            
            let p: Priority = priority.into();
            let new_todo = Todo::new(id, description.clone(), now, p);
            
            info!("Adding new task: [{}] {} (Priority: {})", id, description, p);
            queue.enqueue(new_todo);
            
            // Sort the queue to maintain priority order
            queue.sort();
            
            storage::save_to_disk(STORAGE_PATH, &queue)?;
            println!("Added task:");
            println!("[{}] {} (Priority: {})", id, description, p);
        }
        Command::List => {
            if queue.is_empty() {
                println!("Your todo queue is empty.");
            } else {
                println!("Pending Tasks ({} in queue, Priority Order):", queue.len());
                for todo in queue.iter() {
                    println!("[{}] {} (Priority: {}, {})", 
                        todo.id, 
                        todo.description, 
                        todo.priority,
                        format_timestamp(todo.created_at)
                    );
                }
            }
        }
        Command::Done => {
            if let Some(completed) = queue.dequeue() {
                info!("Completing task: [{}] {}", completed.id, completed.description);
                storage::save_to_disk(STORAGE_PATH, &queue)?;
                println!("Completed:");
                println!("[{}] {} (Priority: {})", completed.id, completed.description, completed.priority);
            } else {
                warn!("Attempted to complete task from empty queue");
                println!("No pending tasks to complete.");
            }
        }
        Command::Clear => {
            info!("Clearing all tasks from queue");
            queue = Queue::new();
            storage::save_to_disk(STORAGE_PATH, &queue)?;
            println!("Queue cleared.");
        }
    }

    Ok(())
}
