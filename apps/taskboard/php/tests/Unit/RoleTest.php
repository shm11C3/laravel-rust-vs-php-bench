<?php

namespace Tests\Unit;

use App\Enums\Role;
use PHPUnit\Framework\Attributes\Test;
use PHPUnit\Framework\TestCase;

class RoleTest extends TestCase
{
    #[Test]
    public function roles_are_ordered_from_owner_down_to_guest(): void
    {
        $this->assertTrue(Role::Owner->atLeast(Role::Admin));
        $this->assertTrue(Role::Admin->atLeast(Role::Admin));
        $this->assertTrue(Role::Member->atLeast(Role::Guest));
        $this->assertFalse(Role::Member->atLeast(Role::Admin));
        $this->assertFalse(Role::Guest->atLeast(Role::Member));
        $this->assertFalse(Role::Admin->atLeast(Role::Owner));
    }

    #[Test]
    public function owner_cannot_be_invited(): void
    {
        $this->assertSame([Role::Admin, Role::Member, Role::Guest], Role::invitable());
    }
}
