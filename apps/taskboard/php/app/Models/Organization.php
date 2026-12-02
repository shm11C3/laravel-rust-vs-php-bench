<?php

namespace App\Models;

use App\Enums\Plan;
use App\Models\Concerns\Auditable;
use App\Support\PlanLimit;
use App\Support\Slug;
use Database\Factories\OrganizationFactory;
use Illuminate\Database\Eloquent\Attributes\Fillable;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Factories\HasFactory;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsToMany;
use Illuminate\Database\Eloquent\Relations\HasMany;

#[Fillable(['name', 'slug', 'plan'])]
class Organization extends Model
{
    /** @use HasFactory<OrganizationFactory> */
    use Auditable, HasFactory;

    /**
     * @return HasMany<Membership, $this>
     */
    public function memberships(): HasMany
    {
        return $this->hasMany(Membership::class);
    }

    /**
     * @return BelongsToMany<User, $this>
     */
    public function members(): BelongsToMany
    {
        return $this->belongsToMany(User::class, 'memberships')->withPivot('role')->withTimestamps();
    }

    /**
     * @return HasMany<Project, $this>
     */
    public function projects(): HasMany
    {
        return $this->hasMany(Project::class);
    }

    /**
     * @return HasMany<Invitation, $this>
     */
    public function invitations(): HasMany
    {
        return $this->hasMany(Invitation::class);
    }

    /**
     * @return HasMany<Webhook, $this>
     */
    public function webhooks(): HasMany
    {
        return $this->hasMany(Webhook::class);
    }

    /**
     * @return HasMany<AutomationRule, $this>
     */
    public function automationRules(): HasMany
    {
        return $this->hasMany(AutomationRule::class);
    }

    /**
     * @return HasMany<AuditLog, $this>
     */
    public function auditLogs(): HasMany
    {
        return $this->hasMany(AuditLog::class);
    }

    public static function uniqueSlugFor(string $name): string
    {
        $base = Slug::fromName($name);

        $taken = static::query()
            ->where('slug', $base)
            ->orWhere('slug', 'like', $base.'-%')
            ->pluck('slug')
            ->all();

        return Slug::unique($base, $taken);
    }

    public function hasMember(User $user): bool
    {
        return $this->memberships()->where('user_id', $user->id)->exists();
    }

    public function activeProjectsCount(): int
    {
        return $this->projects()->archived(false)->count();
    }

    /**
     * Memberships plus pending invitations. A pending invitation for $exceptEmail (the one being
     * replaced or accepted) is left out: it already holds the seat being asked for.
     */
    public function seatsTaken(?string $exceptEmail = null): int
    {
        $pendingInvitations = $this->invitations()
            ->pending()
            ->when($exceptEmail, fn (Builder $query, string $email) => $query->whereRaw('lower(email) <> ?', [mb_strtolower($email)]))
            ->count();

        return $this->memberships()->count() + $pendingInvitations;
    }

    public function hasRoomForProject(): bool
    {
        return PlanLimit::allows($this->plan->projectsLimit(), $this->activeProjectsCount());
    }

    public function hasRoomForMember(?string $exceptEmail = null): bool
    {
        return PlanLimit::allows($this->plan->membersLimit(), $this->seatsTaken($exceptEmail));
    }

    /**
     * @return array{projects: int, projects_limit: int|null, members: int, members_limit: int|null}
     */
    public function usage(): array
    {
        return [
            'projects' => $this->activeProjectsCount(),
            'projects_limit' => $this->plan->projectsLimit(),
            'members' => $this->seatsTaken(),
            'members_limit' => $this->plan->membersLimit(),
        ];
    }

    protected function auditedOrganizationId(): int
    {
        return $this->id;
    }

    /**
     * @return array<string, string>
     */
    protected function casts(): array
    {
        return [
            'plan' => Plan::class,
        ];
    }
}
