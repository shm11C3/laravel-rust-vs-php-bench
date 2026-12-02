<?php

use App\Http\Controllers\ActivityController;
use App\Http\Controllers\ApiTokenController;
use App\Http\Controllers\AttachmentController;
use App\Http\Controllers\AuditLogController;
use App\Http\Controllers\Auth\AuthenticatedSessionController;
use App\Http\Controllers\Auth\EmailVerificationNotificationController;
use App\Http\Controllers\Auth\NewPasswordController;
use App\Http\Controllers\Auth\PasswordResetLinkController;
use App\Http\Controllers\Auth\RegisteredUserController;
use App\Http\Controllers\Auth\VerifyEmailController;
use App\Http\Controllers\AutomationRuleController;
use App\Http\Controllers\ChecklistItemController;
use App\Http\Controllers\ColumnController;
use App\Http\Controllers\ColumnPositionController;
use App\Http\Controllers\CommentController;
use App\Http\Controllers\CustomFieldController;
use App\Http\Controllers\CycleTimeReportController;
use App\Http\Controllers\DashboardController;
use App\Http\Controllers\ExportController;
use App\Http\Controllers\ImportController;
use App\Http\Controllers\InvitationAcceptanceController;
use App\Http\Controllers\InvitationController;
use App\Http\Controllers\LabelController;
use App\Http\Controllers\MembershipController;
use App\Http\Controllers\MilestoneClosureController;
use App\Http\Controllers\MilestoneController;
use App\Http\Controllers\NotificationController;
use App\Http\Controllers\NotificationReadController;
use App\Http\Controllers\OrganizationController;
use App\Http\Controllers\ProfileController;
use App\Http\Controllers\ProfilePasswordController;
use App\Http\Controllers\ProjectArchiveController;
use App\Http\Controllers\ProjectController;
use App\Http\Controllers\ProjectMemberController;
use App\Http\Controllers\SavedFilterController;
use App\Http\Controllers\SearchController;
use App\Http\Controllers\SubtaskController;
use App\Http\Controllers\TaskAssignmentController;
use App\Http\Controllers\TaskCompletionController;
use App\Http\Controllers\TaskController;
use App\Http\Controllers\TaskCustomFieldController;
use App\Http\Controllers\TaskDependencyController;
use App\Http\Controllers\TaskLabelController;
use App\Http\Controllers\TaskMoveController;
use App\Http\Controllers\TaskTemplateController;
use App\Http\Controllers\TaskWatcherController;
use App\Http\Controllers\TemplateTaskController;
use App\Http\Controllers\TimeEntryController;
use App\Http\Controllers\TimeReportController;
use App\Http\Controllers\WebhookController;
use App\Http\Controllers\WorkloadReportController;
use Illuminate\Support\Facades\Route;

Route::redirect('/', '/dashboard');

Route::middleware('guest')->group(function () {
    Route::get('login', [AuthenticatedSessionController::class, 'create'])->name('login');
    Route::post('login', [AuthenticatedSessionController::class, 'store']);
    Route::get('register', [RegisteredUserController::class, 'create'])->name('register');
    Route::post('register', [RegisteredUserController::class, 'store']);
    Route::get('forgot-password', [PasswordResetLinkController::class, 'create'])->name('password.request');
    Route::post('forgot-password', [PasswordResetLinkController::class, 'store'])->name('password.email');
    Route::get('reset-password/{token}', [NewPasswordController::class, 'create'])->name('password.reset');
    Route::post('reset-password', [NewPasswordController::class, 'store'])->name('password.store');
});

