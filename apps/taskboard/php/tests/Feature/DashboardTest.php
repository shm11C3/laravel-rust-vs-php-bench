<?php

namespace Tests\Feature;

use App\Models\User;
use Inertia\Testing\AssertableInertia as Assert;
use PHPUnit\Framework\Attributes\Test;
use Tests\TestCase;

class DashboardTest extends TestCase
{
    #[Test]
    public function it_requires_authentication(): void
    {
        $this->get('/dashboard')->assertRedirect('/login');
    }

    #[Test]
    public function it_renders_the_dashboard(): void
    {
        $this->actingAs(User::factory()->create())
            ->get('/dashboard')
            ->assertInertia(fn (Assert $page) => $page
                ->component('Dashboard')
                ->has('assigned', 0)
                ->has('overdue', 0)
                ->has('due_this_week', 0)
                ->has('notifications', 0)
                ->has('organizations', 0));
    }
}
