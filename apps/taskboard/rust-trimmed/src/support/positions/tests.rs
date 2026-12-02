use super::{move_to, remove};

#[test]
fn an_item_moves_forward() {
    assert_eq!(move_to(&[1, 2, 3, 4], 1, 2), [2, 3, 1, 4]);
}

#[test]
fn an_item_moves_backward() {
    assert_eq!(move_to(&[1, 2, 3, 4], 4, 0), [4, 1, 2, 3]);
}

#[test]
fn moving_to_the_current_position_keeps_the_order() {
    assert_eq!(move_to(&[1, 2, 3], 2, 1), [1, 2, 3]);
}

#[test]
fn positions_past_the_end_move_to_the_end() {
    assert_eq!(move_to(&[1, 2, 3], 1, 3), [2, 3, 1]);
    assert_eq!(move_to(&[1, 2, 3], 2, 99), [1, 3, 2]);
}

#[test]
fn an_item_from_elsewhere_is_inserted() {
    assert_eq!(move_to(&[1, 2], 9, 1), [1, 9, 2]);
    assert_eq!(move_to(&[], 9, 5), [9]);
}

#[test]
fn removing_an_item_closes_the_gap() {
    assert_eq!(remove(&[1, 2, 3], 2), [1, 3]);
    assert_eq!(remove(&[1, 2, 3], 7), [1, 2, 3]);
}
