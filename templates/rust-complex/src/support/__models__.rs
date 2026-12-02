use laravel::numeric::Decimal;
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Draft,
    Submitted,
    Approved,
    Rejected,
    Archived,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Submit,
    Approve,
    Reject,
    Reopen,
    Archive,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    Viewer,
    Editor,
    Approver,
    Admin,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaxRegion {
    Domestic,
    Reduced,
    Exempt,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Discount {
    None,
    Percent(Decimal),
    Fixed(Decimal),
    BuyXGetY { buy: u32, free: u32 },
}

#[derive(Debug, Clone, PartialEq)]
pub struct LineItem {
    pub unit_price: Decimal,
    pub quantity: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Quote {
    pub subtotal: Decimal,
    pub discount: Decimal,
    pub tax: Decimal,
    pub total: Decimal,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum __Model__Error {
    #[error("a {status:?} __model__ cannot be moved with {action:?}")]
    InvalidTransition { status: Status, action: Action },
    #[error("the discount is larger than the subtotal")]
    DiscountTooLarge,
}

impl Status {
    pub fn apply(self, action: Action) -> Result<Self, __Model__Error> {
        match (self, action) {
            (Status::Draft, Action::Submit) => Ok(Status::Submitted),
            (Status::Submitted, Action::Approve) => Ok(Status::Approved),
            (Status::Submitted, Action::Reject) => Ok(Status::Rejected),
            (Status::Rejected, Action::Reopen) => Ok(Status::Draft),
            (Status::Approved | Status::Rejected, Action::Archive) => Ok(Status::Archived),
            (status, action) => Err(__Model__Error::InvalidTransition { status, action }),
        }
    }
}

impl TaxRegion {
    fn rate(self) -> Decimal {
        match self {
            TaxRegion::Domestic => decimal("0.10"),
            TaxRegion::Reduced => decimal("0.08"),
            TaxRegion::Exempt => Decimal::default(),
        }
    }
}

pub fn can(role: Role, action: Action) -> bool {
    match action {
        Action::Submit | Action::Reopen => matches!(role, Role::Editor | Role::Admin),
        Action::Approve | Action::Reject => matches!(role, Role::Approver | Role::Admin),
        Action::Archive => role == Role::Admin,
    }
}

pub fn quote(items: &[LineItem], discount: &Discount, region: TaxRegion) -> Result<Quote, __Model__Error> {
    let subtotal: Decimal = items
        .iter()
        .map(|item| &item.unit_price * &Decimal::from(item.quantity))
        .sum();
    let discount = discount_amount(items, &subtotal, discount)?;
    let taxable = &subtotal - &discount;
    let tax = (&taxable * &region.rate()).round(0);
    let total = &taxable + &tax;

    Ok(Quote {
        subtotal,
        discount,
        tax,
        total,
    })
}

fn discount_amount(items: &[LineItem], subtotal: &Decimal, discount: &Discount) -> Result<Decimal, __Model__Error> {
    let amount = match discount {
        Discount::None => Decimal::default(),
        Discount::Percent(percent) => (subtotal * percent / Decimal::from(100)).round(0),
        Discount::Fixed(amount) => amount.clone(),
        Discount::BuyXGetY { buy, free } => items
            .iter()
            .map(|item| &item.unit_price * &Decimal::from(item.quantity / (buy + free) * free))
            .sum(),
    };

    if &amount > subtotal {
        return Err(__Model__Error::DiscountTooLarge);
    }

    Ok(amount)
}

fn decimal(value: &str) -> Decimal {
    value.parse().expect("decimal literals in this module are valid")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(unit_price: &str, quantity: u32) -> LineItem {
        LineItem {
            unit_price: decimal(unit_price),
            quantity,
        }
    }

    #[test]
    fn drafts_can_be_submitted() {
        assert_eq!(Status::Draft.apply(Action::Submit), Ok(Status::Submitted));
    }

    #[test]
    fn submitted_items_can_be_approved() {
        assert_eq!(Status::Submitted.apply(Action::Approve), Ok(Status::Approved));
    }

    #[test]
    fn submitted_items_can_be_rejected() {
        assert_eq!(Status::Submitted.apply(Action::Reject), Ok(Status::Rejected));
    }

    #[test]
    fn rejected_items_can_be_reopened() {
        assert_eq!(Status::Rejected.apply(Action::Reopen), Ok(Status::Draft));
    }

    #[test]
    fn approved_items_can_be_archived() {
        assert_eq!(Status::Approved.apply(Action::Archive), Ok(Status::Archived));
    }

    #[test]
    fn drafts_cannot_be_approved() {
        assert_eq!(
            Status::Draft.apply(Action::Approve),
            Err(__Model__Error::InvalidTransition {
                status: Status::Draft,
                action: Action::Approve,
            })
        );
    }

    #[test]
    fn editors_can_submit() {
        assert!(can(Role::Editor, Action::Submit));
    }

    #[test]
    fn viewers_cannot_submit() {
        assert!(!can(Role::Viewer, Action::Submit));
    }

    #[test]
    fn approvers_can_approve() {
        assert!(can(Role::Approver, Action::Approve));
    }

    #[test]
    fn only_admins_can_archive() {
        assert!(!can(Role::Editor, Action::Archive));
        assert!(can(Role::Admin, Action::Archive));
    }

    #[test]
    fn an_empty_quote_is_zero() {
        let quote = quote(&[], &Discount::None, TaxRegion::Domestic).unwrap();

        assert_eq!(quote.total, Decimal::default());
    }

    #[test]
    fn the_subtotal_multiplies_quantities() {
        let quote = quote(&[item("1200", 3), item("500", 2)], &Discount::None, TaxRegion::Exempt).unwrap();

        assert_eq!(quote.subtotal, decimal("4600"));
    }

    #[test]
    fn percent_discounts_round_to_whole_yen() {
        let quote = quote(&[item("999", 1)], &Discount::Percent(decimal("15")), TaxRegion::Exempt).unwrap();

        assert_eq!(quote.discount, decimal("150"));
    }

    #[test]
    fn fixed_discounts_reduce_the_total() {
        let quote = quote(&[item("3000", 1)], &Discount::Fixed(decimal("500")), TaxRegion::Exempt).unwrap();

        assert_eq!(quote.total, decimal("2500"));
    }

    #[test]
    fn discounts_cannot_exceed_the_subtotal() {
        let result = quote(&[item("300", 1)], &Discount::Fixed(decimal("500")), TaxRegion::Exempt);

        assert_eq!(result, Err(__Model__Error::DiscountTooLarge));
    }

    #[test]
    fn buy_two_get_one_free() {
        let quote = quote(&[item("400", 6)], &Discount::BuyXGetY { buy: 2, free: 1 }, TaxRegion::Exempt).unwrap();

        assert_eq!(quote.discount, decimal("800"));
    }

    #[test]
    fn domestic_tax_is_ten_percent() {
        let quote = quote(&[item("1000", 1)], &Discount::None, TaxRegion::Domestic).unwrap();

        assert_eq!(quote.tax, decimal("100"));
    }

    #[test]
    fn reduced_tax_is_eight_percent() {
        let quote = quote(&[item("1000", 1)], &Discount::None, TaxRegion::Reduced).unwrap();

        assert_eq!(quote.tax, decimal("80"));
    }

    #[test]
    fn exempt_items_have_no_tax() {
        let quote = quote(&[item("1000", 1)], &Discount::None, TaxRegion::Exempt).unwrap();

        assert_eq!(quote.tax, Decimal::default());
    }

    #[test]
    fn tax_is_charged_after_discounts() {
        let quote = quote(&[item("2000", 1)], &Discount::Fixed(decimal("1000")), TaxRegion::Domestic).unwrap();

        assert_eq!(quote.total, decimal("1100"));
    }
}
