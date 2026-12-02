use super::allows;
use crate::models::Plan;

#[test]
fn unlimited_plans_always_have_room() {
    assert!(allows(None, 0));
    assert!(allows(None, 1_000_000));
}

#[test]
fn limited_plans_have_room_until_the_limit() {
    assert!(allows(Some(3), 0));
    assert!(allows(Some(3), 2));
    assert!(!allows(Some(3), 3));
}

#[test]
fn going_over_the_limit_leaves_no_room() {
    assert!(!allows(Some(3), 4));
    assert!(!allows(Some(0), 0));
}

#[test]
fn plans_set_their_project_limits() {
    assert_eq!(Plan::Free.projects_limit(), Some(3));
    assert_eq!(Plan::Team.projects_limit(), Some(50));
    assert_eq!(Plan::Business.projects_limit(), None);
}

#[test]
fn plans_set_their_member_limits() {
    assert_eq!(Plan::Free.members_limit(), Some(5));
    assert_eq!(Plan::Team.members_limit(), Some(50));
    assert_eq!(Plan::Business.members_limit(), None);
}

#[test]
fn a_free_organization_fills_up_at_its_fourth_project() {
    let limit = Plan::Free.projects_limit();

    assert!(allows(limit, 2));
    assert!(!allows(limit, 3));
}
