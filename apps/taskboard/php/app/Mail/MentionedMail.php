<?php

namespace App\Mail;

use App\Models\Comment;
use Illuminate\Bus\Queueable;
use Illuminate\Mail\Mailable;
use Illuminate\Mail\Mailables\Content;
use Illuminate\Mail\Mailables\Envelope;
use Illuminate\Queue\SerializesModels;

class MentionedMail extends Mailable
{
    use Queueable, SerializesModels;

    public function __construct(public Comment $comment) {}

    public function envelope(): Envelope
    {
        return new Envelope(
            subject: "{$this->comment->author->name} mentioned you on {$this->comment->task->key}",
        );
    }

    public function content(): Content
    {
        return new Content(
            markdown: 'mail.mentioned',
            with: [
                'task' => $this->comment->task,
                'author' => $this->comment->author,
                'url' => route('tasks.show', $this->comment->task_id),
            ],
        );
    }
}
