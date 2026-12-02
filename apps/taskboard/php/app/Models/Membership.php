<?php

namespace App\Models;

use App\Enums\Role;
use App\Models\Concerns\Auditable;
use Database\Factories\MembershipFactory;
use Illuminate\Database\Eloquent\Attributes\Fillable;
use Illuminate\Database\Eloquent\Factories\HasFactory;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;

#[Fillable(['organization_id', 'user_id', 'role'])]
class Membership extends Model
{
    /** @use HasFactory<MembershipFactory> */
    use Auditable, HasFactory;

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
    public function user(): BelongsTo
    {
        return $this->belongsTo(User::class);
    }

    public function isLastOwner(): bool
    {
        return $this->role === Role::Owner
            && ! static::query()
                ->where('organization_id', $this->organization_id)
                ->where('role', Role::Owner)
                ->whereKeyNot($this->getKey())
                ->exists();
    }

    /**
     * Removing a member also drops them from the organization's private projects.
     */
    public function revoke(): void
    {
        ProjectMember::query()
            ->where('user_id', $this->user_id)
            ->whereIn('project_id', Project::query()->select('id')->where('organization_id', $this->organization_id))
            ->delete();

        $this->delete();
    }

    /**
     * @return array<string, string>
     */
    protected function casts(): array
    {
        return [
            'role' => Role::class,
        ];
    }
}
