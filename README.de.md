<p align="center"><img src="app/icons/icon.svg" width="112" alt=""></p>
<h1 align="center">Foldwing</h1>
<p align="center">Eine ruhige Mail-App für Windows, Mac und Linux.<br><a href="https://in4sser.github.io/Foldwing/?lang=de">Website</a> · <a href="README.md">English</a> · <a href="README.ar.md">العربية</a> · <a href="README.es.md">Español</a> · <a href="README.pt.md">Português</a> · <a href="README.fr.md">Français</a> · <a href="README.it.md">Italiano</a></p>

![Der Posteingang von Foldwing](docs/inbox.png)

Foldwing bringt alle deine Adressen in ein Fenster. Deine E-Mails gehen direkt von deinem Anbieter auf deinen Computer. Keine Werbung, kein Konto bei uns und kein Server von uns.

## Herunterladen

Die neueste Version findest du unter [Releases](https://github.com/iN4sser/Foldwing/releases/latest).

| System | Datei | Erster Start |
| --- | --- | --- |
| Windows 10 und 11 | `…-setup.exe` | Warnt Windows vor einer unbekannten App, wähle "Weitere Informationen" und dann "Trotzdem ausführen" |
| macOS 12 oder neuer | `….dmg` | Weigert sich macOS, öffne Systemeinstellungen, Datenschutz & Sicherheit, und wähle "Dennoch öffnen" |
| Linux | `….AppImage` / `….deb` | Mach das AppImage ausführbar. Das `.deb` braucht Ubuntu 24.04 oder neuer |

Die Warnungen erscheinen, weil die Dateien nicht mit einem bezahlten Zertifikat signiert sind.

## Was es kann

- **Alle deine E-Mails:** Gmail, Outlook, Microsoft 365, iCloud, Yahoo und jeder Server mit IMAP. Zusammen, oder getrennt in Profilen für Arbeit und Privates mit eigenen Zeiten für Benachrichtigungen.
- **Menschen zuerst:** Der Posteingang stellt echte Menschen nach vorn. Newsletter, Belege und Hinweise haben eigene Tabs.
- **Nichts vergessen:** Stelle eine E-Mail zurück, oder lass dich erinnern, wenn niemand auf deine geantwortet hat.
- **In Ruhe schreiben:** Hol eine gesendete E-Mail zurück, sende sie später, und behalte Vorlagen und eine Signatur für jede Adresse.
- **Dateien an einem Ort:** jeder Anhang, den du je bekommen hast, mit Suche.
- **Übersetzen:** Lies eine E-Mail in jeder der sieben Sprachen. Sie wird auf deinem Computer übersetzt und nirgendwohin gesendet; jede Sprache wird einmal heruntergeladen.
- **Privatsphäre:** Tracker werden entfernt, Bilder warten auf dein Ja, und auf Links, die ein falsches Ziel vortäuschen, wirst du hingewiesen.
- **Microsoft 365:** geteilte Postfächer, das Adressbuch der Firma und automatische Antworten.
- **Sieben Sprachen:** Deutsch, Englisch, Arabisch (von rechts nach links), Spanisch, Portugiesisch, Französisch und Italienisch.

![Foldwing auf Arabisch und dunkel](docs/arabic.png)

## Auch in deinem Browser

**Foldwing – E-Mail-Hinweise für Gmail & Outlook** ist eine Erweiterung für Chrome, Edge und Firefox. Sie funktioniert allein, ohne die App.

- **Hinweise** mit Absender, Betreff und den ersten Zeilen, und mit zwei Knöpfen, die du auswählst. Einmalcodes werden gefunden und mit einem Klick kopiert.
- **Ein kleines Fenster** zum Lesen, Suchen, Antworten und Sortieren der E-Mails mehrerer Konten von Gmail und Outlook.
- **Ruhe** in der Nacht, in Besprechungen oder im Vollbild, außer bei den Menschen, die du auswählst.
- **Privat:** Deine E-Mails gehen nur zwischen deinem Browser und deinem Mail-Dienst hin und her. Lies die [Datenschutzerklärung](https://in4sser.github.io/Foldwing/privacy.html?lang=de).

Sie ist kostenlos. **[Füge sie aus dem Chrome Web Store hinzu](https://chromewebstore.google.com/detail/mboodmndcbakhdjokfpgcfckabcadajb)**. Bald kommt sie auch zu den Firefox-Add-ons. Ihr Code gehört nicht zu diesem Repository.

![Das kleine Fenster der Erweiterung](docs/extension.png)

## Gut zu wissen

- iCloud und Yahoo verlangen ein App-Passwort, und Foldwing öffnet dir die richtige Seite. Bei Gmail meldest du dich auf Googles eigener Seite an. Bis Google Foldwing geprüft hat, erscheint dort eine Warnung, und nur 100 Personen können sich anmelden; ein App-Passwort geht bei Gmail auch.
- Bei Microsoft 365 muss die IT deiner Firma [Foldwing vielleicht erst erlauben](docs/sign-in.md).
- Geplante E-Mails und Erinnerungen brauchen ein laufendes Foldwing. Es kann bei der Uhr bleiben, wenn das Fenster zu ist.
- Zurückgestellte E-Mails und Entwürfe bleiben auf diesem Computer. Gelesene, angeheftete, verschobene und gelöschte E-Mails folgen dir überallhin.
- Ältere Exchange-Server von Firmen gehen nur, wenn sie IMAP anbieten.

## Wo deine Passwörter sind

Nur im sicheren Speicher deines eigenen Systems: in der Windows-Anmeldeinformationsverwaltung, im Schlüsselbund von macOS oder im Secret Service unter Linux. Sie werden nie in Dateien oder Protokolle von Foldwing geschrieben. Die Passwörter von Google und Microsoft erreichen Foldwing gar nicht, weil du dich auf deren eigenen Seiten anmeldest.

Deine E-Mails liegen auf deinem Computer in einer normalen Datenbank. Wenn andere ihn benutzen können, schalte die Verschlüsselung der Festplatte ein.

## Updates

Foldwing sucht ein paar Mal am Tag nach einer neuen [Version](https://github.com/iN4sser/Foldwing/releases), lädt sie herunter und prüft sie mit dem SHA-256, den GitHub für die Datei veröffentlicht. Sie startet beim nächsten Start, oder sofort mit einem Knopf. Das `.deb` zeigt dir stattdessen die Download-Seite. Abschalten kannst du das unter Einstellungen, Über.

## Lizenz

[MIT](LICENSE). Siehe auch die [Arbeit anderer](THIRD_PARTY.md). Wie du es selbst baust, steht auf der [englischen Seite](README.md#build-it-yourself).
