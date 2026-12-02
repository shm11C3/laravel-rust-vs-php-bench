<x-mail::message>
# {{ $task->key }} is due tomorrow

**{{ $task->title }}** is due on {{ $task->due_on->toFormattedDayDateString() }}.

<x-mail::button :url="$url">
View task
</x-mail::button>

Thanks,<br>
{{ config('app.name') }}
</x-mail::message>
