<?php

namespace Tests\Feature;

use App\Enums\Role;
use App\Models\Column;
use App\Models\Organization;
use App\Models\Project;
use App\Models\Task;
use App\Models\User;
use PHPUnit\Framework\Attributes\Test;
use Tests\TestCase;

class ColumnTest extends TestCase
{
    private Organization $organization;

    private Project $project;

    private User $admin;

    protected function setUp(): void
    {
        parent::setUp();

        $this->organization = Organization::factory()->create();
        $this->project = $this->projectIn($this->organization);
        $this->admin = $this->memberOf($this->organization, Role::Admin);
    }

    /**
     * @return list<array{string, int}>
     */
    private function board(): array
    {
        return $this->project->columns()->get()->map(fn (Column $column) => [$column->name, $column->position])->all();
    }

    #[Test]
    public function guests_are_redirected_to_login(): void
    {
        $column = $this->project->columns->first();

        $this->post("/projects/{$this->project->id}/columns", ['name' => 'QA'])->assertRedirect('/login');
        $this->put("/columns/{$column->id}", ['name' => 'QA'])->assertRedirect('/login');
        $this->delete("/columns/{$column->id}")->assertRedirect('/login');
        $this->put("/columns/{$column->id}/position", ['position' => 0])->assertRedirect('/login');
    }

    #[Test]
    public function managers_can_add_a_column_at_the_end(): void
    {
        $this->actingAs($this->admin)
            ->post("/projects/{$this->project->id}/columns", ['name' => 'QA', 'wip_limit' => 3, 'is_done' => false])
            ->assertRedirect("/projects/{$this->project->id}")
            ->assertSessionHas('success');

        $column = $this->project->columns()->firstWhere('name', 'QA');
        $this->assertSame(3, $column->position);
        $this->assertSame(3, $column->wip_limit);
        $this->assertFalse($column->is_done);
    }

    #[Test]
    public function store_validates_input(): void
    {
        $this->actingAs($this->admin)
            ->from("/projects/{$this->project->id}")
            ->post("/projects/{$this->project->id}/columns", ['name' => str_repeat('a', 51), 'wip_limit' => 0, 'is_done' => 'maybe'])
            ->assertRedirect("/projects/{$this->project->id}")
            ->assertSessionHasErrors(['name', 'wip_limit', 'is_done']);

        $this->actingAs($this->admin)
            ->post("/projects/{$this->project->id}/columns", ['name' => 'QA', 'wip_limit' => 1000])
            ->assertSessionHasErrors('wip_limit');

        $this->assertSame(3, $this->project->columns()->count());
    }

    #[Test]
    public function members_cannot_manage_columns(): void
    {
        $column = $this->project->columns->first();
        $member = $this->memberOf($this->organization);
        $outsider = User::factory()->create();

        $this->actingAs($member)->post("/projects/{$this->project->id}/columns", ['name' => 'QA'])->assertForbidden();
        $this->actingAs($member)->put("/columns/{$column->id}", ['name' => 'QA'])->assertForbidden();
        $this->actingAs($member)->delete("/columns/{$column->id}")->assertForbidden();
        $this->actingAs($outsider)->post("/projects/{$this->project->id}/columns", ['name' => 'QA'])->assertNotFound();
        $this->actingAs($outsider)->put("/columns/{$column->id}", ['name' => 'QA'])->assertNotFound();
        $this->actingAs($outsider)->delete("/columns/{$column->id}")->assertNotFound();
    }

    #[Test]
    public function managers_can_update_a_column(): void
    {
        $column = $this->project->columns->first();

        $this->actingAs($this->admin)
            ->put("/columns/{$column->id}", ['name' => 'Backlog', 'wip_limit' => null, 'is_done' => true])
            ->assertRedirect("/projects/{$this->project->id}")
            ->assertSessionHas('success');

        $column->refresh();
        $this->assertSame('Backlog', $column->name);
        $this->assertNull($column->wip_limit);
        $this->assertTrue($column->is_done);
        $this->assertSame(0, $column->position);
    }

    #[Test]
    public function update_validates_input(): void
    {
        $column = $this->project->columns->first();

        $this->actingAs($this->admin)
            ->from("/projects/{$this->project->id}")
            ->put("/columns/{$column->id}", ['name' => '', 'wip_limit' => 'many'])
            ->assertSessionHasErrors(['name', 'wip_limit']);
    }

    #[Test]
    public function deleting_a_column_closes_the_gap(): void
    {
        $doing = $this->project->columns()->firstWhere('name', 'In Progress');

        $this->actingAs($this->admin)
            ->delete("/columns/{$doing->id}")
            ->assertRedirect("/projects/{$this->project->id}")
            ->assertSessionHas('success');

        $this->assertModelMissing($doing);
        $this->assertSame([['To Do', 0], ['Done', 1]], $this->board());
    }

    #[Test]
    public function columns_with_tasks_cannot_be_deleted(): void
    {
        $column = $this->project->columns->first();
        Task::factory()->for($column)->create();

        $this->actingAs($this->admin)
            ->from("/projects/{$this->project->id}")
            ->delete("/columns/{$column->id}")
            ->assertRedirect("/projects/{$this->project->id}")
            ->assertSessionHasErrors('column');

        $this->assertModelExists($column);
    }

    #[Test]
    public function managers_can_reorder_columns(): void
    {
        $done = $this->project->columns()->firstWhere('name', 'Done');

        $this->actingAs($this->admin)
            ->put("/columns/{$done->id}/position", ['position' => 0])
            ->assertRedirect("/projects/{$this->project->id}")
            ->assertSessionHas('success');

        $this->assertSame([['Done', 0], ['To Do', 1], ['In Progress', 2]], $this->board());
    }

    #[Test]
    public function an_out_of_range_position_moves_the_column_last(): void
    {
        $todo = $this->project->columns()->firstWhere('name', 'To Do');

        $this->actingAs($this->admin)->put("/columns/{$todo->id}/position", ['position' => 42]);

        $this->assertSame([['In Progress', 0], ['Done', 1], ['To Do', 2]], $this->board());
    }

    #[Test]
    public function reordering_validates_the_position(): void
    {
        $column = $this->project->columns->first();

        $this->actingAs($this->admin)
            ->from("/projects/{$this->project->id}")
            ->put("/columns/{$column->id}/position", ['position' => -1])
            ->assertSessionHasErrors('position');

        $this->actingAs($this->admin)
            ->put("/columns/{$column->id}/position", [])
            ->assertSessionHasErrors('position');
    }

    #[Test]
    public function reordering_requires_a_manager(): void
    {
        $column = $this->project->columns->first();

        $this->actingAs($this->memberOf($this->organization))
            ->put("/columns/{$column->id}/position", ['position' => 2])
            ->assertForbidden();

        $this->actingAs(User::factory()->create())
            ->put("/columns/{$column->id}/position", ['position' => 2])
            ->assertNotFound();
    }
}
