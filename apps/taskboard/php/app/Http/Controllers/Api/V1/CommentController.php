<?php

namespace App\Http\Controllers\Api\V1;

use App\Http\Controllers\Controller;
use App\Http\Requests\StoreCommentRequest;
use App\Models\Task;
use Illuminate\Http\JsonResponse;

class CommentController extends Controller
{
    public function store(StoreCommentRequest $request, Task $task): JsonResponse
    {
        $comment = $task->postComment($request->user(), $request->validated('body'));

        return response()->json([
            'data' => [
                'id' => $comment->id,
                'body' => $comment->body,
                'user' => $request->user()->toRef(),
                'created_at' => $comment->created_at,
            ],
        ], 201);
    }
}
