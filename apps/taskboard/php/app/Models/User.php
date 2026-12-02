<?php

namespace App\Models;

use App\Enums\Role;
use App\Mail\PasswordResetMail;
use App\Mail\VerifyEmailMail;
use App\Models\Concerns\HasApiTokens;
use Carbon\CarbonImmutable;
use Database\Factories\UserFactory;
use Illuminate\Contracts\Auth\MustVerifyEmail;
use Illuminate\Database\Eloquent\Attributes\Fillable;
use Illuminate\Database\Eloquent\Attributes\Hidden;
use Illuminate\Database\Eloquent\Factories\HasFactory;
use Illuminate\Database\Eloquent\Relations\BelongsToMany;
use Illuminate\Database\Eloquent\Relations\HasMany;
use Illuminate\Foundation\Auth\User as Authenticatable;
use Illuminate\Support\Facades\Mail;

#[Fillable(['name', 'email', 'password', 'timezone'])]
#[Hidden(['password', 'remember_token'])]
class User extends Authenticatable implements MustVerifyEmail
{
    /** @use HasFactory<UserFactory> */
    use HasApiTokens, HasFactory;

    /**
     * @return HasMany<Membership, $this>
     */
    public function memberships(): HasMany
    {
        return $this->hasMany(Membership::class);
    }

    /**
     * @return BelongsToMany<Organization, $this>
     */
    public function organizations(): BelongsToMany
    {
        return $this->belongsToMany(Organization::class, 'memberships')->withPivot('role')->withTimestamps();
    }

    /**
     * @return HasMany<Task, $this>
     */
    public function assignedTasks(): HasMany
    {
        return $this->hasMany(Task::class, 'assignee_id');
    }

    /**
     * @return HasMany<UserNotification, $this>
     */
    public function notifications(): HasMany
    {
        return $this->hasMany(UserNotification::class);
    }

    /**
     * Whether leaving would strand an organization without an owner.
     */
    public function isSoleOwner(): bool
    {
        return $this->memberships()
            ->where('role', Role::Owner)
            ->get()
            ->contains(fn (Membership $membership) => $membership->isLastOwner());
    }

    /**
     * Users aren't Notifiable here, so the framework's verification and reset hooks send Mailables.
     */
    public function sendEmailVerificationNotification(): void
    {
        Mail::to($this)->send(new VerifyEmailMail($this));
    }

    /**
     * @param  string  $token
     */
    public function sendPasswordResetNotification($token): void
    {
        Mail::to($this)->send(new PasswordResetMail($this, $token));
    }

    public function roleIn(Organization|int $organization): ?Role
    {
        $organizationId = $organization instanceof Organization ? $organization->getKey() : $organization;

        return $this->memberships()->where('organization_id', $organizationId)->first()?->role;
    }

    /**
     * Midnight today in the user's timezone, which is what "today" means for due dates.
     */
    public function today(): CarbonImmutable
    {
        return CarbonImmutable::now($this->timezone ?: 'UTC')->startOfDay();
    }

    /**
     * @return array{id: int, name: string}
     */
    public function toRef(): array
    {
        return ['id' => $this->id, 'name' => $this->name];
    }

    /**
     * @return array<string, string>
     */
    protected function casts(): array
    {
        return [
            'email_verified_at' => 'datetime',
            'password' => 'hashed',
        ];
    }
}
