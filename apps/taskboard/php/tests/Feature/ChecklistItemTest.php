<?php

namespace Tests\Feature;

use App\Enums\Role;
use App\Models\ChecklistItem;
use App\Models\Organization;
use App\Models\Task;
use App\Models\User;
use PHPUnit\Framework\Attributes\Test;
use Tests\TestCase;

class ChecklistItemTest extends TestCase
{
    private Organization $organization;

    private Task $task;

    private User $member;

    protected function setUp(): void
    {
        parent::setUp();

        $this->organization = Organization::factory()->create();
        $this->task = $this->taskIn($this->projectIn($this->organization));
        $this->member = $this->memberOf($this->organization);
    }

    #[Test]
    public function guests_are_redirected_to_login(): void
    {
        $item = ChecklistItem::factory()->for($this->task)->create();

        $this->post("/tasks/{$this->task->id}/checklist-items", ['body' => 'x'])->assertRedirect('/login');
        $this->put("/checklist-items/{$item->id}", ['is_done' => true])->assertRedirect('/login');
        $this->delete("/checklist-items/{$item->id}")->assertRedirect('/login');
    }

    #[Test]
    public function members_can_add_items_at_the_end(): void
    {
        ChecklistItem::factory()->for($this->task)->create(['position' => 0]);

        $this->actingAs($this->member)
            ->post("/tasks/{$this->task->id}/checklist-items", ['body' => 'Write tests'])
            ->assertRedirect("/tasks/{$this->task->id}")
            ->assertSessionHas('success');

        $item = ChecklistItem::firstWhere('body', 'Write tests');
        $this->assertSame(1, $item->position);
        $this->assertFalse($item->is_done);
    }

    #[Test]
    public function store_validates_the_body(): void
    {
        $this->actingAs($this->member)
            ->from("/tasks/{$this->task->id}")
            ->post("/tasks/{$this->task->id}/checklist-items", ['body' => str_repeat('a', 501)])
            ->assertRedirect("/tasks/{$this->task->id}")
            ->assertSessionHasErrors('body');

        $this->actingAs($this->member)
            ->post("/tasks/{$this->task->id}/checklist-items", [])
            ->assertSessionHasErrors('body');
    }

    #[Test]
    public function members_can_tick_and_rename_items(): void
    {
        $item = ChecklistItem::factory()->for($this->task)->create(['body' => 'Old']);

        $this->actingAs($this->member)
            ->put("/checklist-items/{$item->id}", ['is_done' => true])
            ->assertRedirect("/tasks/{$this->task->id}");
        $this->assertTrue($item->fresh()->is_done);
        $this->assertSame('Old', $item->fresh()->body);

        $this->actingAs($this->member)->put("/checklist-items/{$item->id}", ['body' => 'New', 'is_done' => false]);
        $this->assertSame('New', $item->fresh()->body);
        $this->assertFalse($item->fresh()->is_done);
    }

    #[Test]
    public function update_validates_input(): void
    {
        $item = ChecklistItem::factory()->for($this->task)->create();

        $this->actingAs($this->member)
            ->from("/tasks/{$this->task->id}")
            ->put("/checklist-items/{$item->id}", ['body' => '', 'is_done' => 'yes please'])
            ->assertSessionHasErrors(['body', 'is_done']);
    }

    #[Test]
    public function deleting_an_item_closes_the_gap(): void
    {
        [$a, $b, $c] = ChecklistItem::factory()->for($this->task)->count(3)->sequence(
            ['position' => 0], ['position' => 1], ['position' => 2],
        )->create();

        $this->actingAs($this->member)
            ->delete("/checklist-items/{$b->id}")
            ->assertRedirect("/tasks/{$this->task->id}")
            ->assertSessionHas('success');

        $this->assertModelMissing($b);
        $this->assertSame([0, 1], [$a->fresh()->position, $c->fresh()->position]);
    }

    #[Test]
    public function checklist_items_require_write_access(): void
    {
        $item = ChecklistItem::factory()->for($this->task)->create();
        $guest = $this->memberOf($this->organization, Role::Guest);
        $outsider = User::factory()->create();

        $this->actingAs($guest)->post("/tasks/{$this->task->id}/checklist-items", ['body' => 'x'])->assertForbidden();
        $this->actingAs($guest)->put("/checklist-items/{$item->id}", ['is_done' => true])->assertForbidden();
        $this->actingAs($guest)->delete("/checklist-items/{$item->id}")->assertForbidden();
        $this->actingAs($outsider)->post("/tasks/{$this->task->id}/checklist-items", ['body' => 'x'])->assertNotFound();
        $this->actingAs($outsider)->put("/checklist-items/{$item->id}", ['is_done' => true])->assertNotFound();
        $this->actingAs($outsider)->delete("/checklist-items/{$item->id}")->assertNotFound();
    }
}
