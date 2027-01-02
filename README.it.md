<p align="center"><img src="app/icons/icon.svg" width="112" alt=""></p>
<h1 align="center">Foldwing</h1>
<p align="center">Un'app di posta tranquilla per Windows, Mac e Linux.<br><a href="https://in4sser.github.io/Foldwing/?lang=it">Sito web</a> · <a href="README.md">English</a> · <a href="README.ar.md">العربية</a> · <a href="README.es.md">Español</a> · <a href="README.pt.md">Português</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a></p>

![La posta in arrivo di Foldwing](docs/inbox.png)

Foldwing riunisce tutti i tuoi indirizzi in una sola finestra. Le tue email vanno direttamente dal tuo provider al tuo computer. Niente pubblicità, nessun account con noi e nessun server nostro.

## Scarica

La versione più recente si trova in [Releases](https://github.com/iN4sser/Foldwing/releases/latest).

| Sistema | File | Primo avvio |
| --- | --- | --- |
| Windows 10 e 11 | `…-setup.exe` | Se Windows segnala un'app sconosciuta, scegli "Ulteriori informazioni" e poi "Esegui comunque" |
| macOS 12 o successivo | `….dmg` | Se macOS si rifiuta, apri Impostazioni di Sistema, Privacy e sicurezza, e scegli "Apri comunque" |
| Linux | `….AppImage` / `….deb` | Rendi eseguibile l'AppImage. Il `.deb` richiede Ubuntu 24.04 o successivo |

Gli avvisi compaiono perché i file non sono firmati con un certificato a pagamento.

## Cosa fa

- **Tutta la tua posta:** Gmail, Outlook, Microsoft 365, iCloud, Yahoo e qualsiasi server con IMAP. Insieme, oppure divisa in profili di lavoro e personali con i propri orari di notifica.
- **Prima le persone:** la posta in arrivo mette davanti le persone vere. Newsletter, ricevute e avvisi hanno le proprie schede.
- **Niente dimenticato:** posticipa un'email, o ricevi un promemoria quando nessuno ha risposto alla tua.
- **Scrivere con calma:** annulla un invio, invia più tardi e conserva modelli e una firma per ogni indirizzo.
- **I file in un solo posto:** tutti gli allegati che hai ricevuto, con la ricerca.
- **Traduci:** leggi un'email in una qualsiasi delle sette lingue. Viene tradotta sul tuo computer e non viene inviata da nessuna parte; ogni lingua si scarica una volta sola.
- **Privacy:** i tracker vengono rimossi, le immagini aspettano il tuo consenso e i link che fingono di portare altrove vengono segnalati.
- **Microsoft 365:** caselle condivise, la rubrica dell'azienda e risposte automatiche.
- **Sette lingue:** italiano, inglese, arabo (da destra a sinistra), spagnolo, portoghese, francese e tedesco.

![Foldwing in arabo e scuro](docs/arabic.png)

## Anche nel tuo browser

**Foldwing – Avvisi email per Gmail e Outlook** è un'estensione per Chrome, Edge e Firefox. Funziona da sola, senza l'app.

- **Avvisi** con il mittente, l'oggetto e le prime righe, e due pulsanti scelti da te. I codici monouso vengono trovati e copiati con un clic.
- **Una piccola finestra** per leggere, cercare, rispondere e ordinare le email di più account Gmail e Outlook.
- **Silenzio** di notte, nelle riunioni o a schermo intero, tranne per le persone che scegli.
- **Privata:** le tue email viaggiano solo tra il tuo browser e il tuo servizio di posta. Leggi l'[informativa sulla privacy](https://in4sser.github.io/Foldwing/privacy.html?lang=it).

È gratuita. **[Aggiungila dal Chrome Web Store](https://chromewebstore.google.com/detail/mboodmndcbakhdjokfpgcfckabcadajb)**. Arriverà presto tra i componenti aggiuntivi di Firefox. Il suo codice non fa parte di questo repository.

![La piccola finestra dell'estensione](docs/extension.png)

## Buono a sapersi

- iCloud e Yahoo chiedono una password per le app, e Foldwing ti apre la pagina giusta. Per Gmail accedi sulla pagina di Google. Finché Google non avrà verificato Foldwing, lì compare un avviso e possono accedere solo 100 persone; per Gmail va bene anche una password per le app.
- Con Microsoft 365, l'amministratore della tua azienda potrebbe dover prima [consentire Foldwing](docs/sign-in.md).
- Gli invii programmati e i promemoria richiedono che Foldwing sia aperto. Può restare vicino all'orologio a finestra chiusa.
- Le email posticipate e le bozze restano su questo computer. Quelle lette, fissate, spostate ed eliminate ti seguono ovunque.
- I vecchi server Exchange aziendali funzionano solo se offrono IMAP.

## Dove sono le tue password

Solo nell'archivio sicuro del tuo sistema: Gestione credenziali di Windows, il Portachiavi di macOS o Secret Service su Linux. Non vengono mai scritte nei file o nei registri di Foldwing. Le password di Google e Microsoft non arrivano nemmeno a Foldwing, perché accedi sulle loro pagine.

Le tue email sono conservate sul tuo computer in un normale database. Se altri possono usarlo, attiva la crittografia del disco.

## Aggiornamenti

Foldwing cerca una nuova [versione](https://github.com/iN4sser/Foldwing/releases) alcune volte al giorno, la scarica e la verifica con lo SHA-256 che GitHub pubblica per il file. Parte al prossimo avvio, o subito con un pulsante. Il `.deb` ti mostra invece la pagina di download. Puoi disattivarlo in Impostazioni, Informazioni.

## Licenza

[MIT](LICENSE). Vedi anche il [lavoro di terzi](THIRD_PARTY.md). Come compilarlo è spiegato nella [pagina in inglese](README.md#build-it-yourself).
