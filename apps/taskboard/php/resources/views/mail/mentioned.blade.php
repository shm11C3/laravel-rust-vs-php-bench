<x-mail::message>
# {{ $task->key }}: {{ $task->title }}

{{ $author->name }} mentioned you in a comment:

<x-mail::panel>
{{ $comment->excerpt() }}
</x-mail::panel>

<x-mail::button :url="$url">
View comment
</x-mail::button>

Thanks,<br>
{{ config('app.name') }}
</x-mail::message>
