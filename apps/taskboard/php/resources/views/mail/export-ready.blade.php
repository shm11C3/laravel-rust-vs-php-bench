<x-mail::message>
# Your export is ready

The tasks of {{ $project->name }} are attached as **{{ $filename }}**.

Thanks,<br>
{{ config('app.name') }}
</x-mail::message>
