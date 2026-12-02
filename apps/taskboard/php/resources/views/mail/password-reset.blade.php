<x-mail::message>
# Reset your password

Hi {{ $user->name }}, we received a request to reset the password for your account.

<x-mail::button :url="$url">
Reset password
</x-mail::button>

This link expires in {{ $minutes }} minutes. If you didn't ask for a reset, you can ignore this email.

Thanks,<br>
{{ config('app.name') }}
</x-mail::message>
