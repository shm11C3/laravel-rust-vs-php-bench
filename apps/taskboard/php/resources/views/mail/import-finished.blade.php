<x-mail::message>
# Your import finished

{{ trans_choice('{0} No tasks were|{1} 1 task was|[2,*] :count tasks were', $created, ['count' => $created]) }} added to {{ $project->name }}.

@if ($problems !== [])
These rows were skipped:

<x-mail::table>
| Line | Problem |
|:-----|:--------|
@foreach ($problems as $problem)
| {{ $problem['line'] }} | {{ $problem['message'] }} |
@endforeach
</x-mail::table>
@endif

<x-mail::button :url="$url">
View tasks
</x-mail::button>

Thanks,<br>
{{ config('app.name') }}
</x-mail::message>
