<?php

namespace Tests\Unit\__Models__;

use App\Domain\__Models__\Action;
use App\Domain\__Models__\Discount;
use App\Domain\__Models__\DiscountTooLarge;
use App\Domain\__Models__\InvalidTransition;
use App\Domain\__Models__\LineItem;
use App\Domain\__Models__\Pricing;
use App\Domain\__Models__\Role;
use App\Domain\__Models__\Status;
use App\Domain\__Models__\TaxRegion;
use PHPUnit\Framework\TestCase;

class __Model__DomainTest extends TestCase
{
    public function test_drafts_can_be_submitted(): void
    {
        $this->assertSame(Status::Submitted, Status::Draft->apply(Action::Submit));
    }

    public function test_submitted_items_can_be_approved(): void
    {
        $this->assertSame(Status::Approved, Status::Submitted->apply(Action::Approve));
    }

    public function test_submitted_items_can_be_rejected(): void
    {
        $this->assertSame(Status::Rejected, Status::Submitted->apply(Action::Reject));
    }

    public function test_rejected_items_can_be_reopened(): void
    {
        $this->assertSame(Status::Draft, Status::Rejected->apply(Action::Reopen));
    }

    public function test_approved_items_can_be_archived(): void
    {
        $this->assertSame(Status::Archived, Status::Approved->apply(Action::Archive));
    }

    public function test_drafts_cannot_be_approved(): void
    {
        $this->expectException(InvalidTransition::class);

        Status::Draft->apply(Action::Approve);
    }

    public function test_editors_can_submit(): void
    {
        $this->assertTrue(Role::Editor->can(Action::Submit));
    }

    public function test_viewers_cannot_submit(): void
    {
        $this->assertFalse(Role::Viewer->can(Action::Submit));
    }

    public function test_approvers_can_approve(): void
    {
        $this->assertTrue(Role::Approver->can(Action::Approve));
    }

    public function test_only_admins_can_archive(): void
    {
        $this->assertFalse(Role::Editor->can(Action::Archive));
        $this->assertTrue(Role::Admin->can(Action::Archive));
    }

    public function test_an_empty_quote_is_zero(): void
    {
        $quote = Pricing::quote([], Discount::none(), TaxRegion::Domestic);

        $this->assertTrue($quote->total->isZero());
    }

    public function test_the_subtotal_multiplies_quantities(): void
    {
        $quote = Pricing::quote([new LineItem('1200', 3), new LineItem('500', 2)], Discount::none(), TaxRegion::Exempt);

        $this->assertTrue($quote->subtotal->isEqualTo('4600'));
    }

    public function test_percent_discounts_round_to_whole_yen(): void
    {
        $quote = Pricing::quote([new LineItem('999', 1)], Discount::percent('15'), TaxRegion::Exempt);

        $this->assertTrue($quote->discount->isEqualTo('150'));
    }

    public function test_fixed_discounts_reduce_the_total(): void
    {
        $quote = Pricing::quote([new LineItem('3000', 1)], Discount::fixed('500'), TaxRegion::Exempt);

        $this->assertTrue($quote->total->isEqualTo('2500'));
    }

    public function test_discounts_cannot_exceed_the_subtotal(): void
    {
        $this->expectException(DiscountTooLarge::class);

        Pricing::quote([new LineItem('300', 1)], Discount::fixed('500'), TaxRegion::Exempt);
    }

    public function test_buy_two_get_one_free(): void
    {
        $quote = Pricing::quote([new LineItem('400', 6)], Discount::buyXGetY(2, 1), TaxRegion::Exempt);

        $this->assertTrue($quote->discount->isEqualTo('800'));
    }

    public function test_domestic_tax_is_ten_percent(): void
    {
        $quote = Pricing::quote([new LineItem('1000', 1)], Discount::none(), TaxRegion::Domestic);

        $this->assertTrue($quote->tax->isEqualTo('100'));
    }

    public function test_reduced_tax_is_eight_percent(): void
    {
        $quote = Pricing::quote([new LineItem('1000', 1)], Discount::none(), TaxRegion::Reduced);

        $this->assertTrue($quote->tax->isEqualTo('80'));
    }

    public function test_exempt_items_have_no_tax(): void
    {
        $quote = Pricing::quote([new LineItem('1000', 1)], Discount::none(), TaxRegion::Exempt);

        $this->assertTrue($quote->tax->isZero());
    }

    public function test_tax_is_charged_after_discounts(): void
    {
        $quote = Pricing::quote([new LineItem('2000', 1)], Discount::fixed('1000'), TaxRegion::Domestic);

        $this->assertTrue($quote->total->isEqualTo('1100'));
    }
}
