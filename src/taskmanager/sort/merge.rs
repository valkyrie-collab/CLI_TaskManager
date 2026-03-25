use std::collections::VecDeque;
use crate::taskmanager::task::Task;

pub fn merge_fn(all_task: &mut Vec<Task>, low: usize, high: usize, mid: usize) {
    let len_one: usize = mid - low + 1;
    let len_two: usize = high - mid;

    let mut arr_one: VecDeque<Task> = VecDeque::with_capacity(len_one);
    let mut arr_two: VecDeque<Task> = VecDeque::with_capacity(len_two);

    for i in 0..len_one {
        arr_one.push_back(all_task[low + i].clone());
    }

    for j in 0..len_two {
        arr_two.push_back(all_task[mid + j + 1].clone());
    }

    let mut k: usize = low;

    while !arr_one.is_empty() && !arr_two.is_empty() {
        let arr_one_ele: Task = arr_one.pop_front().unwrap();
        let arr_two_ele: Task = arr_two.pop_front().unwrap();

        if arr_one_ele.priority.val_to_prio() > arr_two_ele.priority.val_to_prio() {
            all_task[k] = arr_one_ele;
            arr_two.push_front(arr_two_ele);
        } else {
            all_task[k] = arr_two_ele;
            arr_one.push_front(arr_one_ele);
        }

        k += 1;
    }

    while !arr_one.is_empty() {
        all_task[k] = arr_one.pop_front().unwrap();
        k += 1;
    }

    while !arr_two.is_empty() {
        all_task[k] = arr_two.pop_front().unwrap();
        k += 1;
    }
}