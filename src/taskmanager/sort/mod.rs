mod merge;

use crate::taskmanager::task::Task;

pub fn sort(all_task: &mut Vec<Task>, low: usize, high: usize) {

    if low >= high {
        return;
    }

    let mid: usize = low + (high - low) / 2;
    sort(all_task, low, mid);
    sort(all_task, mid + 1, high);
    merge::merge_fn(all_task, low, high, mid);
}