<?php

namespace Tests\Feature;

use App\Enums\Role;
use App\Models\Label;
use App\Models\Organization;
use App\Models\ProjectMember;
use App\Models\User;
use Illuminate\Support\Carbon;
use PHPUnit\Framework\Attributes\Test;
use Tests\TestCase;

class ProjectArchiveTest extends TestCase
{
    private Organization $organization;

    protected function setUp(): void
    {
        parent::setUp();

        $this->organization = Organization::factory()->create();
    }

    #[Test]
    public function guests_are_redirected_to_login(): void
    {
        $project = $this->projectIn($this->organization);

        $this->post("/projects/{$project->id}/archive")->assertRedirect('/login');
        $this->delete("/projects/{$project->id}/archive")->assertRedirect('/login');
    }

    #[Test]
    public function managers_can_archive_and_restore(): void
    {
        $lead = $this->memberOf($this->organization);
        $project = $this->projectIn($this->organization, ['lead_id' => $lead->id]);

        $this->actingAs($lead)
            ->post("/projects/{$project->id}/archive")
            ->assertRedirect("/projects/{$project->id}")
            ->assertSessionHas('success');
        $this->assertTrue($project->fresh()->isArchived());

        $this->actingAs($lead)
            ->delete("/projects/{$project->id}/archive")
            ->assertRedirect("/projects/{$project->id}");
        $this->assertFalse($project->fresh()->isArchived());
    }

    #[Test]
    public function archiving_twice_keeps_the_original_timestamp(): void
    {
        $archivedAt = Carbon::parse('2026-01-01 00:00:00');
        $project = $this->projectIn($this->organization, ['archived_at' => $archivedAt]);

        $this->actingAs($this->memberOf($this->organization, Role::Admin))
            ->post("/projects/{$project->id}/archive")
            ->assertRedirect("/projects/{$project->id}");

        $this->assertTrue($project->fresh()->archived_at->equalTo($archivedAt));
    }

    #[Test]
    public function members_and_outsiders_cannot_archive(): void
    {
        $project = $this->projectIn($this->organization);

        $this->actingAs($this->memberOf($this->organization))->post("/projects/{$project->id}/archive")->assertForbidden();
        $this->actingAs(User::factory()->create())->post("/projects/{$project->id}/archive")->assertNotFound();

        $this->assertFalse($project->fresh()->isArchived());
    }

    #[Test]
    public function archived_projects_are_read_only(): void
    {
        $admin = $this->memberOf($this->organization, Role::Admin);
        $project = $this->projectIn($this->organization, ['archived_at' => now()]);
        $column = $project->columns->first();
        $label = Label::factory()->for($project)->create();
        $projectMember = ProjectMember::factory()->for($project)->create();

        $this->actingAs($admin)->get("/projects/{$project->id}")->assertOk();
        $this->actingAs($admin)->get("/projects/{$project->id}/labels")->assertOk();
        $this->actingAs($admin)->get("/projects/{$project->id}/members")->assertOk();

        $this->actingAs($admin)->get("/projects/{$project->id}/edit")->assertForbidden();
        $this->actingAs($admin)->put("/projects/{$project->id}", ['name' => 'X', 'visibility' => 'organization'])->assertForbidden();
        $this->actingAs($admin)->post("/projects/{$project->id}/columns", ['name' => 'QA'])->assertForbidden();
        $this->actingAs($admin)->put("/columns/{$column->id}", ['name' => 'QA'])->assertForbidden();
        $this->actingAs($admin)->put("/columns/{$column->id}/position", ['position' => 2])->assertForbidden();
        $this->actingAs($admin)->delete("/columns/{$column->id}")->assertForbidden();
        $this->actingAs($admin)->post("/projects/{$project->id}/labels", ['name' => 'new', 'color' => '#000000'])->assertForbidden();
        $this->actingAs($admin)->put("/labels/{$label->id}", ['name' => 'new', 'color' => '#000000'])->assertForbidden();
        $this->actingAs($admin)->delete("/labels/{$label->id}")->assertForbidden();
        $this->actingAs($admin)->post("/projects/{$project->id}/members", ['user_id' => $admin->id])->assertForbidden();
        $this->actingAs($admin)->delete("/project-members/{$projectMember->id}")->assertForbidden();

        $this->actingAs($admin)->delete("/projects/{$project->id}/archive")->assertRedirect("/projects/{$project->id}");
        $this->assertFalse($project->fresh()->isArchived());
    }
}
