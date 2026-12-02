<?php

namespace Tests\Feature;

use App\Enums\CustomFieldKind;
use App\Enums\Role;
use App\Events\TaskUpdated;
use App\Models\CustomField;
use App\Models\CustomFieldValue;
use App\Models\Organization;
use App\Models\Project;
use App\Models\Task;
use App\Models\User;
use Illuminate\Support\Facades\Event;
use Inertia\Testing\AssertableInertia as Assert;
use PHPUnit\Framework\Attributes\Test;
use Tests\TestCase;

class TaskCustomFieldTest extends TestCase
{
    private Organization $organization;

    private Project $project;

    private User $member;

    private Task $task;

    private CustomField $customer;

    private CustomField $budget;

    private CustomField $size;

    protected function setUp(): void
    {
        parent::setUp();

        $this->organization = Organization::factory()->create();
        $this->project = $this->projectIn($this->organization, ['key' => 'WEB']);
        $this->member = $this->memberOf($this->organization);
        $this->task = $this->taskIn($this->project);
        $this->size = CustomField::factory()->for($this->project)->select(['S', 'M', 'L'])->create(['name' => 'Size', 'position' => 2]);
        $this->customer = CustomField::factory()->for($this->project)->create(['name' => 'Customer', 'position' => 0]);
        $this->budget = CustomField::factory()->for($this->project)->kind(CustomFieldKind::Number)->create(['name' => 'Budget', 'position' => 1]);
    }

    #[Test]
    public function guests_are_redirected_to_login(): void
    {
        $this->put("/tasks/{$this->task->id}/custom-fields", ['values' => []])->assertRedirect('/login');
    }

    #[Test]
    public function members_can_set_values(): void
    {
        Event::fake([TaskUpdated::class]);

        $this->actingAs($this->member)
            ->put("/tasks/{$this->task->id}/custom-fields", ['values' => [
                $this->customer->id => 'Acme',
                $this->budget->id => 12.5,
                $this->size->id => 'M',
            ]])
            ->assertRedirect("/tasks/{$this->task->id}")
            ->assertSessionHas('success');

        $this->assertEquals(
            [$this->customer->id => 'Acme', $this->budget->id => '12.5', $this->size->id => 'M'],
            $this->task->customFieldValues()->pluck('value', 'custom_field_id')->all(),
        );

        Event::assertDispatched(TaskUpdated::class, fn (TaskUpdated $event) => $event->actor->is($this->member)
            && $event->changes === ['custom_fields' => [
                'Customer' => [null, 'Acme'],
                'Budget' => [null, '12.5'],
                'Size' => [null, 'M'],
            ]]);
    }

    #[Test]
    public function fields_left_out_keep_their_values_and_null_clears_one(): void
    {
        CustomFieldValue::factory()->for($this->task)->for($this->customer, 'field')->create(['value' => 'Acme']);
        CustomFieldValue::factory()->for($this->task)->for($this->size, 'field')->create(['value' => 'S']);

        $this->actingAs($this->member)
            ->put("/tasks/{$this->task->id}/custom-fields", ['values' => [$this->customer->id => null, $this->budget->id => 3]])
            ->assertSessionHasNoErrors();

        $this->assertEquals(
            [$this->budget->id => '3', $this->size->id => 'S'],
            $this->task->customFieldValues()->pluck('value', 'custom_field_id')->all(),
        );
    }

    #[Test]
    public function the_activity_log_records_changed_values_only(): void
    {
        CustomFieldValue::factory()->for($this->task)->for($this->customer, 'field')->create(['value' => 'Acme']);
        CustomFieldValue::factory()->for($this->task)->for($this->size, 'field')->create(['value' => 'S']);

        $this->actingAs($this->member)->put("/tasks/{$this->task->id}/custom-fields", ['values' => [
            $this->customer->id => 'Acme',
            $this->size->id => 'L',
        ]]);

        $this->assertSame(
            ['changes' => ['custom_fields' => ['Size' => ['S', 'L']]]],
            $this->task->activities()->where('kind', 'task_updated')->sole()->properties,
        );
    }

    #[Test]
    public function unchanged_values_dispatch_nothing(): void
    {
        Event::fake([TaskUpdated::class]);
        CustomFieldValue::factory()->for($this->task)->for($this->customer, 'field')->create(['value' => 'Acme']);

        $this->actingAs($this->member)
            ->put("/tasks/{$this->task->id}/custom-fields", ['values' => [$this->customer->id => 'Acme', $this->size->id => '']])
            ->assertSessionHasNoErrors();

        Event::assertNotDispatched(TaskUpdated::class);
    }

    #[Test]
    public function values_are_checked_against_their_field(): void
    {
        $required = CustomField::factory()->for($this->project)->kind(CustomFieldKind::Date)->required()->create(['position' => 3]);
        $elsewhere = CustomField::factory()->create();

        $this->actingAs($this->member)
            ->from("/tasks/{$this->task->id}")
            ->put("/tasks/{$this->task->id}/custom-fields", ['values' => [
                $this->customer->id => str_repeat('a', 501),
                $this->budget->id => 'lots',
                $this->size->id => 'XL',
                $required->id => null,
                $elsewhere->id => 'x',
            ]])
            ->assertRedirect("/tasks/{$this->task->id}")
            ->assertSessionHasErrors([
                "values.{$this->customer->id}",
                "values.{$this->budget->id}",
                "values.{$this->size->id}",
                "values.{$required->id}",
                "values.{$elsewhere->id}",
            ]);

        $this->actingAs($this->member)
            ->put("/tasks/{$this->task->id}/custom-fields", ['values' => [$required->id => '2026-02-30']])
            ->assertSessionHasErrors("values.{$required->id}");

        $this->actingAs($this->member)->put("/tasks/{$this->task->id}/custom-fields", [])->assertSessionHasErrors('values');
        $this->actingAs($this->member)->put("/tasks/{$this->task->id}/custom-fields", ['values' => 'Acme'])->assertSessionHasErrors('values');

        $this->assertDatabaseCount('custom_field_values', 0);
    }

