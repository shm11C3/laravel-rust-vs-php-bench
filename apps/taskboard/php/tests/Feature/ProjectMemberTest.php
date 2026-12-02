<?php

namespace Tests\Feature;

use App\Enums\Role;
use App\Enums\Visibility;
use App\Models\Organization;
use App\Models\Project;
use App\Models\ProjectMember;
use App\Models\User;
use Inertia\Testing\AssertableInertia as Assert;
use PHPUnit\Framework\Attributes\Test;
use Tests\TestCase;

class ProjectMemberTest extends TestCase
{
    private Organization $organization;

    private Project $project;

    protected function setUp(): void
    {
        parent::setUp();

        $this->organization = Organization::factory()->create();
        $this->project = $this->projectIn($this->organization, ['visibility' => Visibility::Private]);
    }

    #[Test]
    public function guests_are_redirected_to_login(): void
    {
        $projectMember = ProjectMember::factory()->for($this->project)->create();

        $this->get("/projects/{$this->project->id}/members")->assertRedirect('/login');
        $this->post("/projects/{$this->project->id}/members", ['user_id' => 1])->assertRedirect('/login');
        $this->delete("/project-members/{$projectMember->id}")->assertRedirect('/login');
    }

    #[Test]
    public function index_lists_members_and_candidates(): void
    {
        $joined = $this->memberOf($this->organization, Role::Guest, ['name' => 'Joined']);
        $candidate = $this->memberOf($this->organization, attributes: ['name' => 'Candidate']);
        $projectMember = ProjectMember::factory()->for($this->project)->for($joined)->create();
        User::factory()->create();

        $this->actingAs($joined)
            ->get("/projects/{$this->project->id}/members")
            ->assertInertia(fn (Assert $page) => $page
                ->component('ProjectMembers/Index')
                ->where('project.id', $this->project->id)
                ->where('members', [[
                    'id' => $projectMember->id,
                    'user' => ['id' => $joined->id, 'name' => 'Joined', 'email' => $joined->email],
                ]])
                ->where('candidates', [['id' => $candidate->id, 'name' => 'Candidate']]));
    }

    #[Test]
    public function index_is_hidden_from_those_who_cannot_see_the_project(): void
    {
        $this->actingAs($this->memberOf($this->organization))
            ->get("/projects/{$this->project->id}/members")
            ->assertNotFound();
    }

    #[Test]
    public function managers_can_add_organization_members(): void
    {
        $member = $this->memberOf($this->organization);

        $this->actingAs($this->memberOf($this->organization, Role::Admin))
            ->post("/projects/{$this->project->id}/members", ['user_id' => $member->id])
            ->assertRedirect("/projects/{$this->project->id}/members")
            ->assertSessionHas('success');

        $this->assertTrue($this->project->hasMember($member));
    }

    #[Test]
    public function only_unjoined_organization_members_can_be_added(): void
    {
        $admin = $this->memberOf($this->organization, Role::Admin);
        $joined = $this->memberOf($this->organization);
        ProjectMember::factory()->for($this->project)->for($joined)->create();

        foreach ([$joined->id, User::factory()->create()->id, null] as $userId) {
            $this->actingAs($admin)
                ->from("/projects/{$this->project->id}/members")
                ->post("/projects/{$this->project->id}/members", ['user_id' => $userId])
                ->assertRedirect("/projects/{$this->project->id}/members")
                ->assertSessionHasErrors('user_id');
        }

        $this->assertSame(1, $this->project->projectMembers()->count());
    }

    #[Test]
    public function project_members_who_are_not_managers_cannot_add_others(): void
    {
        $joined = $this->memberOf($this->organization);
        ProjectMember::factory()->for($this->project)->for($joined)->create();
        $candidate = $this->memberOf($this->organization);

        $this->actingAs($joined)
            ->post("/projects/{$this->project->id}/members", ['user_id' => $candidate->id])
            ->assertForbidden();

        $this->actingAs($this->memberOf($this->organization))
            ->post("/projects/{$this->project->id}/members", ['user_id' => $candidate->id])
            ->assertNotFound();
    }

    #[Test]
    public function managers_can_remove_members(): void
    {
        $lead = $this->memberOf($this->organization);
        $this->project->update(['lead_id' => $lead->id]);
        ProjectMember::factory()->for($this->project)->for($lead)->create();
        $projectMember = ProjectMember::factory()->for($this->project)->create();

        $this->actingAs($lead)
            ->delete("/project-members/{$projectMember->id}")
            ->assertRedirect("/projects/{$this->project->id}/members")
            ->assertSessionHas('success');

        $this->assertModelMissing($projectMember);
    }

    #[Test]
    public function others_cannot_remove_members(): void
    {
        $projectMember = ProjectMember::factory()->for($this->project)->create();
        $joined = $this->memberOf($this->organization);
        ProjectMember::factory()->for($this->project)->for($joined)->create();

        $this->actingAs($joined)->delete("/project-members/{$projectMember->id}")->assertForbidden();
        $this->actingAs(User::factory()->create())->delete("/project-members/{$projectMember->id}")->assertNotFound();

        $this->assertModelExists($projectMember);
    }
}
