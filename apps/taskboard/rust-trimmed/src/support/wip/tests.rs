use super::admits;

#[test]
fn columns_without_a_limit_take_any_number_of_tasks() {
    assert!(admits(None, 0));
    assert!(admits(None, 10_000));
}

#[test]
fn columns_take_tasks_until_they_reach_their_limit() {
    assert!(admits(Some(3), 0));
    assert!(admits(Some(3), 2));
    assert!(!admits(Some(3), 3));
    assert!(!admits(Some(3), 7));
}

#[test]
fn a_limit_of_one_allows_a_single_task() {
    assert!(admits(Some(1), 0));
    assert!(!admits(Some(1), 1));
}
