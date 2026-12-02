use laravel::event::Event;

/// A user joined an organization by accepting an invitation.
#[derive(Clone, Debug, Event)]
pub struct MemberJoined {
    pub organization_id: i64,
    pub user_id: i64,
    pub membership_id: i64,
}
