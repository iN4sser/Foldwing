<p align="center"><img src="app/icons/icon.svg" width="112" alt=""></p>
<h1 align="center">Foldwing</h1>
<p align="center">A calm mail app for Windows, Mac and Linux.<br><a href="https://in4sser.github.io/Foldwing/">Website</a> · <a href="README.ar.md">العربية</a> · <a href="README.es.md">Español</a> · <a href="README.pt.md">Português</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.it.md">Italiano</a></p>

![The inbox of Foldwing](docs/inbox.png)

Foldwing brings all your addresses together in one window. Your emails go straight from your provider to your computer. There are no ads, no account with us and no server of ours.

## Download

Get the newest version from [Releases](https://github.com/iN4sser/Foldwing/releases/latest).

| System | File | First start |
| --- | --- | --- |
| Windows 10 and 11 | `…-setup.exe` | If Windows warns about an unknown app, choose "More info", then "Run anyway" |
| macOS 12 or newer | `….dmg` | If macOS refuses, open System Settings, Privacy & Security, and choose "Open Anyway" |
| Linux | `….AppImage` or `….deb` | Make the AppImage executable. The `.deb` needs Ubuntu 24.04 or newer |

The warnings appear because the files are not signed with a paid certificate.

## What it does

- **All your mail:** Gmail, Outlook, Microsoft 365, iCloud, Yahoo and any server with IMAP. Together, or apart in work and personal profiles with their own notification hours.
- **People first:** the inbox puts real people in front. Newsletters, receipts and notices have their own tabs.
- **Nothing forgotten:** snooze an email, or be reminded when nobody has answered yours.
- **Calm writing:** take a sent email back, send it later, keep templates and a signature for each address.
- **Files in one place:** every attachment you ever got, with search.
- **Translate:** read an email in any of the seven languages. It is translated on your computer and sent nowhere; each language is downloaded once.
- **Privacy:** trackers are removed, pictures wait for your yes, and links that pretend to lead elsewhere are pointed out.
- **Microsoft 365:** shared mailboxes, the company address book and automatic replies.
- **Seven languages:** English, Arabic (right to left), Spanish, Portuguese, French, German and Italian.

![Foldwing in Arabic and dark](docs/arabic.png)

## In your browser too

**Foldwing – Email Alerts for Gmail & Outlook** is an extension for Chrome, Edge and Firefox. It works on its own, without the app.

- **Alerts** with the sender, the subject and the first lines, and two buttons you choose. One-time codes are found and copied with one click.
- **A small window** to read, search, answer and sort the email of several Gmail and Outlook accounts.
- **Quiet** at night, in meetings or in full screen, except for the people you choose.
- **Private:** your email travels only between your browser and your mail service. See the [privacy policy](https://in4sser.github.io/Foldwing/privacy.html).

It is free. **[Add it from the Chrome Web Store](https://chromewebstore.google.com/detail/mboodmndcbakhdjokfpgcfckabcadajb)**. It is coming soon to Firefox Add-ons. Its code is not part of this repository.

![The small window of the extension](docs/extension.png)

## Good to know

- iCloud and Yahoo ask for an app password, and Foldwing opens the right page for you. Gmail signs you in on Google's own page. Until Google has checked Foldwing, a warning appears there and only 100 people can sign in; an app password works for Gmail too.
- With Microsoft 365, your company's administrator may have to [allow Foldwing](docs/sign-in.md) first.
- Emails to be sent later, and reminders, need Foldwing to be open. It can stay beside the clock while its window is closed.
- Snoozed emails and drafts stay on this computer. Read, pinned, moved and deleted emails follow you everywhere.
- Older company Exchange servers work only if they offer IMAP.

## Where your passwords are

Only in the safe storage of your own system: Windows Credential Manager, the macOS Keychain, or the Secret Service on Linux. They are never written to Foldwing's files or logs. Google's and Microsoft's passwords never reach Foldwing at all, because you sign in on their own pages.

Your emails are kept on your computer in a normal database. If others can use your computer, turn on its disk encryption.

## Updates

Foldwing looks for a new [release](https://github.com/iN4sser/Foldwing/releases) a few times a day, downloads it and checks it against the SHA-256 that GitHub publishes for the file. It starts with the next start, or at once with a button. The `.deb` shows you the download page instead. You can turn this off in Settings, About.

This project has no signing key, so there is none that could be lost or stolen. It means that updates are as safe as this repository's GitHub account.

## Build it yourself

You need [Rust](https://rustup.rs), and on Linux the packages in [`.github/linux-packages.sh`](.github/linux-packages.sh).

```sh
rustup target add wasm32-unknown-unknown
cargo install trunk tauri-cli --locked
cd app && cargo tauri build
```

| Folder | What is inside |
| --- | --- |
| `crates/engine` | Accounts, sync, storage, search and sending |
| `crates/shared` | What the engine and the interface tell each other, and every text in seven languages |
| `ui` | The interface (Leptos, WebAssembly) |
| `app` | The window, notifications, files and updates (Tauri) |

`cargo test` tries the engine against a real mail server if Dovecot is installed. `cargo run -p foldwing-engine --example preview` shows the interface in a browser with made-up emails.

Never commit a password, a client secret or a signing key. Your own build works without any of them, and Gmail then takes an app password. Only the release build adds [Google's client secret](docs/sign-in.md), from the settings of this repository.

## License

[MIT](LICENSE). See also [third-party work](THIRD_PARTY.md).
