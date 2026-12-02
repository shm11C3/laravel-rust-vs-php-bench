use super::would_create_cycle;

#[test]
fn a_task_cannot_wait_for_itself() {
    assert!(would_create_cycle(&[], 1, 1));
}

#[test]
fn unrelated_tasks_can_depend_on_each_other() {
    assert!(!would_create_cycle(&[], 1, 2));
    assert!(!would_create_cycle(&[(3, 4)], 1, 2));
}

#[test]
fn a_direct_reversal_is_a_cycle() {
    // 2 already waits for 1, so 1 can't wait for 2...
    assert!(would_create_cycle(&[(2, 1)], 1, 2));
}

#[test]
fn longer_loops_are_found() {
    let edges = [(2, 3), (3, 4), (4, 1)];

    assert!(would_create_cycle(&edges, 1, 2));
    assert!(!would_create_cycle(&edges, 4, 5));
}

#[test]
fn chains_in_the_same_direction_are_fine() {
    let edges = [(1, 2), (2, 3)];

    assert!(!would_create_cycle(&edges, 1, 3));
    assert!(!would_create_cycle(&edges, 4, 1));
}

#[test]
fn diamonds_are_not_cycles() {
    let edges = [(1, 2), (1, 3), (2, 4), (3, 4)];

    assert!(!would_create_cycle(&edges, 1, 4));
    assert!(would_create_cycle(&edges, 4, 1));
}

#[test]
fn existing_cycles_elsewhere_do_not_loop_forever() {
    let edges = [(5, 6), (6, 5)];

    assert!(!would_create_cycle(&edges, 1, 5));
}