    #[Test]
    public function writing_values_needs_write_access(): void
    {
        $payload = ['values' => [$this->customer->id => 'Acme']];

        $this->actingAs($this->memberOf($this->organization, Role::Guest))->put("/tasks/{$this->task->id}/custom-fields", $payload)->assertForbidden();
        $this->actingAs(User::factory()->create())->put("/tasks/{$this->task->id}/custom-fields", $payload)->assertNotFound();

        $this->project->update(['archived_at' => now()]);
        $this->actingAs($this->member)->put("/tasks/{$this->task->id}/custom-fields", $payload)->assertForbidden();

        $this->assertDatabaseCount('custom_field_values', 0);
    }

    #[Test]
    public function the_task_page_lists_the_fields_with_their_values(): void
    {
        CustomFieldValue::factory()->for($this->task)->for($this->size, 'field')->create(['value' => 'L']);

        $this->actingAs($this->member)->get("/tasks/{$this->task->id}")->assertInertia(fn (Assert $page) => $page
            ->component('Tasks/Show')
            ->has('custom_fields', 3)
            ->where('custom_fields.0', [
                'id' => $this->customer->id,
                'name' => 'Customer',
                'kind' => 'text',
                'options' => null,
                'required' => false,
                'value' => null,
            ])
            ->where('custom_fields.1.id', $this->budget->id)
            ->where('custom_fields.2.id', $this->size->id)
            ->where('custom_fields.2.options', ['S', 'M', 'L'])
            ->where('custom_fields.2.value', 'L')
            ->where('task.custom_fields.2.value', 'L'));
    }

    #[Test]
    public function the_api_task_includes_the_fields(): void
    {
        CustomFieldValue::factory()->for($this->task)->for($this->budget, 'field')->create(['value' => '7']);

        $this->withApiToken($this->member, ['read'])
            ->getJson("/api/v1/tasks/{$this->task->id}")
            ->assertOk()
            ->assertJsonCount(3, 'data.custom_fields')
            ->assertJsonPath('data.custom_fields.1', [
                'id' => $this->budget->id,
                'name' => 'Budget',
                'kind' => 'number',
                'options' => null,
                'required' => false,
                'value' => '7',
            ]);
    }

    #[Test]
    public function the_task_list_filters_by_exact_custom_field_values(): void
    {
        $acme = $this->task;
        $other = $this->taskIn($this->project);
        $this->taskIn($this->project);
        CustomFieldValue::factory()->for($acme)->for($this->customer, 'field')->create(['value' => 'Acme']);
        CustomFieldValue::factory()->for($other)->for($this->customer, 'field')->create(['value' => 'Acme Corp']);
        CustomFieldValue::factory()->for($other)->for($this->size, 'field')->create(['value' => 'M']);

        $this->actingAs($this->member)
            ->get("/projects/{$this->project->id}/tasks?cf[{$this->customer->id}]=Acme&cf[x]=1&cf[{$this->size->id}]=")
            ->assertInertia(fn (Assert $page) => $page
                ->component('Tasks/Index')
                ->has('tasks.data', 1)
                ->where('tasks.data.0.id', $acme->id)
                ->where('filters', ["cf.{$this->customer->id}" => 'Acme'])
                ->has('custom_fields', 3)
                ->where('custom_fields.0', ['id' => $this->customer->id, 'name' => 'Customer', 'kind' => 'text', 'options' => null])
                ->where('custom_fields.2.options', ['S', 'M', 'L']));

        $this->withApiToken($this->member, ['read'])
            ->getJson("/api/v1/projects/{$this->project->id}/tasks?cf[{$this->size->id}]=M")
            ->assertJsonCount(1, 'data')
            ->assertJsonPath('data.0.id', $other->id);
    }

    #[Test]
    public function saved_filters_accept_custom_field_keys(): void
    {
        $url = "/projects/{$this->project->id}/saved-filters";

        $this->actingAs($this->member)
            ->post($url, ['name' => 'Acme work', 'filters' => ["cf.{$this->customer->id}" => 'Acme', 'status' => 'all']])
            ->assertRedirect($url)
            ->assertSessionHasNoErrors();

        $this->assertEquals(["cf.{$this->customer->id}" => 'Acme', 'status' => 'all'], $this->project->savedFilters()->sole()->filters);

        $this->actingAs($this->member)
            ->post($url, ['name' => 'Broken', 'filters' => ['cf.x' => 'Acme']])
            ->assertSessionHasErrors('filters');

        $this->actingAs($this->member)
            ->post($url, ['name' => 'Too long', 'filters' => ["cf.{$this->customer->id}" => str_repeat('a', 201)]])
            ->assertSessionHasErrors("filters.cf.{$this->customer->id}");
    }
}
