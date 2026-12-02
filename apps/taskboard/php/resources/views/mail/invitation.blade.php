<x-mail::message>
# Join {{ $organization->name }}

{{ $inviter->name }} invited you to join **{{ $organization->name }}** on Taskboard as {{ $invitation->role->value }}.

<x-mail::button :url="$url">
View invitation
</x-mail::button>

This invitation expires on {{ $invitation->expires_at->toFormattedDayDateString() }}.

Thanks,<br>
{{ config('app.name') }}
</x-mail::message>
