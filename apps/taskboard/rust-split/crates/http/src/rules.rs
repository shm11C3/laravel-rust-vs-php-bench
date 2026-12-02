//! Validation rules that look at the database, for forms whose checks go beyond one field's value.
//! They report alongside the field rules, so a form shows every problem at once.

use laravel::validation::{Field, InputValue, RuleError, ValidationRule};
use taskboard_core::models::{Label, Organization};

/// Every ID in the list names one of the project's labels.
pub struct ProjectLabels {
    pub project_id: i64,
}

impl ValidationRule for ProjectLabels {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let ids: Vec<i64> = field
            .value
            .and_then(InputValue::as_array)
            .unwrap_or_default()
            .iter()
            .filter_map(|id| id.as_number()?.as_i64())
            .collect();

        if Label::all_belong_to(self.project_id, &ids).await? {
            Ok(())
        } else {
            Err(field.reject("Choose labels from this project."))
        }
    }
}

/// The organization's plan has room for another active project. Nobody sends the field it sits
/// on, `plan`, so it runs whatever the request holds.
pub struct RoomForProject {
    pub organization: Organization,
}

impl ValidationRule for RoomForProject {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        if self.organization.has_room_for_project().await? {
            Ok(())
        } else {
            Err(field.reject("Your plan's project limit has been reached."))
        }
    }

    fn implicit(&self) -> bool {
        true
    }
}

/// The organization's plan has a seat for the person the form's `email` invites. A pending
/// invitation to the same address is replaced, so its seat doesn't count.
pub struct RoomForMember {
    pub organization: Organization,
}

impl ValidationRule for RoomForMember {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let email = field.get("email").and_then(InputValue::as_str);

        if self.organization.has_room_for_member(email).await? {
            Ok(())
        } else {
            Err(field.reject("Your plan's member limit has been reached."))
        }
    }

    fn implicit(&self) -> bool {
        true
    }
}

/// The address doesn't belong to someone already in the organization, in any letter case.
pub struct NotAMember {
    pub organization: Organization,
}

impl ValidationRule for NotAMember {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let Some(email) = field.value.and_then(InputValue::as_str) else {
            return Ok(());
        };

        if self.organization.has_member_with_email(email).await? {
            Err(field.reject("This person is already a member of the organization."))
        } else {
            Ok(())
        }
    }
}

/// For an item of a list, as in `each(DistinctItem)`: no other item of the list has the same
/// value. Every copy of a repeated value fails, the first one included.
pub struct DistinctItem;

impl ValidationRule for DistinctItem {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let Some((list, index)) = field.name.rsplit_once('.') else {
            return Ok(());
        };
        let Ok(index) = index.parse::<usize>() else {
            return Ok(());
        };
        let Some(value) = field.value.and_then(InputValue::as_str) else {
            return Ok(());
        };

        let items = field.input.get(list).and_then(InputValue::as_array).unwrap_or_default();
        let repeated = items
            .iter()
            .enumerate()
            .any(|(other, item)| other != index && item.as_str() == Some(value));

        if repeated {
            Err(field.reject("The :attribute field has a duplicate value."))
        } else {
            Ok(())
        }
    }
}
