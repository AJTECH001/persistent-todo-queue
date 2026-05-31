use clap::{Parser, Subcommand, ValueEnum};
use borsh::{BorshDeserialize, BorshSerialize};

#[derive(Parser)]
#[command(name = "todo")]
#[command(about = "A persistent FIFO/Priority Todo CLI", long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand)]
pub enum Command {
    /// Add a new task
    Add {
        /// Task description
        description: String,
        
        /// Task priority
        #[arg(short, long, value_enum, default_value_t = PriorityArg::Medium)]
        priority: PriorityArg,
    },
    
    /// List all pending tasks
    List,
    
    /// Complete the oldest/highest priority task
    Done,
    
    /// Empty the entire queue
    Clear,
}

#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, ValueEnum, BorshSerialize, BorshDeserialize, Debug)]
#[borsh(use_discriminant = true)]
pub enum PriorityArg {
    Low = 0,
    Medium = 1,
    High = 2,
}

impl From<PriorityArg> for crate::todo::Priority {
    fn from(arg: PriorityArg) -> Self {
        match arg {
            PriorityArg::Low => crate::todo::Priority::Low,
            PriorityArg::Medium => crate::todo::Priority::Medium,
            PriorityArg::High => crate::todo::Priority::High,
        }
    }
}
