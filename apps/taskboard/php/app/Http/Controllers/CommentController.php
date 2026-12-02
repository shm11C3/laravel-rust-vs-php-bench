<?php

namespace App\Http\Controllers;

use App\Events\CommentEdited;
use App\Http\Requests\StoreCommentRequest;
use App\Http\Requests\UpdateCommentRequest;
use App\Models\Comment;
use App\Models\Task;
use Illuminate\Http\RedirectResponse;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Gate;

class CommentController extends Controller
{
    public function store(StoreCommentRequest $request, Task $task): RedirectResponse
    {
        $task->postComment($request->user(), $request->validated('body'));

        return redirect()->route('tasks.show', $task)->with('success', 'Comment posted.');
    }

    public function update(UpdateCommentRequest $request, Comment $comment): RedirectResponse
    {
        DB::transaction(function () use ($request, $comment) {
            $comment->update([
                'body' => $request->validated('body'),
                'edited_at' => now(),
            ]);

            CommentEdited::dispatch($comment, $comment->syncMentions());
        });

        return redirect()->route('tasks.show', $comment->task_id)->with('success', 'Comment updated.');
    }

    public function destroy(Comment $comment): RedirectResponse
    {
        Gate::authorize('delete', $comment);

        $comment->delete();

        return redirect()->route('tasks.show', $comment->task_id)->with('success', 'Comment deleted.');
    }
}
