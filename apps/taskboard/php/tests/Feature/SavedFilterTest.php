<?php

namespace Tests\Feature;

use App\Enums\Role;
use App\Enums\Visibility;
use App\Models\Organization;
use App\Models\Project;
use App\Models\SavedFilter;
use App\Models\User;
use Inertia\Testing\AssertableInertia as Assert;
use PHPUnit\Framework\Attributes\Test;
use Tests\TestCase;

class SavedFilterTest extends TestCase
{
    private Organization $organization;

    private Project $project;

    private User $guest;

    protected function setUp(): void
    {
        parent::setUp();

        $this->organization = Organization::factory()->create();
        $this->project = $this->projectIn($this->organization);
        $this->guest = $this->memberOf($this->organization, Role::Guest);
    }

    #[Test]
    public function guests_are_redirected_to_login(): void
    {
        $filter = SavedFilter::factory()->for($this->project)->create();

        $this->get("/projects/{$this->project->id}/saved-filters")->assertRedirect('/login');
        $this->post("/projects/{$this->project->id}/saved-filters", ['name' => 'Mine', 'filters' => []])->assertRedirect('/login');
        $this->delete("/saved-filters/{$filter->id}")->assertRedirect('/login');
    }

    #[Test]
    public function index_lists_only_my_filters_by_name(): void
    {
        $zeta = SavedFilter::factory()->for($this->project)->for($this->guest)->create(['name' => 'Zeta']);
        $alpha = SavedFilter::factory()->for($this->project)->for($this->guest)->create(['name' => 'Alpha', 'filters' => ['assignee' => 'me']]);
        SavedFilter::factory()->for($this->project)->create();
        SavedFilter::factory()->for($this->guest)->create();

        $this->actingAs($this->guest)
            ->get("/projects/{$this->project->id}/saved-filters")
            ->assertInertia(fn (Assert $page) => $page
                ->component('SavedFilters/Index')
                ->where('project.id', $this->project->id)
                ->has('saved_filters', 2)
                ->where('saved_filters.0.id', $alpha->id)
                ->where('saved_filters.0.filters', ['assignee' => 'me'])
                ->where('saved_filters.1.id', $zeta->id));
    }

    #[Test]
    public function anyone_who_can_see_the_project_can_save_a_filter(): void
    {
        $this->actingAs($this->guest)
            ->post("/projects/{$this->project->id}/saved-filters", [
                'name' => 'My urgent work',
                'filters' => ['assignee' => 'me', 'priority' => 'urgent', 'status' => 'open'],
            ])
            ->assertRedirect("/projects/{$this->project->id}/saved-filters")
            ->assertSessionHas('success');

        $filter = SavedFilter::sole();
        $this->assertSame($this->guest->id, $filter->user_id);
        $this->assertSame($this->project->id, $filter->project_id);
        $this->assertEquals(['assignee' => 'me', 'priority' => 'urgent', 'status' => 'open'], $filter->filters);
    }

    #[Test]
    public function an_empty_filter_set_can_be_saved(): void
    {
        $this->actingAs($this->guest)
            ->post("/projects/{$this->project->id}/saved-filters", ['name' => 'Everything open', 'filters' => []])
            ->assertSessionHasNoErrors();

        $this->assertSame([], SavedFilter::sole()->filters);
    }

    #[Test]
    public function store_validates_input(): void
    {
        SavedFilter::factory()->for($this->project)->for($this->guest)->create(['name' => 'Taken']);
        SavedFilter::factory()->for($this->project)->create(['name' => 'Someone elses']);
        $url = "/projects/{$this->project->id}/saved-filters";

        $this->actingAs($this->guest)
            ->from($url)
            ->post($url, ['name' => 'Taken', 'filters' => ['page' => '2']])
            ->assertRedirect($url)
            ->assertSessionHasErrors(['name', 'filters']);

        $this->actingAs($this->guest)
            ->post($url, ['name' => str_repeat('a', 51)])
            ->assertSessionHasErrors(['name', 'filters']);

        $this->actingAs($this->guest)
            ->post($url, ['name' => 'Bad value', 'filters' => ['label' => ['3']]])
            ->assertSessionHasErrors('filters.label');

        $this->actingAs($this->guest)
            ->post($url, ['name' => 'Someone elses', 'filters' => ['q' => 'login']])
            ->assertSessionHasNoErrors();
    }

    #[Test]
    public function outsiders_cannot_save_filters(): void
    {
        $private = $this->projectIn($this->organization, ['visibility' => Visibility::Private]);
        $payload = ['name' => 'Mine', 'filters' => []];

        $this->actingAs(User::factory()->create())->get("/projects/{$this->project->id}/saved-filters")->assertNotFound();
        $this->actingAs(User::factory()->create())->post("/projects/{$this->project->id}/saved-filters", $payload)->assertNotFound();
        $this->actingAs($this->guest)->post("/projects/{$private->id}/saved-filters", $payload)->assertNotFound();
        $this->assertDatabaseCount('saved_filters', 0);
    }

    #[Test]
    public function owners_can_delete_their_filters(): void
    {
        $filter = SavedFilter::factory()->for($this->project)->for($this->guest)->create();

        $this->actingAs($this->guest)
            ->delete("/saved-filters/{$filter->id}")
            ->assertRedirect("/projects/{$this->project->id}/saved-filters")
            ->assertSessionHas('success');

        $this->assertModelMissing($filter);
    }

    #[Test]
    public function other_peoples_filters_are_not_found(): void
    {
        $filter = SavedFilter::factory()->for($this->project)->create();

        $this->actingAs($this->memberOf($this->organization, Role::Owner))->delete("/saved-filters/{$filter->id}")->assertNotFound();

        $this->assertModelExists($filter);
    }
}
