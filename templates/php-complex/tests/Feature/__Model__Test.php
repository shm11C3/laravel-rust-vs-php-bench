<?php

namespace Tests\Feature;

use App\Jobs\Sync__Model__;
use App\Models\__Model__;
use App\Models\User;
use Illuminate\Foundation\Testing\RefreshDatabase;
use Illuminate\Support\Facades\Queue;
use Inertia\Testing\AssertableInertia as Assert;
use Tests\TestCase;

class __Model__Test extends TestCase
{
    use RefreshDatabase;

    public function test___models___are_listed(): void
    {
        __Model__::factory()->count(2)->create();

        $this->get('/__models__')
            ->assertOk()
            ->assertInertia(fn (Assert $page) => $page
                ->component('__Models__/Index')
                ->has('__models__'));
    }

    public function test_users_can_create_a___model__(): void
    {
        $user = User::factory()->create();
        Queue::fake();

        $this->actingAs($user)
            ->post('/__models__', ['title' => 'Hello', 'body' => 'First post.'])
            ->assertRedirect();

        $this->assertDatabaseHas('__models__', ['user_id' => $user->id, 'title' => 'Hello']);
        Queue::assertPushed(Sync__Model__::class, fn (Sync__Model__ $job) => $job->__model__->title === 'Hello');
    }

    public function test_a_title_is_required(): void
    {
        $user = User::factory()->create();

        $this->actingAs($user)
            ->post('/__models__', ['title' => '', 'body' => 'First post.'])
            ->assertInvalid(['title']);

        $this->assertDatabaseCount('__models__', 0);
    }

    public function test_owners_can_update_a___model__(): void
    {
        $user = User::factory()->create();
        $__model__ = __Model__::factory()->for($user)->create();

        $this->actingAs($user)
            ->put("/__models__/{$__model__->id}", ['title' => 'Updated', 'body' => 'New body.'])
            ->assertRedirect();

        $this->assertDatabaseHas('__models__', ['id' => $__model__->id, 'title' => 'Updated']);
    }

    public function test_others_cannot_delete_a___model__(): void
    {
        $stranger = User::factory()->create();
        $__model__ = __Model__::factory()->create();

        $this->actingAs($stranger)
            ->delete("/__models__/{$__model__->id}")
            ->assertForbidden();

        $this->assertModelExists($__model__);
    }
}
