<?php

namespace App\Models;

use App\Enums\Role;
use App\Enums\Visibility;
use App\Models\Concerns\Auditable;
use Database\Factories\ProjectFactory;
use Illuminate\Database\Eloquent\Attributes\Fillable;
use Illuminate\Database\Eloquent\Attributes\Scope;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Factories\HasFactory;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;
use Illuminate\Database\Eloquent\Relations\BelongsToMany;
use Illuminate\Database\Eloquent\Relations\HasMany;
use Illuminate\Support\Facades\DB;

#[Fillable(['organization_id', 'key', 'name', 'description', 'visibility', 'lead_id', 'next_task_number', 'archived_at'])]
class Project extends Model
{
    /** @use HasFactory<ProjectFactory> */
    use Auditable, HasFactory;

    public const DEFAULT_COLUMNS = [
        ['name' => 'To Do', 'position' => 0, 'is_done' => false],
        ['name' => 'In Progress', 'position' => 1, 'is_done' => false],
        ['name' => 'Done', 'position' => 2, 'is_done' => true],
    ];

    /**
     * @return BelongsTo<Organization, $this>
     */
    public function organization(): BelongsTo
    {
        return $this->belongsTo(Organization::class);
    }

    /**
     * @return BelongsTo<User, $this>
     */
    public function lead(): BelongsTo
    {
        return $this->belongsTo(User::class, 'lead_id');
    }

    /**
     * @return HasMany<Column, $this>
     */
    public function columns(): HasMany
    {
        return $this->hasMany(Column::class)->orderBy('position')->orderBy('id');
    }

    /**
     * @return HasMany<Task, $this>
     */
    public function tasks(): HasMany
    {
        return $this->hasMany(Task::class)->chaperone('project');
    }

    /**
     * @return HasMany<Label, $this>
     */
    public function labels(): HasMany
    {
        return $this->hasMany(Label::class);
    }

    /**
     * @return HasMany<Milestone, $this>
     */
    public function milestones(): HasMany
    {
        return $this->hasMany(Milestone::class);
    }

    /**
     * @return HasMany<TaskTemplate, $this>
     */
    public function taskTemplates(): HasMany
    {
        return $this->hasMany(TaskTemplate::class);
    }

    /**
     * @return HasMany<CustomField, $this>
     */
    public function customFields(): HasMany
    {
        return $this->hasMany(CustomField::class)->orderBy('position')->orderBy('id');
    }

    /**
     * @return HasMany<ProjectMember, $this>
     */
    public function projectMembers(): HasMany
    {
        return $this->hasMany(ProjectMember::class);
    }

    /**
     * @return BelongsToMany<User, $this>
     */
    public function members(): BelongsToMany
    {
        return $this->belongsToMany(User::class, 'project_members')->withTimestamps();
    }

    /**
     * @return HasMany<Activity, $this>
     */
    public function activities(): HasMany
    {
        return $this->hasMany(Activity::class);
    }

    /**
     * @return HasMany<SavedFilter, $this>
     */
    public function savedFilters(): HasMany
    {
        return $this->hasMany(SavedFilter::class);
    }

    /**
     * @return HasMany<AutomationRule, $this>
     */
    public function automationRules(): HasMany
    {
        return $this->hasMany(AutomationRule::class);
    }

    /**
     * Projects the user can see: organization-wide ones in their organizations,
     * plus private ones they belong to or administer.
     *
     * @param  Builder<self>  $query
     */
    #[Scope]
    protected function visibleTo(Builder $query, User $user): void
    {
        $query
            ->whereIn('organization_id', $user->memberships()->select('organization_id'))
            ->where(fn (Builder $query) => $query
                ->where('visibility', Visibility::Organization)
                ->orWhereIn('id', ProjectMember::query()->select('project_id')->where('user_id', $user->id))
                ->orWhereIn('organization_id', $user->memberships()
                    ->select('organization_id')
                    ->whereIn('role', [Role::Owner, Role::Admin])));
    }

    /**
     * @param  Builder<self>  $query
     */
    #[Scope]
    protected function archived(Builder $query, bool $archived = true): void
    {
        $archived ? $query->whereNotNull('archived_at') : $query->whereNull('archived_at');
    }

    /**
     * @param  Builder<self>  $query
     */
    #[Scope]
    protected function withOpenTasksCount(Builder $query): void
    {
        $query->withCount(['tasks as open_tasks_count' => fn (Builder $query) => $query->whereNull('completed_at')]);
    }

    /**
     * Users who can see this project.
     *
     * @return Builder<User>
     */
    public function viewers(): Builder
    {
        return $this->usersWithAccess(includeGuests: true);
    }

    /**
     * Users who can be assigned tasks: viewers who aren't guests.
     *
     * @return Builder<User>
     */
    public function assignees(): Builder
    {
        return $this->usersWithAccess(includeGuests: false);
    }

    /**
     * @return Builder<User>
     */
    private function usersWithAccess(bool $includeGuests): Builder
    {
        return User::query()
            ->whereIn('id', Membership::query()
                ->select('user_id')
                ->where('organization_id', $this->organization_id)
                ->unless($includeGuests, fn (Builder $query) => $query->where('role', '!=', Role::Guest))
                ->when($this->isPrivate(), fn (Builder $query) => $query->where(fn (Builder $query) => $query
                    ->whereIn('role', [Role::Owner, Role::Admin])
                    ->orWhereIn('user_id', $this->projectMembers()->select('user_id')))))
            ->orderBy('name');
    }

    public function firstColumn(bool $done): ?Column
    {
        return $this->columns()->where('is_done', $done)->first();
    }

    /**
     * Hands out the next task number, locking the project row so concurrent creates never collide.
     */
    public function claimNextTaskNumber(): int
    {
        return DB::transaction(function (): int {
            $number = (int) static::query()->whereKey($this->id)->lockForUpdate()->value('next_task_number');

            static::query()->whereKey($this->id)->update(['next_task_number' => $number + 1]);
            $this->next_task_number = $number + 1;

            return $number;
        });
    }

    public function hasMember(User $user): bool
    {
        return $this->projectMembers()->where('user_id', $user->id)->exists();
    }

    public function isPrivate(): bool
    {
        return $this->visibility === Visibility::Private;
    }

    public function isArchived(): bool
    {
        return $this->archived_at !== null;
    }

    public function isLedBy(User $user): bool
    {
        return $this->lead_id === $user->id;
    }

    /**
     * @return array<string, string>
     */
    protected function casts(): array
    {
        return [
            'visibility' => Visibility::class,
            'next_task_number' => 'integer',
            'archived_at' => 'datetime',
        ];
    }
}
