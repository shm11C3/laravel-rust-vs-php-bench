<?php

namespace App\Models;

use Database\Factories\AuditLogFactory;
use Illuminate\Database\Eloquent\Attributes\Fillable;
use Illuminate\Database\Eloquent\Factories\HasFactory;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;

/**
 * An administrative action in an organization, written by App\Models\Concerns\Auditable.
 */
#[Fillable(['organization_id', 'user_id', 'action', 'subject_type', 'subject_id', 'changes', 'ip_address'])]
class AuditLog extends Model
{
    /** @use HasFactory<AuditLogFactory> */
    use HasFactory;

    public const UPDATED_AT = null;

    public const ACTIONS = [
        'organization.updated',
        'membership.role_changed',
        'membership.removed',
        'invitation.created',
        'invitation.revoked',
        'project.created',
        'project.deleted',
        'project.archived',
        'project.unarchived',
        'webhook.created',
        'webhook.updated',
        'webhook.deleted',
        'webhook.secret_rotated',
        'automation_rule.created',
        'automation_rule.updated',
        'automation_rule.deleted',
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
    public function user(): BelongsTo
    {
        return $this->belongsTo(User::class);
    }

    /**
     * @return array<string, string>
     */
    protected function casts(): array
    {
        return [
            'changes' => 'array',
        ];
    }
}
