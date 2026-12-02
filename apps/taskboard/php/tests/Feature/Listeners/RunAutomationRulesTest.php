<?php

namespace Tests\Feature\Listeners;

use App\Enums\AutomationTrigger;
use App\Enums\Priority;
use App\Enums\Role;
use App\Models\AutomationRule;
use App\Models\Column;
use App\Models\Comment;
use App\Models\Label;
use App\Models\Organization;
use App\Models\Project;
use App\Models\Task;
use App\Models\User;
use App\Services\TaskBoard;
use Illuminate\Support\Facades\Mail;
use PHPUnit\Framework\Attributes\Test;
use Tests\TestCase;

class RunAutomationRulesTest extends TestCase
{
    private Organization $organization;

    private Project $project;

    private User $actor;

    private Column $todo;

    private Column $doing;

    private Column $done;

    private TaskBoard $board;

    protected function setUp(): void
    {
        parent::setUp();

        Mail::fake();
        $this->organization = Organization::factory()->create();
        $this->project = $this->projectIn($this->organization);
        $this->actor = $this->memberOf($this->organization);
        [$this->todo, $this->doing, $this->done] = $this->project->columns()->get()->all();
        $this->board = app(TaskBoard::class);
    }

    #[Test]
    public function matching_rules_run_their_actions_in_order(): void
    {
        $bug = Label::factory()->for($this->project)->create();
        $assignee = $this->memberOf($this->organization);
        $this->rule(AutomationTrigger::TaskCreated, [['field' => 'priority', 'operator' => 'is', 'value' => 'urgent']], [
            ['type' => 'add_label', 'value' => $bug->id],
            ['type' => 'set_assignee', 'value' => $assignee->id],
            ['type' => 'post_comment', 'value' => 'Triaged @nobody'],
        ]);

        $urgent = $this->create(['priority' => Priority::Urgent]);
        $calm = $this->create(['priority' => Priority::Low]);

        $this->assertSame([$bug->id], $urgent->labels()->pluck('labels.id')->all());
        $this->assertSame($assignee->id, $urgent->fresh()->assignee_id);
        $comment = Comment::sole();
        $this->assertSame($urgent->id, $comment->task_id);
        $this->assertSame($this->actor->id, $comment->user_id);
        $this->assertSame('Triaged @nobody', $comment->body);
        $this->assertSame(0, $calm->labels()->count());
        $this->assertNull($calm->fresh()->assignee_id);
        $this->assertDatabaseHas('activities', ['task_id' => $urgent->id, 'kind' => 'task_assigned', 'user_id' => $this->actor->id]);
    }

    #[Test]
    public function each_rule_sees_what_earlier_rules_changed(): void
    {
        $bug = Label::factory()->for($this->project)->create();
        $this->rule(AutomationTrigger::TaskCreated, [], [['type' => 'set_priority', 'value' => 'urgent']]);
        $this->rule(AutomationTrigger::TaskCreated, [['field' => 'priority', 'operator' => 'is', 'value' => 'urgent']], [
            ['type' => 'add_label', 'value' => $bug->id],
        ]);

        $task = $this->create();

        $this->assertSame(Priority::Urgent, $task->fresh()->priority);
        $this->assertSame([$bug->id], $task->labels()->pluck('labels.id')->all());
    }

    #[Test]
    public function disabled_rules_other_triggers_and_other_projects_are_ignored(): void
    {
        $this->rule(AutomationTrigger::TaskCreated, [], [['type' => 'set_priority', 'value' => 'urgent']], ['enabled' => false]);
        $this->rule(AutomationTrigger::TaskMoved, [], [['type' => 'set_priority', 'value' => 'urgent']]);
        AutomationRule::factory()->for($this->projectIn($this->organization))->create([
            'actions' => [['type' => 'set_priority', 'value' => 'urgent']],
        ]);

        $this->assertSame(Priority::None, $this->create()->fresh()->priority);
    }

    #[Test]
    public function moving_by_rule_ignores_wip_limits(): void
    {
        $this->doing->update(['wip_limit' => 1]);
        $this->taskIn($this->project, [], $this->doing);
        $this->rule(AutomationTrigger::TaskCreated, [], [['type' => 'move_to_column', 'value' => $this->doing->id]]);

        $task = $this->create();

        $this->assertSame($this->doing->id, $task->fresh()->column_id);
        $this->assertSame(1, $task->fresh()->position);
    }

