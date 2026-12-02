<?php

namespace App\Support;

use App\Enums\Priority;
use App\Models\Task;
use App\Models\User;
use Carbon\CarbonImmutable;
use Carbon\CarbonInterface;
use Illuminate\Database\Eloquent\Builder;

/**
 * The task list query string (also what saved filters store). Unknown keys and
 * invalid values are dropped rather than rejected, so a stale URL still works.
 */
final class TaskFilters
{
    public const KEYS = ['assignee', 'label', 'priority', 'due', 'q', 'status'];

    public const DUE = ['overdue', 'today', 'week', 'none'];

    public const STATUSES = ['open', 'done', 'all'];

    /**
     * @param  array<string, string>  $values
     */
    private function __construct(private readonly array $values) {}

    /**
     * @param  array<array-key, mixed>  $input
     */
    public static function fromInput(array $input): self
    {
        $input = array_map(
            fn ($value) => is_scalar($value) ? trim((string) $value) : '',
            array_intersect_key($input, array_flip(self::KEYS)),
        );

        $values = array_filter([
            'assignee' => self::assignee($input['assignee'] ?? ''),
            'label' => ctype_digit($input['label'] ?? '') ? $input['label'] : null,
            'priority' => Priority::tryFrom($input['priority'] ?? '')?->value,
            'due' => in_array($input['due'] ?? '', self::DUE, true) ? $input['due'] : null,
            'q' => ($input['q'] ?? '') !== '' ? mb_substr($input['q'], 0, 200) : null,
            'status' => in_array($input['status'] ?? '', self::STATUSES, true) ? $input['status'] : null,
        ], fn (?string $value) => $value !== null);

        return new self($values);
    }

    /**
     * Only the filters that were given; the open-tasks default for status is implied.
     *
     * @return array<string, string>
     */
    public function toArray(): array
    {
        return $this->values;
    }

    /**
     * @param  Builder<Task>  $query
     * @return Builder<Task>
     */
    public function apply(Builder $query, User $user): Builder
    {
        $today = $user->today();

        return $query
            ->when($this->values['assignee'] ?? null, fn (Builder $query, string $assignee) => match ($assignee) {
                'me' => $query->where('assignee_id', $user->id),
                'none' => $query->whereNull('assignee_id'),
                default => $query->where('assignee_id', (int) $assignee),
            })
            ->when($this->values['label'] ?? null, fn (Builder $query, string $label) => $query
                ->whereHas('labels', fn (Builder $query) => $query->whereKey((int) $label)))
            ->when($this->values['priority'] ?? null, fn (Builder $query, string $priority) => $query->where('priority', $priority))
            ->when($this->values['due'] ?? null, fn (Builder $query, string $due) => $this->applyDue($query, $due, $today))
            ->when($this->values['q'] ?? null, fn (Builder $query, string $term) => $query->where(fn (Builder $query) => $query
                ->whereLike('title', '%'.self::escapeLike($term).'%', caseSensitive: false)
                ->orWhereLike('description', '%'.self::escapeLike($term).'%', caseSensitive: false)))
            ->when($this->values['status'] ?? 'open', fn (Builder $query, string $status) => match ($status) {
                'open' => $query->whereNull('completed_at'),
                'done' => $query->whereNotNull('completed_at'),
                default => $query,
            });
    }

    /**
     * The last day counted as "this week": the coming Sunday (today if it is Sunday).
     */
    public static function endOfWeek(CarbonImmutable $today): CarbonImmutable
    {
        return $today->endOfWeek(CarbonInterface::SUNDAY)->startOfDay();
    }

    /**
     * @param  Builder<Task>  $query
     * @return Builder<Task>
     */
    private function applyDue(Builder $query, string $due, CarbonImmutable $today): Builder
    {
        return match ($due) {
            'overdue' => $query->whereDate('due_on', '<', $today),
            'today' => $query->whereDate('due_on', $today),
            'week' => $query->whereBetween('due_on', [$today->toDateString(), self::endOfWeek($today)->toDateString()]),
            default => $query->whereNull('due_on'),
        };
    }

    private static function assignee(string $value): ?string
    {
        return in_array($value, ['me', 'none'], true) || ctype_digit($value) ? $value : null;
    }

    private static function escapeLike(string $term): string
    {
        return str_replace(['\\', '%', '_'], ['\\\\', '\\%', '\\_'], $term);
    }
}
