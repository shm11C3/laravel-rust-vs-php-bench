<?php

namespace Tests\Feature;

use App\Enums\Role;
use App\Enums\Visibility;
use App\Models\Milestone;
use App\Models\Organization;
use App\Models\Project;
use App\Models\User;
use Illuminate\Support\Carbon;
use Inertia\Testing\AssertableInertia as Assert;
use PHPUnit\Framework\Attributes\Test;
use Tests\TestCase;

class MilestoneTest extends TestCase
{
    private Organization $organization;

    private Project $project;

    private User $member;

    protected function setUp(): void
    {
        parent::setUp();

        $this->organization = Organization::factory()->create();
        $this->project = $this->projectIn($this->organization);
        $this->member = $this->memberOf($this->organization);
    }

    #[Test]
    public function guests_are_redirected_to_login(): void
    {
        $milestone = Milestone::factory()->for($this->project)->create();

        $this->get("/projects/{$this->project->id}/milestones")->assertRedirect('/login');
        $this->post("/projects/{$this->project->id}/milestones", ['name' => 'v1'])->assertRedirect('/login');
        $this->get("/milestones/{$milestone->id}")->assertRedirect('/login');
        $this->put("/milestones/{$milestone->id}", ['name' => 'v1'])->assertRedirect('/login');
        $this->delete("/milestones/{$milestone->id}")->assertRedirect('/login');
        $this->post("/milestones/{$milestone->id}/closure")->assertRedirect('/login');
        $this->delete("/milestones/{$milestone->id}/closure")->assertRedirect('/login');
    }

    #[Test]
    public function index_lists_open_milestones_first_by_due_date_with_progress(): void
    {
        $closed = Milestone::factory()->for($this->project)->closed()->create(['due_on' => '2026-01-01']);
        $undated = Milestone::factory()->for($this->project)->create(['due_on' => null]);
        $later = Milestone::factory()->for($this->project)->create(['due_on' => '2026-12-31']);
        $sooner = Milestone::factory()->for($this->project)->create(['due_on' => '2026-12-10']);
        Milestone::factory()->create();
        $this->taskIn($this->project, ['milestone_id' => $sooner->id, 'completed_at' => now()]);
        $this->taskIn($this->project, ['milestone_id' => $sooner->id]);
        $this->taskIn($this->project, ['milestone_id' => $sooner->id]);

        $this->actingAs($this->memberOf($this->organization, Role::Guest))
            ->get("/projects/{$this->project->id}/milestones")
            ->assertInertia(fn (Assert $page) => $page
                ->component('Milestones/Index')
                ->where('project.id', $this->project->id)
                ->where('milestones', fn ($milestones) => collect($milestones)->pluck('id')->all() === [$sooner->id, $later->id, $undated->id, $closed->id])
                ->where('milestones.0.due_on', '2026-12-10')
                ->where('milestones.0.progress', ['total' => 3, 'done' => 1, 'percent' => 33])
                ->where('milestones.1.progress', ['total' => 0, 'done' => 0, 'percent' => 0])
                ->has('milestones.3.closed_at')
                ->has('milestones.0', fn (Assert $milestone) => $milestone
                    ->hasAll(['id', 'project_id', 'name', 'description', 'starts_on', 'due_on', 'closed_at', 'created_at', 'updated_at', 'progress'])));
    }

    #[Test]
    public function milestones_of_hidden_projects_are_not_found(): void
    {
        $private = $this->projectIn($this->organization, ['visibility' => Visibility::Private]);
        $milestone = Milestone::factory()->for($private)->create();
        $outsider = User::factory()->create();

        $this->actingAs($this->member)->get("/projects/{$private->id}/milestones")->assertNotFound();
        $this->actingAs($this->member)->get("/milestones/{$milestone->id}")->assertNotFound();
        $this->actingAs($outsider)->get("/projects/{$this->project->id}/milestones")->assertNotFound();
    }

