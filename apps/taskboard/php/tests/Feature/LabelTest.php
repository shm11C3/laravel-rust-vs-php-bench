<?php

namespace Tests\Feature;

use App\Enums\Role;
use App\Enums\Visibility;
use App\Models\Label;
use App\Models\Organization;
use App\Models\Project;
use App\Models\Task;
use App\Models\User;
use Inertia\Testing\AssertableInertia as Assert;
use PHPUnit\Framework\Attributes\Test;
use Tests\TestCase;

class LabelTest extends TestCase
{
    private Organization $organization;

    private Project $project;

    protected function setUp(): void
    {
        parent::setUp();

        $this->organization = Organization::factory()->create();
        $this->project = $this->projectIn($this->organization);
    }

    #[Test]
    public function guests_are_redirected_to_login(): void
    {
        $label = Label::factory()->for($this->project)->create();

        $this->get("/projects/{$this->project->id}/labels")->assertRedirect('/login');
        $this->post("/projects/{$this->project->id}/labels", ['name' => 'bug', 'color' => '#ff0000'])->assertRedirect('/login');
        $this->put("/labels/{$label->id}", ['name' => 'bug', 'color' => '#ff0000'])->assertRedirect('/login');
        $this->delete("/labels/{$label->id}")->assertRedirect('/login');
    }

    #[Test]
    public function index_lists_labels_with_task_counts(): void
    {
        $bug = Label::factory()->for($this->project)->create(['name' => 'bug']);
        Label::factory()->for($this->project)->create(['name' => 'chore']);
        Label::factory()->create();
        $bug->tasks()->attach(Task::factory()->for($this->project->columns->first())->count(2)->create());

        $this->actingAs($this->memberOf($this->organization, Role::Guest))
            ->get("/projects/{$this->project->id}/labels")
            ->assertInertia(fn (Assert $page) => $page
                ->component('Labels/Index')
                ->where('project.id', $this->project->id)
                ->has('labels', 2)
                ->where('labels.0.name', 'bug')
                ->where('labels.0.tasks_count', 2)
                ->where('labels.1.tasks_count', 0));
    }

    #[Test]
    public function index_hides_private_and_foreign_projects(): void
    {
        $private = $this->projectIn($this->organization, ['visibility' => Visibility::Private]);

        $this->actingAs($this->memberOf($this->organization))->get("/projects/{$private->id}/labels")->assertNotFound();
        $this->actingAs(User::factory()->create())->get("/projects/{$this->project->id}/labels")->assertNotFound();
    }

    #[Test]
    public function members_can_create_labels(): void
    {
        $this->actingAs($this->memberOf($this->organization))
            ->post("/projects/{$this->project->id}/labels", ['name' => 'bug', 'color' => '#FF00aa'])
            ->assertRedirect("/projects/{$this->project->id}/labels")
            ->assertSessionHas('success');

        $this->assertDatabaseHas('labels', ['project_id' => $this->project->id, 'name' => 'bug', 'color' => '#FF00aa']);
    }

    #[Test]
    public function store_validates_input(): void
    {
        $member = $this->memberOf($this->organization);
        Label::factory()->for($this->project)->create(['name' => 'bug']);
        Label::factory()->create(['name' => 'feature']);

        $this->actingAs($member)
            ->from("/projects/{$this->project->id}/labels")
            ->post("/projects/{$this->project->id}/labels", ['name' => 'bug', 'color' => 'red'])
            ->assertRedirect("/projects/{$this->project->id}/labels")
            ->assertSessionHasErrors(['name', 'color']);

        $this->actingAs($member)
            ->post("/projects/{$this->project->id}/labels", ['name' => str_repeat('a', 31), 'color' => '#12345'])
            ->assertSessionHasErrors(['name', 'color']);

        $this->actingAs($member)
            ->post("/projects/{$this->project->id}/labels", ['name' => 'feature', 'color' => '#123456'])
            ->assertSessionHasNoErrors();
    }

    #[Test]
    public function guests_cannot_write_labels(): void
    {
        $label = Label::factory()->for($this->project)->create();
        $guest = $this->memberOf($this->organization, Role::Guest);
        $outsider = User::factory()->create();
        $payload = ['name' => 'renamed', 'color' => '#000000'];

        $this->actingAs($guest)->post("/projects/{$this->project->id}/labels", $payload)->assertForbidden();
        $this->actingAs($guest)->put("/labels/{$label->id}", $payload)->assertForbidden();
        $this->actingAs($guest)->delete("/labels/{$label->id}")->assertForbidden();
        $this->actingAs($outsider)->post("/projects/{$this->project->id}/labels", $payload)->assertNotFound();
        $this->actingAs($outsider)->put("/labels/{$label->id}", $payload)->assertNotFound();
        $this->actingAs($outsider)->delete("/labels/{$label->id}")->assertNotFound();
    }

    #[Test]
    public function members_can_update_labels(): void
    {
        $label = Label::factory()->for($this->project)->create(['name' => 'bug']);

        $this->actingAs($this->memberOf($this->organization))
            ->put("/labels/{$label->id}", ['name' => 'bug', 'color' => '#abcdef'])
            ->assertRedirect("/projects/{$this->project->id}/labels")
            ->assertSessionHas('success');

        $this->assertSame('#abcdef', $label->fresh()->color);
    }

    #[Test]
    public function update_rejects_a_name_taken_by_another_label(): void
    {
        Label::factory()->for($this->project)->create(['name' => 'bug']);
        $label = Label::factory()->for($this->project)->create(['name' => 'chore']);

        $this->actingAs($this->memberOf($this->organization))
            ->from("/projects/{$this->project->id}/labels")
            ->put("/labels/{$label->id}", ['name' => 'bug', 'color' => 'nope'])
            ->assertSessionHasErrors(['name', 'color']);
    }

    #[Test]
    public function members_can_delete_labels(): void
    {
        $label = Label::factory()->for($this->project)->create();
        $task = Task::factory()->for($this->project->columns->first())->create();
        $task->labels()->attach($label);

        $this->actingAs($this->memberOf($this->organization))
            ->delete("/labels/{$label->id}")
            ->assertRedirect("/projects/{$this->project->id}/labels")
            ->assertSessionHas('success');

        $this->assertModelMissing($label);
        $this->assertModelExists($task);
        $this->assertDatabaseCount('task_labels', 0);
    }
}
