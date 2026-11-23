use alloc::string::String;

pub enum TaskState {
    Ready,
    Blocked,
    Sleeping { until: u64 },
    Dead,
}

pub struct Task {
    pub id: u64,
    pub name: String,
    pub state: TaskState,
    rsp: u64,
}
