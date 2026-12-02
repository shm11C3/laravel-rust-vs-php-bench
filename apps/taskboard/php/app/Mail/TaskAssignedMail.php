<?php

namespace App\Mail;

use App\Models\Task;
use App\Models\User;
use Illuminate\Bus\Queueable;
use Illuminate\Mail\Mailable;
use Illuminate\Mail\Mailables\Content;
use Illuminate\Mail\Mailables\Envelope;
use Illuminate\Queue\SerializesModels;

class TaskAssignedMail extends Mailable
{
    use Queueable, SerializesModels;

    public function __construct(public Task $task, public User $actor) {}

    public function envelope(): Envelope
    {
        return new Envelope(
            subject: "{$this->actor->name} assigned you to {$this->task->key}",
        );
    }

    public function content(): Content
    {
        return new Content(
            markdown: 'mail.task-assigned',
            with: ['url' => route('tasks.show', $this->task)],
        );
    }
}
