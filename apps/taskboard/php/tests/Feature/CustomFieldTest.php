<?php

namespace Tests\Feature;

use App\Enums\CustomFieldKind;
use App\Enums\Role;
use App\Models\CustomField;
use App\Models\CustomFieldValue;
use App\Models\Organization;
use App\Models\Project;
use App\Models\User;
use Inertia\Testing\AssertableInertia as Assert;
use PHPUnit\Framework\Attributes\Test;
use Tests\TestCase;

class CustomFieldTest extends TestCase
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

    #[Test]
    public function guests_are_redirected_to_login(): void
    {
        $field = CustomField::factory()->for($this->project)->create();

        $this->get("/projects/{$this->project->id}/custom-fields")->assertRedirect('/login');
        $this->post("/projects/{$this->project->id}/custom-fields", ['name' => 'Size', 'kind' => 'text'])->assertRedirect('/login');
        $this->put("/custom-fields/{$field->id}", ['name' => 'Size'])->assertRedirect('/login');
        $this->delete("/custom-fields/{$field->id}")->assertRedirect('/login');
    }

    #[Test]
    public function index_lists_the_fields_in_order_to_anyone_who_sees_the_project(): void
    {
        $second = CustomField::factory()->for($this->project)->select(['S', 'M'])->create(['name' => 'Size', 'position' => 1]);
        $first = CustomField::factory()->for($this->project)->create(['name' => 'Customer', 'position' => 0]);
        CustomField::factory()->create();

        $this->actingAs($this->memberOf($this->organization, Role::Guest))
            ->get("/projects/{$this->project->id}/custom-fields")
            ->assertInertia(fn (Assert $page) => $page
                ->component('CustomFields/Index')
                ->where('project.id', $this->project->id)
                ->has('fields', 2)
                ->where('fields.0.id', $first->id)
                ->where('fields.0.kind', 'text')
                ->where('fields.0.options', null)
                ->where('fields.0.required', false)
                ->where('fields.1.id', $second->id)
                ->where('fields.1.options', ['S', 'M']));
    }

    #[Test]
    public function managers_can_add_fields_at_the_end(): void
    {
        CustomField::factory()->for($this->project)->create(['position' => 0]);

        $this->actingAs($this->admin)
            ->post("/projects/{$this->project->id}/custom-fields", ['name' => 'Size', 'kind' => 'select', 'options' => ['S', 'M', 'L'], 'required' => true])
            ->assertRedirect("/projects/{$this->project->id}/custom-fields")
            ->assertSessionHas('success');

        $field = CustomField::firstWhere('name', 'Size');
        $this->assertSame(CustomFieldKind::Select, $field->kind);
        $this->assertSame(['S', 'M', 'L'], $field->options);
        $this->assertTrue($field->required);
        $this->assertSame(1, $field->position);
    }

    #[Test]
    public function options_are_ignored_for_other_kinds(): void
    {
        $this->actingAs($this->admin)
            ->post("/projects/{$this->project->id}/custom-fields", ['name' => 'Budget', 'kind' => 'number', 'options' => ['x', 'x']])
            ->assertSessionHasNoErrors();

        $field = CustomField::sole();
        $this->assertNull($field->options);
        $this->assertFalse($field->required);
    }

    #[Test]
    public function the_project_lead_can_manage_fields(): void
    {
        $lead = $this->memberOf($this->organization);
        $this->project->update(['lead_id' => $lead->id]);

        $this->actingAs($lead)
            ->post("/projects/{$this->project->id}/custom-fields", ['name' => 'Due quarter', 'kind' => 'text'])
            ->assertSessionHasNoErrors();

        $this->assertDatabaseCount('custom_fields', 1);
    }

    #[Test]
    public function store_validates_input(): void
    {
        $url = "/projects/{$this->project->id}/custom-fields";
        CustomField::factory()->for($this->project)->create(['name' => 'Taken']);

        $this->actingAs($this->admin)
            ->from($url)
            ->post($url, ['name' => 'Taken', 'kind' => 'colour', 'required' => 'maybe'])
            ->assertRedirect($url)
            ->assertSessionHasErrors(['name', 'kind', 'required']);

        $this->actingAs($this->admin)
            ->post($url, ['name' => str_repeat('a', 51), 'kind' => 'select', 'options' => []])
            ->assertSessionHasErrors(['name', 'options']);

        $this->actingAs($this->admin)
            ->post($url, ['name' => 'Size', 'kind' => 'select', 'options' => ['S', 'S', str_repeat('a', 51)]])
            ->assertSessionHasErrors(['options.0', 'options.1', 'options.2']);

        $this->actingAs($this->admin)
            ->post($url, ['name' => 'Size', 'kind' => 'select', 'options' => array_map(strval(...), range(1, 51))])
            ->assertSessionHasErrors('options');

        $this->actingAs($this->admin)->post($url, ['name' => 'Size', 'kind' => 'select'])->assertSessionHasErrors('options');

        $this->assertDatabaseCount('custom_fields', 1);
    }

    #[Test]
    public function names_only_need_to_be_unique_within_the_project(): void
    {
        CustomField::factory()->create(['name' => 'Size']);

        $this->actingAs($this->admin)
            ->post("/projects/{$this->project->id}/custom-fields", ['name' => 'Size', 'kind' => 'text'])
            ->assertSessionHasNoErrors();
    }

    #[Test]
    public function managers_can_update_a_field_but_not_its_kind(): void
    {
        $field = CustomField::factory()->for($this->project)->create(['name' => 'Customer', 'required' => true]);

        $this->actingAs($this->admin)
            ->put("/custom-fields/{$field->id}", ['name' => 'Client', 'kind' => 'number', 'options' => ['a']])
            ->assertRedirect("/projects/{$this->project->id}/custom-fields")
            ->assertSessionHas('success');

        $field->refresh();
        $this->assertSame('Client', $field->name);
        $this->assertSame(CustomFieldKind::Text, $field->kind);
        $this->assertNull($field->options);
        $this->assertTrue($field->required);

        $this->actingAs($this->admin)->put("/custom-fields/{$field->id}", ['name' => 'Client', 'required' => false]);
        $this->assertFalse($field->fresh()->required);
    }

    #[Test]
    public function removing_an_option_drops_the_values_that_used_it(): void
    {
        $field = CustomField::factory()->for($this->project)->select(['S', 'M', 'L'])->create();
        $small = CustomFieldValue::factory()->for($field, 'field')->for($this->taskIn($this->project))->create(['value' => 'S']);
        $large = CustomFieldValue::factory()->for($field, 'field')->for($this->taskIn($this->project))->create(['value' => 'L']);

        $this->actingAs($this->admin)
            ->put("/custom-fields/{$field->id}", ['name' => $field->name, 'options' => ['M', 'L', 'XL']])
            ->assertSessionHasNoErrors();

        $this->assertSame(['M', 'L', 'XL'], $field->fresh()->options);
        $this->assertModelMissing($small);
        $this->assertModelExists($large);
    }

    #[Test]
    public function update_validates_input(): void
    {
        $field = CustomField::factory()->for($this->project)->select()->create(['name' => 'Size']);
        CustomField::factory()->for($this->project)->create(['name' => 'Taken']);

        $this->actingAs($this->admin)
            ->from("/projects/{$this->project->id}/custom-fields")
            ->put("/custom-fields/{$field->id}", ['name' => 'Taken', 'options' => [], 'required' => 'yes'])
            ->assertRedirect("/projects/{$this->project->id}/custom-fields")
            ->assertSessionHasErrors(['name', 'options', 'required']);

        $this->actingAs($this->admin)
            ->put("/custom-fields/{$field->id}", ['name' => 'Size', 'options' => ['Small']])
            ->assertSessionHasNoErrors();
    }

    #[Test]
    public function deleting_a_field_removes_its_values_and_closes_the_gap(): void
    {
        $first = CustomField::factory()->for($this->project)->create(['position' => 0]);
        $second = CustomField::factory()->for($this->project)->create(['position' => 1]);
        $third = CustomField::factory()->for($this->project)->create(['position' => 2]);
        $value = CustomFieldValue::factory()->for($second, 'field')->for($this->taskIn($this->project))->create();

        $this->actingAs($this->admin)
            ->delete("/custom-fields/{$second->id}")
            ->assertRedirect("/projects/{$this->project->id}/custom-fields")
            ->assertSessionHas('success');

        $this->assertModelMissing($second);
        $this->assertModelMissing($value);
        $this->assertSame(0, $first->fresh()->position);
        $this->assertSame(1, $third->fresh()->position);
    }

    #[Test]
    public function only_project_managers_change_fields(): void
    {
        $field = CustomField::factory()->for($this->project)->create();
        $member = $this->memberOf($this->organization);

        $this->actingAs($member)->get("/projects/{$this->project->id}/custom-fields")->assertOk();
        $this->actingAs($member)->post("/projects/{$this->project->id}/custom-fields", ['name' => 'Size', 'kind' => 'text'])->assertForbidden();
        $this->actingAs($member)->put("/custom-fields/{$field->id}", ['name' => 'Size'])->assertForbidden();
        $this->actingAs($member)->delete("/custom-fields/{$field->id}")->assertForbidden();

        $this->assertDatabaseCount('custom_fields', 1);
    }

    #[Test]
    public function outsiders_and_private_projects_get_not_found(): void
    {
        $field = CustomField::factory()->for($this->project)->create();
        $outsider = User::factory()->create();
        $private = $this->projectIn($this->organization, ['visibility' => 'private']);
        $member = $this->memberOf($this->organization);

        $this->actingAs($outsider)->get("/projects/{$this->project->id}/custom-fields")->assertNotFound();
        $this->actingAs($outsider)->post("/projects/{$this->project->id}/custom-fields", ['name' => 'Size', 'kind' => 'text'])->assertNotFound();
        $this->actingAs($outsider)->put("/custom-fields/{$field->id}", ['name' => 'Size'])->assertNotFound();
        $this->actingAs($outsider)->delete("/custom-fields/{$field->id}")->assertNotFound();
        $this->actingAs($member)->get("/projects/{$private->id}/custom-fields")->assertNotFound();
    }

    #[Test]
    public function archived_projects_are_read_only(): void
    {
        $field = CustomField::factory()->for($this->project)->create();
        $this->project->update(['archived_at' => now()]);

        $this->actingAs($this->admin)->get("/projects/{$this->project->id}/custom-fields")->assertOk();
        $this->actingAs($this->admin)->post("/projects/{$this->project->id}/custom-fields", ['name' => 'Size', 'kind' => 'text'])->assertForbidden();
        $this->actingAs($this->admin)->put("/custom-fields/{$field->id}", ['name' => 'Size'])->assertForbidden();
        $this->actingAs($this->admin)->delete("/custom-fields/{$field->id}")->assertForbidden();
    }
}
