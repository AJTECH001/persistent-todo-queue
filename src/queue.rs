use std::collections::VecDeque;
use borsh::{BorshDeserialize, BorshSerialize};

#[derive(Debug, Clone, BorshSerialize, BorshDeserialize)]
pub struct Queue<T> {
    items: VecDeque<T>,
}

impl<T> Queue<T> {
    pub fn new() -> Self {
        Self {
            items: VecDeque::new(),
        }
    }

    pub fn enqueue(&mut self, item: T) {
        self.items.push_back(item);
    }

    pub fn sort(&mut self) 
    where 
        T: Ord 
    {
        let mut vec: Vec<T> = self.items.drain(..).collect();
        vec.sort();
        self.items = vec.into();
    }

    pub fn dequeue(&mut self) -> Option<T> {
        self.items.pop_front()
    }

    #[allow(dead_code)]
    pub fn peek(&self) -> Option<&T> {
        self.items.front()
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    pub fn iter(&self) -> std::collections::vec_deque::Iter<'_, T> {
        self.items.iter()
    }
}

impl<T> Default for Queue<T> {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_enqueue_dequeue() {
        let mut queue = Queue::new();
        queue.enqueue(1);
        queue.enqueue(2);
        queue.enqueue(3);

        assert_eq!(queue.len(), 3);
        assert_eq!(queue.dequeue(), Some(1));
        assert_eq!(queue.dequeue(), Some(2));
        assert_eq!(queue.dequeue(), Some(3));
        assert_eq!(queue.dequeue(), None);
        assert!(queue.is_empty());
    }

    #[test]
    fn test_peek() {
        let mut queue = Queue::new();
        queue.enqueue("a");
        assert_eq!(queue.peek(), Some(&"a"));
        queue.enqueue("b");
        assert_eq!(queue.peek(), Some(&"a"));
        queue.dequeue();
        assert_eq!(queue.peek(), Some(&"b"));
    }

    #[test]
    fn test_fifo_behavior() {
        let mut queue = Queue::new();
        queue.enqueue("A");
        queue.enqueue("B");
        queue.enqueue("C");

        assert_eq!(queue.dequeue(), Some("A"));
        assert_eq!(queue.dequeue(), Some("B"));
        assert_eq!(queue.dequeue(), Some("C"));
    }
}