    #[Test]
    public function events_raised_by_rules_run_rules_one_more_level_only(): void
    {
        $label = Label::factory()->for($this->project)->create();
        $this->rule(AutomationTrigger::TaskCreated, [], [['type' => 'move_to_column', 'value' => $this->doing->id]]);
        // Evaluated before the next rule moves the task on, so only a second TaskMoved run could match it.
        $this->rule(AutomationTrigger::TaskMoved, [['field' => 'column', 'operator' => 'is', 'value' => $this->done->id]], [
            ['type' => 'add_label', 'value' => $label->id],
        ]);
        $this->rule(AutomationTrigger::TaskMoved, [['field' => 'column', 'operator' => 'is', 'value' => $this->doing->id]], [
            ['type' => 'move_to_column', 'value' => $this->done->id],
        ]);
        $this->rule(AutomationTrigger::TaskCompleted, [], [['type' => 'set_priority', 'value' => 'low']]);

        $task = $this->create()->fresh();

        $this->assertSame($this->done->id, $task->column_id);
        $this->assertTrue($task->isCompleted());
        $this->assertSame(0, $task->labels()->count());
        $this->assertSame(Priority::None, $task->priority);
    }

    #[Test]
    public function user_actions_trigger_moved_and_completed_rules(): void
    {
        $this->rule(AutomationTrigger::TaskMoved, [], [['type' => 'set_priority', 'value' => 'high']]);
        $this->rule(AutomationTrigger::TaskCompleted, [['field' => 'priority', 'operator' => 'is', 'value' => 'high']], [
            ['type' => 'post_comment', 'value' => 'Done!'],
        ]);
        $task = $this->taskIn($this->project);

        $this->board->move($task, $this->doing, null, $this->actor);
        $this->assertSame(Priority::High, $task->fresh()->priority);

        $this->board->complete($task->fresh(), $this->actor);
        $this->assertSame('Done!', Comment::sole()->body);
    }

    #[Test]
    public function actions_whose_target_is_gone_are_skipped(): void
    {
        $label = Label::factory()->for($this->project)->create();
        $guest = $this->memberOf($this->organization, Role::Guest);
        $this->rule(AutomationTrigger::TaskCreated, [], [
            ['type' => 'set_assignee', 'value' => $guest->id],
            ['type' => 'add_label', 'value' => $label->id],
            ['type' => 'move_to_column', 'value' => $this->todo->id],
            ['type' => 'set_priority', 'value' => 'high'],
        ]);
        $label->delete();

        $task = $this->create()->fresh();

        $this->assertNull($task->assignee_id);
        $this->assertSame(0, $task->labels()->count());
        $this->assertSame(Priority::High, $task->priority);
        $this->assertSame(0, $task->activities()->where('kind', 'task_moved')->count());
    }

    #[Test]
    public function set_assignee_can_clear_the_assignee(): void
    {
        $this->rule(AutomationTrigger::TaskCreated, [['field' => 'assignee', 'operator' => 'is_set', 'value' => null]], [
            ['type' => 'set_assignee', 'value' => null],
        ]);

        $task = $this->create(['assignee_id' => $this->actor->id]);

        $this->assertNull($task->fresh()->assignee_id);
    }

    /**
     * @param  list<array<string, mixed>>  $conditions
     * @param  list<array<string, mixed>>  $actions
     * @param  array<string, mixed>  $attributes
     */
    private function rule(AutomationTrigger $trigger, array $conditions, array $actions, array $attributes = []): AutomationRule
    {
        return AutomationRule::factory()->for($this->project)->create([
            'trigger' => $trigger,
            'conditions' => $conditions,
            'actions' => $actions,
            ...$attributes,
        ]);
    }

    /**
     * @param  array<string, mixed>  $attributes
     */
    private function create(array $attributes = []): Task
    {
        return $this->board->create($this->project, $this->actor, ['title' => 'New task', ...$attributes]);
    }
}