    #[Test]
    public function members_can_create_milestones(): void
    {
        $this->actingAs($this->member)
            ->post("/projects/{$this->project->id}/milestones", [
                'name' => 'Beta',
                'description' => 'First public build',
                'starts_on' => '2026-12-01',
                'due_on' => '2026-12-01',
            ])
            ->assertRedirect("/projects/{$this->project->id}/milestones")
            ->assertSessionHas('success');

        $milestone = Milestone::sole();
        $this->assertSame($this->project->id, $milestone->project_id);
        $this->assertSame('Beta', $milestone->name);
        $this->assertSame('2026-12-01', $milestone->due_on->toDateString());
        $this->assertNull($milestone->closed_at);
    }

    #[Test]
    public function store_validates_input(): void
    {
        Milestone::factory()->for($this->project)->create(['name' => 'Beta']);
        Milestone::factory()->create(['name' => 'Gamma']);

        $this->actingAs($this->member)
            ->from("/projects/{$this->project->id}/milestones")
            ->post("/projects/{$this->project->id}/milestones", ['name' => 'Beta', 'description' => str_repeat('a', 2001)])
            ->assertRedirect("/projects/{$this->project->id}/milestones")
            ->assertSessionHasErrors(['name', 'description']);

        $this->actingAs($this->member)
            ->post("/projects/{$this->project->id}/milestones", ['name' => str_repeat('a', 101), 'starts_on' => 'soon', 'due_on' => 'later'])
            ->assertSessionHasErrors(['name', 'starts_on', 'due_on']);

        $this->actingAs($this->member)
            ->post("/projects/{$this->project->id}/milestones", ['name' => 'Delta', 'starts_on' => '2026-12-10', 'due_on' => '2026-12-09'])
            ->assertSessionHasErrors(['due_on'])
            ->assertSessionDoesntHaveErrors(['starts_on']);

        $this->actingAs($this->member)
            ->post("/projects/{$this->project->id}/milestones", ['name' => 'Gamma', 'starts_on' => null, 'due_on' => '2026-12-09'])
            ->assertSessionHasNoErrors();
    }

    #[Test]
    public function writing_needs_member_access_to_an_active_project(): void
    {
        $milestone = Milestone::factory()->for($this->project)->create();
        $guest = $this->memberOf($this->organization, Role::Guest);
        $outsider = User::factory()->create();

        foreach ([[$guest, 403], [$outsider, 404]] as [$user, $status]) {
            $this->actingAs($user)->post("/projects/{$this->project->id}/milestones", ['name' => 'New'])->assertStatus($status);
            $this->actingAs($user)->put("/milestones/{$milestone->id}", ['name' => 'Renamed'])->assertStatus($status);
            $this->actingAs($user)->delete("/milestones/{$milestone->id}")->assertStatus($status);
            $this->actingAs($user)->post("/milestones/{$milestone->id}/closure")->assertStatus($status);
            $this->actingAs($user)->delete("/milestones/{$milestone->id}/closure")->assertStatus($status);
        }

        $this->project->update(['archived_at' => now()]);
        $this->actingAs($this->member)->post("/projects/{$this->project->id}/milestones", ['name' => 'New'])->assertForbidden();
        $this->actingAs($this->member)->put("/milestones/{$milestone->id}", ['name' => 'Renamed'])->assertForbidden();
        $this->actingAs($this->member)->post("/milestones/{$milestone->id}/closure")->assertForbidden();

        $this->assertModelExists($milestone);
        $this->assertNotSame('Renamed', $milestone->fresh()->name);
    }

