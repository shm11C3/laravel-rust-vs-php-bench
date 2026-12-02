<?php

namespace App\Http\Controllers;

use App\Events\CommentEdited;
use App\Events\CommentPosted;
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
        DB::transaction(function () use ($request, $task) {
            $comment = $task->comments()->create([
                'user_id' => $request->user()->id,
                'body' => $request->validated('body'),
            ]);

            $mentioned = $comment->syncMentions();
            $task->watchers()->syncWithoutDetaching([$request->user()->id]);

            CommentPosted::dispatch($comment, $mentioned);
        });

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
