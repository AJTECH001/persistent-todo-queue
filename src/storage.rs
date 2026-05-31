use std::fs::File;
use std::io::{Read, Write};
use std::path::Path;
use borsh::{BorshDeserialize, BorshSerialize};
use crate::queue::Queue;
use crate::error::{TodoResult, TodoError};
use log::{info, debug};

pub fn save_to_disk<T: BorshSerialize>(path: &str, queue: &Queue<T>) -> TodoResult<()> {
    debug!("Saving queue to disk at {}", path);
    let mut file = File::create(path)?;
    let encoded = borsh::to_vec(queue)
        .map_err(|e| TodoError::Serialization(e.to_string()))?;
    file.write_all(&encoded)?;
    info!("Successfully saved {} bytes to {}", encoded.len(), path);
    Ok(())
}

pub fn load_from_disk<T: BorshDeserialize>(path: &str) -> TodoResult<Queue<T>> {
    if !Path::new(path).exists() {
        debug!("Storage file {} not found, returning empty queue", path);
        return Ok(Queue::new());
    }
    
    debug!("Loading queue from disk at {}", path);
    let mut file = File::open(path)?;
    let mut buffer = Vec::new();
    file.read_to_end(&mut buffer)?;
    
    if buffer.is_empty() {
        debug!("Storage file {} is empty, returning empty queue", path);
        return Ok(Queue::new());
    }

    let decoded = borsh::from_slice(&buffer)
        .map_err(|e| TodoError::Serialization(e.to_string()))?;
    
    info!("Successfully loaded queue from {} ({} bytes)", path, buffer.len());
    Ok(decoded)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::todo::Todo;
    use std::fs;

    #[test]
    fn test_save_and_load() {
        let path = "test_todos.bin";
        let mut queue = Queue::new();
        queue.enqueue(Todo::new(1, "Test task".to_string(), 123456789, crate::todo::Priority::Medium));
        
        save_to_disk(path, &queue).expect("Failed to save");
        
        let loaded_queue: Queue<Todo> = load_from_disk(path).expect("Failed to load");
        
        assert_eq!(loaded_queue.len(), 1);
        let todo = loaded_queue.peek().unwrap();
        assert_eq!(todo.id, 1);
        assert_eq!(todo.description, "Test task");
        assert_eq!(todo.created_at, 123456789);
        assert_eq!(todo.priority, crate::todo::Priority::Medium);
        
        fs::remove_file(path).ok();
    }

    #[test]
    fn test_load_non_existent_file() {
        let path = "non_existent.bin";
        fs::remove_file(path).ok();
        
        let loaded_queue: Queue<String> = load_from_disk(path).expect("Failed to load");
        assert!(loaded_queue.is_empty());
    }
}
