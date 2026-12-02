<?php

namespace Tests\Feature;

use App\Enums\Role;
use App\Models\Organization;
use App\Models\Task;
use App\Models\TimeEntry;
use App\Models\User;
use Inertia\Testing\AssertableInertia as Assert;
use PHPUnit\Framework\Attributes\Test;
use Tests\TestCase;

class TimeEntryTest extends TestCase
{
    private Organization $organization;

    private Task $task;

    private User $member;

    protected function setUp(): void
    {
        parent::setUp();

        $this->organization = Organization::factory()->create();
        $this->task = $this->taskIn($this->projectIn($this->organization, ['key' => 'OPS']));
        $this->member = $this->memberOf($this->organization, attributes: ['name' => 'Mia']);
    }

    #[Test]
    public function guests_are_redirected_to_login(): void
    {
        $entry = TimeEntry::factory()->for($this->task)->create();

        $this->get("/tasks/{$this->task->id}/time-entries")->assertRedirect('/login');
        $this->post("/tasks/{$this->task->id}/time-entries", ['spent_on' => '2026-12-01', 'minutes' => 30])->assertRedirect('/login');
        $this->delete("/time-entries/{$entry->id}")->assertRedirect('/login');
    }

    #[Test]
    public function index_lists_entries_newest_first_with_the_total(): void
    {
        $older = TimeEntry::factory()->for($this->task)->for($this->member)->create(['spent_on' => '2026-11-30', 'minutes' => 30, 'note' => null]);
        $newer = TimeEntry::factory()->for($this->task)->create(['spent_on' => '2026-12-01', 'minutes' => 45]);
        TimeEntry::factory()->create();

        $this->actingAs($this->member)
            ->get("/tasks/{$this->task->id}/time-entries")
            ->assertInertia(fn (Assert $page) => $page
                ->component('TimeEntries/Index')
                ->where('task.id', $this->task->id)
                ->where('task.key', "OPS-{$this->task->number}")
                ->where('total_minutes', 75)
                ->has('entries', 2)
                ->where('entries.0.id', $newer->id)
                ->where('entries.0.can_delete', false)
                ->where('entries.1', [
                    'id' => $older->id,
                    'spent_on' => '2026-11-30',
                    'minutes' => 30,
                    'note' => null,
                    'user' => ['id' => $this->member->id, 'name' => 'Mia'],
                    'can_delete' => true,
                ]));
    }

    #[Test]
    public function index_is_hidden_from_outsiders(): void
    {
        $this->actingAs(User::factory()->create())->get("/tasks/{$this->task->id}/time-entries")->assertNotFound();
        $this->actingAs($this->memberOf($this->organization, Role::Guest))->get("/tasks/{$this->task->id}/time-entries")->assertOk();
    }

    #[Test]
    public function members_can_log_time(): void
    {
        $this->actingAs($this->member)
            ->post("/tasks/{$this->task->id}/time-entries", ['spent_on' => '2026-12-01', 'minutes' => 90, 'note' => 'Pairing'])
            ->assertRedirect("/tasks/{$this->task->id}/time-entries")
            ->assertSessionHas('success');

        $entry = TimeEntry::sole();
        $this->assertSame($this->member->id, $entry->user_id);
        $this->assertSame('2026-12-01', $entry->spent_on->toDateString());
        $this->assertSame(90, $entry->minutes);
        $this->assertSame('Pairing', $entry->note);
    }

    #[Test]
    public function store_validates_input(): void
    {
        $this->actingAs($this->member)
            ->from("/tasks/{$this->task->id}/time-entries")
            ->post("/tasks/{$this->task->id}/time-entries", ['spent_on' => 'yesterday-ish', 'minutes' => 0, 'note' => str_repeat('a', 501)])
            ->assertRedirect("/tasks/{$this->task->id}/time-entries")
            ->assertSessionHasErrors(['spent_on', 'minutes', 'note']);

        $this->actingAs($this->member)
            ->post("/tasks/{$this->task->id}/time-entries", ['minutes' => 1441])
            ->assertSessionHasErrors(['spent_on', 'minutes']);

        $this->assertDatabaseCount('time_entries', 0);
    }

    #[Test]
    public function logging_time_requires_write_access(): void
    {
        $payload = ['spent_on' => '2026-12-01', 'minutes' => 30];

        $this->actingAs($this->memberOf($this->organization, Role::Guest))->post("/tasks/{$this->task->id}/time-entries", $payload)->assertForbidden();
        $this->actingAs(User::factory()->create())->post("/tasks/{$this->task->id}/time-entries", $payload)->assertNotFound();
    }

    #[Test]
    public function owners_of_an_entry_and_admins_can_delete_it(): void
    {
        $own = TimeEntry::factory()->for($this->task)->for($this->member)->create();
        $other = TimeEntry::factory()->for($this->task)->create();

        $this->actingAs($this->member)->delete("/time-entries/{$other->id}")->assertForbidden();
        $this->actingAs(User::factory()->create())->delete("/time-entries/{$other->id}")->assertNotFound();

        $this->actingAs($this->member)
            ->delete("/time-entries/{$own->id}")
            ->assertRedirect("/tasks/{$this->task->id}/time-entries")
            ->assertSessionHas('success');
        $this->assertModelMissing($own);

        $this->actingAs($this->memberOf($this->organization, Role::Admin))->delete("/time-entries/{$other->id}");
        $this->assertModelMissing($other);
    }
}
