<?php

namespace App\Http\Controllers;

use App\Models\AuditLog;
use App\Models\Organization;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\Gate;
use Inertia\Inertia;
use Inertia\Response;

class AuditLogController extends Controller
{
    /**
     * Unknown actions and non-numeric user ids are ignored, like the task list's filters.
     */
    public function index(Request $request, Organization $organization): Response
    {
        Gate::authorize('viewAuditLogs', $organization);

        $action = $request->query('action');
        $action = in_array($action, AuditLog::ACTIONS, true) ? $action : null;
        $user = $request->query('user');
        $user = is_string($user) && ctype_digit($user) ? (int) $user : null;

        $logs = $organization->auditLogs()
            ->with('user:id,name')
            ->when($action, fn ($query, string $action) => $query->where('action', $action))
            ->when($user, fn ($query, int $user) => $query->where('user_id', $user))
            ->latest()
            ->latest('id')
            ->paginate(30)
            ->withQueryString()
            ->through(fn (AuditLog $log) => [
                'id' => $log->id,
                'action' => $log->action,
                'subject_type' => $log->subject_type,
                'subject_id' => $log->subject_id,
                'changes' => (object) $log->changes,
                'ip_address' => $log->ip_address,
                'created_at' => $log->created_at,
                'user' => $log->user?->toRef(),
            ]);

        return Inertia::render('AuditLogs/Index', [
            'organization' => $organization,
            'logs' => $logs,
            'filters' => ['action' => $action, 'user' => $user],
            'actions' => AuditLog::ACTIONS,
        ]);
    }
}