    #[Test]
    public function show_renders_the_tasks_progress_and_burndown(): void
    {
        Carbon::setTestNow('2026-12-04 12:00:00');
        $milestone = Milestone::factory()->for($this->project)->create(['starts_on' => '2026-12-02', 'due_on' => '2026-12-20']);
        $second = $this->taskIn($this->project, ['milestone_id' => $milestone->id, 'created_at' => '2026-12-01 10:00:00']);
        $first = $this->taskIn($this->project, [
            'milestone_id' => $milestone->id,
            'created_at' => '2026-12-01 09:00:00',
            'completed_at' => '2026-12-03 10:00:00',
        ]);
        $this->taskIn($this->project);

        $this->actingAs($this->member)
            ->get("/milestones/{$milestone->id}")
            ->assertInertia(fn (Assert $page) => $page
                ->component('Milestones/Show')
                ->where('project.id', $this->project->id)
                ->where('milestone.id', $milestone->id)
                ->where('milestone.progress', ['total' => 2, 'done' => 1, 'percent' => 50])
                ->where('tasks', fn ($tasks) => collect($tasks)->pluck('id')->all() === [$second->id, $first->id])
                ->where('tasks.0.milestone_id', $milestone->id)
                ->where('burndown', [
                    ['date' => '2026-12-02', 'remaining' => 2],
                    ['date' => '2026-12-03', 'remaining' => 1],
                    ['date' => '2026-12-04', 'remaining' => 1],
                ]));
    }

    #[Test]
    public function the_burndown_uses_the_viewers_timezone(): void
    {
        Carbon::setTestNow('2026-12-04 12:00:00');
        $this->member->update(['timezone' => 'Asia/Tokyo']);
        $milestone = Milestone::factory()->for($this->project)->create();
        $this->taskIn($this->project, [
            'milestone_id' => $milestone->id,
            'created_at' => '2026-12-02 16:00:00',
            'completed_at' => '2026-12-03 16:00:00',
        ]);

        $this->actingAs($this->member)
            ->get("/milestones/{$milestone->id}")
            ->assertInertia(fn (Assert $page) => $page->where('burndown', [
                ['date' => '2026-12-03', 'remaining' => 1],
                ['date' => '2026-12-04', 'remaining' => 0],
            ]));
    }

    #[Test]
    public function members_can_update_milestones(): void
    {
        $milestone = Milestone::factory()->for($this->project)->create(['name' => 'Beta']);
        Milestone::factory()->for($this->project)->create(['name' => 'Taken']);

        $this->actingAs($this->member)
            ->put("/milestones/{$milestone->id}", ['name' => 'Taken'])
            ->assertSessionHasErrors('name');

        $this->actingAs($this->member)
            ->put("/milestones/{$milestone->id}", ['name' => 'Beta', 'description' => null, 'starts_on' => null, 'due_on' => '2027-01-15'])
            ->assertRedirect("/milestones/{$milestone->id}")
            ->assertSessionHas('success');

        $this->assertSame('2027-01-15', $milestone->fresh()->due_on->toDateString());
    }

    #[Test]
    public function deleting_a_milestone_keeps_its_tasks(): void
    {
        $milestone = Milestone::factory()->for($this->project)->create();
        $task = $this->taskIn($this->project, ['milestone_id' => $milestone->id]);

        $this->actingAs($this->member)
            ->delete("/milestones/{$milestone->id}")
            ->assertRedirect("/projects/{$this->project->id}/milestones")
            ->assertSessionHas('success');

        $this->assertModelMissing($milestone);
        $this->assertNull($task->fresh()->milestone_id);
    }

    #[Test]
    public function milestones_can_be_closed_and_reopened(): void
    {
        $milestone = Milestone::factory()->for($this->project)->create();

        $this->actingAs($this->member)
            ->post("/milestones/{$milestone->id}/closure")
            ->assertRedirect("/milestones/{$milestone->id}")
            ->assertSessionHas('success');

        $closedAt = $milestone->fresh()->closed_at;
        $this->assertNotNull($closedAt);

        $this->travel(1)->hour();
        $this->actingAs($this->member)->post("/milestones/{$milestone->id}/closure");
        $this->assertTrue($milestone->fresh()->closed_at->equalTo($closedAt));

        $this->actingAs($this->member)
            ->delete("/milestones/{$milestone->id}/closure")
            ->assertRedirect("/milestones/{$milestone->id}");

        $this->assertNull($milestone->fresh()->closed_at);
    }
}
