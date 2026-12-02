<?php

namespace App\Events;

use App\Models\Comment;
use Illuminate\Contracts\Events\ShouldDispatchAfterCommit;
use Illuminate\Foundation\Events\Dispatchable;
use Illuminate\Queue\SerializesModels;

class CommentEdited implements ShouldDispatchAfterCommit
{
    use Dispatchable, SerializesModels;

    /**
     * @param  list<int>  $newlyMentionedUserIds  people mentioned by the edit who weren't mentioned before
     */
    public function __construct(public Comment $comment, public array $newlyMentionedUserIds) {}
}
