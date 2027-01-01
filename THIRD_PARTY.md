# Third-party work

Foldwing is MIT licensed. It stands on the work below. Every other Rust library is listed with its exact version in `Cargo.lock`.

| Work | Used for | License |
| --- | --- | --- |
| [Tauri](https://tauri.app) | Desktop window and installers | MIT or Apache-2.0 |
| [Leptos](https://leptos.dev) | Interface | MIT |
| [async-imap](https://github.com/chatmail/async-imap), [lettre](https://lettre.rs), [mail-parser and mail-builder](https://github.com/stalwartlabs) | Receiving, sending, reading and writing emails | MIT or Apache-2.0 |
| [rustls](https://github.com/rustls/rustls) | Protected connections | MIT, Apache-2.0 or ISC |
| [SQLite](https://sqlite.org) through [rusqlite](https://github.com/rusqlite/rusqlite) | Storage and search | Public domain, MIT |
| [ammonia](https://github.com/rust-ammonia/ammonia) | Cleaning emails before they are shown | MIT or Apache-2.0 |
| [keyring](https://github.com/open-source-cooperative/keyring-rs) | The system's safe storage | MIT or Apache-2.0 |
| [Readex Pro](https://github.com/ThomasJockin/readexpro) | Font, with its license in `ui/fonts/OFL.txt` | OFL-1.1 |

To find the servers of an address, Foldwing asks the address's own domain and the public [Thunderbird list](https://github.com/thunderbird/autoconfig). Only the part after the @ is sent.

Gmail, Outlook, Microsoft 365, iCloud and Yahoo are trademarks of their owners. Foldwing is not connected with them.
