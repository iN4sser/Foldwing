# Google and Microsoft sign-in

Foldwing signs people in on Google's and Microsoft's own pages, in their browser. For that, the app has to be registered once with each of them. Registering gives a **client ID**. It is a public name, visible in the address of every sign-in page, and not a secret.

Foldwing uses the kind of registration made for desktop apps, with a one-time proof for every sign-in (PKCE). **It has no client secret, and none may ever be put into this repository.** If a page offers you one, leave it there.

An IT team can use its own registration without changing the app: Settings, Accounts, "Your company's own sign-in registration".

## Microsoft (Outlook.com and Microsoft 365)

1. Open [Microsoft Entra](https://entra.microsoft.com), App registrations, New registration.
2. Choose "Accounts in any organizational directory and personal Microsoft accounts".
3. Under Redirect URI choose "Public client/native" and enter `http://localhost`.
4. Under API permissions add these delegated permissions of Microsoft Graph: `offline_access`, `User.Read`, `User.ReadBasic.All`, `Mail.ReadWrite`, `Mail.Send`, `Mail.ReadWrite.Shared`, `Mail.Send.Shared`, `MailboxSettings.ReadWrite`.
5. Copy the "Application (client) ID" into `MICROSOFT` in `crates/engine/src/signin.rs`.

Foldwing is registered since January 2027 and its ID is in the app, so these steps are only for a registration of your own. Microsoft has not verified its publisher, so work and school accounts usually need their administrator's approval.

Many companies let only an administrator allow a new app. Their people then see Microsoft's own page about it, and the administrator can allow Foldwing for everyone.

## Google (Gmail and Google Workspace)

1. Open [Google Cloud](https://console.cloud.google.com), create a project and turn on the Gmail API.
2. Fill in the consent screen with the scope `https://mail.google.com/`.
3. Create an OAuth client of the type "Desktop app".
4. Copy the client ID into `GOOGLE` in `crates/engine/src/signin.rs`.

Google checks apps that read a whole mailbox. Until it has checked Foldwing, a warning appears and only 100 people can sign in. Without a registration, Gmail works with an [app password](https://myaccount.google.com/apppasswords).