Route::middleware('auth')->group(function () {
    Route::post('logout', [AuthenticatedSessionController::class, 'destroy'])->name('logout');

    Route::get('dashboard', DashboardController::class)->name('dashboard');

    Route::get('profile', [ProfileController::class, 'edit'])->name('profile.edit');
    Route::put('profile', [ProfileController::class, 'update'])->name('profile.update');
    Route::delete('profile', [ProfileController::class, 'destroy'])->name('profile.destroy');
    Route::put('profile/password', [ProfilePasswordController::class, 'update'])->name('profile.password.update');
    Route::post('email/verification-notification', [EmailVerificationNotificationController::class, 'store'])->name('verification.send');
    Route::get('email/verify/{id}/{hash}', VerifyEmailController::class)->middleware('signed')->name('verification.verify');

    Route::resource('organizations', OrganizationController::class);
    Route::resource('organizations.memberships', MembershipController::class)->shallow()->only(['index', 'update', 'destroy']);
    Route::resource('organizations.invitations', InvitationController::class)->shallow()->only(['index', 'store', 'destroy']);
    Route::get('invitations/{invitation:token}', [InvitationController::class, 'show'])->name('invitations.show');
    Route::post('invitation-acceptances', [InvitationAcceptanceController::class, 'store'])->name('invitation-acceptances.store');

    Route::resource('organizations.projects', ProjectController::class)->shallow();
    Route::post('projects/{project}/archive', [ProjectArchiveController::class, 'store'])->name('projects.archive.store');
    Route::delete('projects/{project}/archive', [ProjectArchiveController::class, 'destroy'])->name('projects.archive.destroy');
    Route::resource('projects.members', ProjectMemberController::class)->only(['index', 'store']);
    Route::delete('project-members/{project_member}', [ProjectMemberController::class, 'destroy'])->name('project-members.destroy');

    Route::resource('projects.columns', ColumnController::class)->shallow()->only(['store', 'update', 'destroy']);
    Route::put('columns/{column}/position', [ColumnPositionController::class, 'update'])->name('columns.position.update');
    Route::resource('projects.labels', LabelController::class)->shallow()->only(['index', 'store', 'update', 'destroy']);

    Route::resource('projects.tasks', TaskController::class)->shallow();
    Route::post('tasks/{task}/move', [TaskMoveController::class, 'store'])->name('tasks.move.store');
    Route::put('tasks/{task}/assignment', [TaskAssignmentController::class, 'update'])->name('tasks.assignment.update');
    Route::post('tasks/{task}/completion', [TaskCompletionController::class, 'store'])->name('tasks.completion.store');
    Route::delete('tasks/{task}/completion', [TaskCompletionController::class, 'destroy'])->name('tasks.completion.destroy');
    Route::resource('tasks.subtasks', SubtaskController::class)->only(['store']);
    Route::resource('tasks.checklist-items', ChecklistItemController::class)->shallow()->only(['store', 'update', 'destroy']);
    Route::put('tasks/{task}/labels', [TaskLabelController::class, 'update'])->name('tasks.labels.update');

    Route::resource('tasks.comments', CommentController::class)->shallow()->only(['store', 'update', 'destroy']);
    Route::resource('tasks.attachments', AttachmentController::class)->shallow()->only(['store', 'show', 'destroy']);
    Route::resource('tasks.time-entries', TimeEntryController::class)->shallow()->only(['index', 'store', 'destroy']);
    Route::post('tasks/{task}/watcher', [TaskWatcherController::class, 'store'])->name('tasks.watcher.store');
    Route::delete('tasks/{task}/watcher', [TaskWatcherController::class, 'destroy'])->name('tasks.watcher.destroy');

    Route::get('notifications', [NotificationController::class, 'index'])->name('notifications.index');
    Route::post('notification-reads', [NotificationReadController::class, 'store'])->name('notification-reads.store');
    Route::delete('notification-reads/{notification}', [NotificationReadController::class, 'destroy'])->name('notification-reads.destroy');

    Route::get('projects/{project}/activities', [ActivityController::class, 'index'])->name('projects.activities.index');
    Route::resource('projects.saved-filters', SavedFilterController::class)->shallow()->only(['index', 'store', 'destroy']);
    Route::get('projects/{project}/time-report', [TimeReportController::class, 'show'])->name('projects.time-report.show');
    Route::post('projects/{project}/exports', [ExportController::class, 'store'])->name('projects.exports.store');

    Route::resource('organizations.automation-rules', AutomationRuleController::class)->shallow()->only(['index', 'store', 'update', 'destroy']);
    Route::resource('organizations.webhooks', WebhookController::class)->shallow()->only(['index', 'store', 'update', 'destroy']);

    Route::resource('projects.milestones', MilestoneController::class)->shallow()->only(['index', 'store', 'show', 'update', 'destroy']);
    Route::post('milestones/{milestone}/closure', [MilestoneClosureController::class, 'store'])->name('milestones.closure.store');
    Route::delete('milestones/{milestone}/closure', [MilestoneClosureController::class, 'destroy'])->name('milestones.closure.destroy');

    Route::post('tasks/{task}/dependencies', [TaskDependencyController::class, 'store'])->name('tasks.dependencies.store');
    Route::delete('task-dependencies/{task_dependency}', [TaskDependencyController::class, 'destroy'])->name('task-dependencies.destroy');

    Route::get('settings/tokens', [ApiTokenController::class, 'index'])->name('settings.tokens.index');
    Route::post('settings/tokens', [ApiTokenController::class, 'store'])->name('settings.tokens.store');
    Route::delete('settings/tokens/{token}', [ApiTokenController::class, 'destroy'])->name('settings.tokens.destroy');

    Route::post('projects/{project}/imports', [ImportController::class, 'store'])->name('projects.imports.store');

    Route::resource('projects.templates', TaskTemplateController::class)->shallow()->only(['index', 'store', 'update', 'destroy']);
    Route::post('templates/{template}/tasks', [TemplateTaskController::class, 'store'])->name('templates.tasks.store');

    Route::get('organizations/{organization}/search', [SearchController::class, 'index'])->name('organizations.search.index');

    Route::resource('projects.custom-fields', CustomFieldController::class)->shallow()->only(['index', 'store', 'update', 'destroy']);
    Route::put('tasks/{task}/custom-fields', [TaskCustomFieldController::class, 'update'])->name('tasks.custom-fields.update');

    Route::get('organizations/{organization}/audit-logs', [AuditLogController::class, 'index'])->name('organizations.audit-logs.index');

    Route::get('organizations/{organization}/reports/workload', [WorkloadReportController::class, 'show'])->name('organizations.reports.workload.show');
    Route::get('organizations/{organization}/reports/cycle-time', [CycleTimeReportController::class, 'show'])->name('organizations.reports.cycle-time.show');
});
