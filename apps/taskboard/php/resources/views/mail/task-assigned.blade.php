<x-mail::message>
# {{ $task->key }}: {{ $task->title }}

{{ $actor->name }} assigned this task to you.

<x-mail::button :url="$url">
View task
</x-mail::button>

Thanks,<br>
{{ config('app.name') }}
</x-mail::message>
