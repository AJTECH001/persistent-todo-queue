use borsh::{BorshDeserialize, BorshSerialize};
use std::cmp::Ordering;

#[derive(BorshSerialize, BorshDeserialize, Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[borsh(use_discriminant = true)]
pub enum Priority {
    Low = 0,
    Medium = 1,
    High = 2,
}

impl std::fmt::Display for Priority {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Priority::Low => write!(f, "Low"),
            Priority::Medium => write!(f, "Medium"),
            Priority::High => write!(f, "High"),
        }
    }
}

#[derive(BorshSerialize, BorshDeserialize, Debug, Clone, PartialEq, Eq)]
pub struct Todo {
    pub id: u64,
    pub description: String,
    pub created_at: u64,
    pub priority: Priority,
}

impl Todo {
    pub fn new(id: u64, description: String, created_at: u64, priority: Priority) -> Self {
        Self {
            id,
            description,
            created_at,
            priority,
        }
    }
}

impl Ord for Todo {
    fn cmp(&self, other: &Self) -> Ordering {
        // Higher priority first
        match other.priority.cmp(&self.priority) {
            Ordering::Equal => self.created_at.cmp(&other.created_at), // Then older first (FIFO)
            ord => ord,
        }
    }
}

impl PartialOrd for Todo {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
