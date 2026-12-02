<?php

namespace App\Enums;

enum ActivityKind: string
{
    case TaskCreated = 'task_created';
    case TaskUpdated = 'task_updated';
    case TaskMoved = 'task_moved';
    case TaskAssigned = 'task_assigned';
    case TaskCompleted = 'task_completed';
    case TaskReopened = 'task_reopened';
    case CommentPosted = 'comment_posted';
    case AttachmentUploaded = 'attachment_uploaded';
    case MemberJoined = 'member_joined';
}
