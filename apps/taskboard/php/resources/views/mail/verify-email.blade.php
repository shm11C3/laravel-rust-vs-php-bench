<x-mail::message>
# Verify your email address

Hi {{ $user->name }}, please confirm that **{{ $user->email }}** is your email address.

<x-mail::button :url="$url">
Verify email address
</x-mail::button>

This link expires in {{ \App\Mail\VerifyEmailMail::LIFETIME_MINUTES }} minutes.

Thanks,<br>
{{ config('app.name') }}
</x-mail::message>
