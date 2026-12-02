<?php

namespace App\Mail;

use App\Models\Task;
use Illuminate\Bus\Queueable;
use Illuminate\Mail\Mailable;
use Illuminate\Mail\Mailables\Content;
use Illuminate\Mail\Mailables\Envelope;
use Illuminate\Queue\SerializesModels;

class DueReminderMail extends Mailable
{
    use Queueable, SerializesModels;

    public function __construct(public Task $task) {}

    public function envelope(): Envelope
    {
        return new Envelope(
            subject: "{$this->task->key} is due tomorrow",
        );
    }

    public function content(): Content
    {
        return new Content(
            markdown: 'mail.due-reminder',
            with: ['url' => route('tasks.show', $this->task)],
        );
    }
}
