<?php

namespace Tests\Feature;

use App\Models;
use App\Models\Project;
use App\Models\Task;
use App\Models\Webhook;
use Illuminate\Database\Eloquent\Model;
use PHPUnit\Framework\Attributes\DataProvider;
use PHPUnit\Framework\Attributes\Test;
use Tests\TestCase;

class ModelFactoryTest extends TestCase
{
    /**
     * @return array<string, array{class-string<Model>}>
     */
    public static function models(): array
    {
        return collect([
            Models\User::class, Models\Organization::class, Models\Membership::class, Models\Invitation::class,
            Project::class, Models\ProjectMember::class, Models\Column::class, Task::class,
            Models\Label::class, Models\ChecklistItem::class, Models\Comment::class, Models\Mention::class,
            Models\Attachment::class, Models\TimeEntry::class, Models\Watcher::class, Models\Activity::class,
            Models\UserNotification::class, Models\SavedFilter::class, Models\AutomationRule::class,
            Webhook::class, Models\WebhookDelivery::class, Models\Milestone::class, Models\TaskDependency::class,
            Models\ApiToken::class, Models\TaskTemplate::class, Models\CustomField::class, Models\CustomFieldValue::class,
            Models\AuditLog::class,
        ])->mapWithKeys(fn (string $class) => [class_basename($class) => [$class]])->all();
    }

    /**
     * @param  class-string<Model>  $class
     */
    #[Test]
    #[DataProvider('models')]
    public function every_model_factory_persists_a_record(string $class): void
    {
        $model = $class::factory()->create();

        $this->assertModelExists($model);
    }

    #[Test]
    public function tasks_are_numbered_per_project_and_expose_their_key(): void
    {
        $project = Project::factory()->withDefaultColumns()->create(['key' => 'WEB']);
        $tasks = Task::factory()->for($project->columns->first())->count(2)->create();

        $this->assertSame(['WEB-1', 'WEB-2'], $tasks->map->key->all());
        $this->assertSame(3, $project->fresh()->next_task_number);
    }

    #[Test]
    public function serialized_models_hide_secrets(): void
    {
        $webhook = Webhook::factory()->create();
        $invitation = Models\Invitation::factory()->create();

        $this->assertSame(64, strlen($webhook->secret));
        $this->assertArrayNotHasKey('secret', $webhook->toArray());
        $this->assertArrayNotHasKey('token', $invitation->toArray());
        $this->assertArrayNotHasKey('password', $invitation->inviter->toArray());
        $this->assertArrayNotHasKey('token_hash', Models\ApiToken::factory()->create()->toArray());
    }
}
