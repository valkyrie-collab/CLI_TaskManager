use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Debug)]
pub enum Priority {
    High,
    Medium,
    Low
}

impl Priority {
    pub fn val_to_prio(&self) -> i32{

        match self {
            Priority::High => { 1 }
            Priority::Medium => { 0 }
            Priority::Low => { -1 }
        }

    }
}