<?php

namespace App\Enums;

enum WebhookEvent: string
{
    case TaskCreated = 'task.created';
    case TaskUpdated = 'task.updated';
    case TaskMoved = 'task.moved';
    case TaskAssigned = 'task.assigned';
    case TaskCompleted = 'task.completed';
    case CommentPosted = 'comment.posted';
    case AttachmentUploaded = 'attachment.uploaded';
    case MemberJoined = 'member.joined';
}
