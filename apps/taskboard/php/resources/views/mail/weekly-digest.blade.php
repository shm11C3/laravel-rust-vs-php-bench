<x-mail::message>
# Your week: {{ $total }}

Here is the time you logged from {{ $weekStart->toFormattedDayDateString() }} to {{ $weekEnd->toFormattedDayDateString() }}.

<x-mail::table>
| Project | Time |
|:--------|-----:|
@foreach ($projects as $project)
| {{ $project['key'] }} {{ $project['name'] }} | {{ \App\Support\TimeReport::format($project['minutes']) }} |
@endforeach
</x-mail::table>

Thanks,<br>
{{ config('app.name') }}
</x-mail::message>
