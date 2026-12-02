<?php

namespace Tests\Feature;

use App\Enums\ActivityKind;
use App\Enums\Role;
use App\Enums\Visibility;
use App\Models\Activity;
use App\Models\Organization;
use App\Models\Project;
use App\Models\User;
use Inertia\Testing\AssertableInertia as Assert;
use PHPUnit\Framework\Attributes\Test;
use Tests\TestCase;

class ActivityTest extends TestCase
{
    private Organization $organization;

    private Project $project;

    protected function setUp(): void
    {
        parent::setUp();

        $this->organization = Organization::factory()->create();
        $this->project = $this->projectIn($this->organization, ['key' => 'WEB']);
    }

    #[Test]
    public function guests_are_redirected_to_login(): void
    {
        $this->get("/projects/{$this->project->id}/activities")->assertRedirect('/login');
    }

    #[Test]
    public function index_lists_the_projects_activities_newest_first(): void
    {
        $guest = $this->memberOf($this->organization, Role::Guest, ['name' => 'Gus']);
        $task = $this->taskIn($this->project, ['title' => 'Fix login']);
        $older = Activity::factory()->for($this->project)->for($guest)->create(['created_at' => now()->subHour()]);
        $newer = Activity::factory()->for($this->project)->for($guest)->create([
            'task_id' => $task->id,
            'kind' => ActivityKind::TaskMoved,
            'properties' => ['from_column' => 1, 'to_column' => 2],
        ]);
        Activity::factory()->create();

        $this->actingAs($guest)
            ->get("/projects/{$this->project->id}/activities")
            ->assertInertia(fn (Assert $page) => $page
                ->component('Activities/Index')
                ->where('project.id', $this->project->id)
                ->has('activities.data', 2)
                ->where('activities.per_page', 30)
                ->where('activities.data.0', [
                    'id' => $newer->id,
                    'kind' => 'task_moved',
                    'properties' => ['from_column' => 1, 'to_column' => 2],
                    'created_at' => $newer->created_at->toJSON(),
                    'user' => ['id' => $guest->id, 'name' => 'Gus'],
                    'task' => ['id' => $task->id, 'key' => "WEB-{$task->number}", 'title' => 'Fix login'],
                ])
                ->where('activities.data.1.id', $older->id)
                ->where('activities.data.1.properties', [])
                ->where('activities.data.1.task', null));
    }

    #[Test]
    public function index_paginates_by_thirty(): void
    {
        Activity::factory()->for($this->project)->count(31)->create();

        $this->actingAs($this->memberOf($this->organization))
            ->get("/projects/{$this->project->id}/activities?page=2")
            ->assertInertia(fn (Assert $page) => $page->has('activities.data', 1)->where('activities.total', 31));
    }

    #[Test]
    public function index_is_hidden_from_outsiders_and_private_projects(): void
    {
        $private = $this->projectIn($this->organization, ['visibility' => Visibility::Private]);

        $this->actingAs(User::factory()->create())->get("/projects/{$this->project->id}/activities")->assertNotFound();
        $this->actingAs($this->memberOf($this->organization))->get("/projects/{$private->id}/activities")->assertNotFound();
    }
}
