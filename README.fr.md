<p align="center"><img src="app/icons/icon.svg" width="112" alt=""></p>
<h1 align="center">Foldwing</h1>
<p align="center">Une application de messagerie paisible pour Windows, Mac et Linux.<br><a href="https://in4sser.github.io/Foldwing/?lang=fr">Site web</a> · <a href="README.md">English</a> · <a href="README.ar.md">العربية</a> · <a href="README.es.md">Español</a> · <a href="README.pt.md">Português</a> · <a href="README.de.md">Deutsch</a> · <a href="README.it.md">Italiano</a></p>

![La boîte de réception de Foldwing](docs/inbox.png)

Foldwing réunit toutes vos adresses dans une seule fenêtre. Vos e-mails vont directement de votre fournisseur à votre ordinateur. Pas de publicité, pas de compte chez nous et aucun serveur à nous.

## Télécharger

La version la plus récente se trouve dans les [Releases](https://github.com/iN4sser/Foldwing/releases/latest).

| Système | Fichier | Premier démarrage |
| --- | --- | --- |
| Windows 10 et 11 | `…-setup.exe` | Si Windows signale une application inconnue, choisissez « Informations complémentaires », puis « Exécuter quand même » |
| macOS 12 ou plus récent | `….dmg` | Si macOS refuse, ouvrez Réglages Système, Confidentialité et sécurité, puis choisissez « Ouvrir quand même » |
| Linux | `….AppImage` / `….deb` | Rendez l'AppImage exécutable. Le `.deb` demande Ubuntu 24.04 ou plus récent |

Ces avertissements apparaissent car les fichiers ne sont pas signés avec un certificat payant.

## Ce qu'il fait

- **Tous vos e-mails :** Gmail, Outlook, Microsoft 365, iCloud, Yahoo et tout serveur avec IMAP. Ensemble, ou séparés en profils professionnel et personnel avec leurs propres heures de notification.
- **Les personnes d'abord :** la boîte de réception met les vraies personnes en avant. Newsletters, reçus et avis ont leurs propres onglets.
- **Rien d'oublié :** reportez un e-mail, ou recevez un rappel quand personne n'a répondu au vôtre.
- **Écrire au calme :** annulez un envoi, envoyez plus tard, gardez des modèles et une signature pour chaque adresse.
- **Les fichiers au même endroit :** toutes les pièces jointes que vous avez reçues, avec la recherche.
- **Traduire :** lisez un e-mail dans l'une des sept langues. Il est traduit sur votre ordinateur et n'est envoyé nulle part ; chaque langue est téléchargée une seule fois.
- **Vie privée :** les traceurs sont retirés, les images attendent votre accord et les liens qui prétendent mener ailleurs sont signalés.
- **Microsoft 365 :** boîtes partagées, carnet d'adresses de l'entreprise et réponses automatiques.
- **Sept langues :** français, anglais, arabe (de droite à gauche), espagnol, portugais, allemand et italien.

![Foldwing en arabe et en sombre](docs/arabic.png)

## Aussi dans votre navigateur

**Foldwing – Alertes e-mail pour Gmail et Outlook** est une extension pour Chrome, Edge et Firefox. Elle fonctionne seule, sans l'application.

- **Des alertes** avec l'expéditeur, l'objet et les premières lignes, et deux boutons que vous choisissez. Les codes à usage unique sont trouvés et copiés en un clic.
- **Une petite fenêtre** pour lire, chercher, répondre et trier les e-mails de plusieurs comptes Gmail et Outlook.
- **Silencieuse** la nuit, en réunion ou en plein écran, sauf pour les personnes que vous choisissez.
- **Privée :** vos e-mails ne circulent qu'entre votre navigateur et votre service de messagerie. Lisez la [politique de confidentialité](https://in4sser.github.io/Foldwing/privacy.html?lang=fr).

Elle est gratuite. **[Ajoutez-la depuis le Chrome Web Store](https://chromewebstore.google.com/detail/mboodmndcbakhdjokfpgcfckabcadajb)**. Elle arrive bientôt dans les modules Firefox. Son code ne fait pas partie de ce dépôt.

![La petite fenêtre de l'extension](docs/extension.png)

## Bon à savoir

- iCloud et Yahoo demandent un mot de passe d'application, et Foldwing vous ouvre la bonne page. Pour Gmail, vous vous connectez sur la page de Google. Tant que Google n'a pas vérifié Foldwing, un avertissement s'y affiche et seules 100 personnes peuvent se connecter ; un mot de passe d'application fonctionne aussi pour Gmail.
- Avec Microsoft 365, l'administrateur de votre entreprise devra peut-être d'abord [autoriser Foldwing](docs/sign-in.md).
- Les envois programmés et les rappels ont besoin que Foldwing soit ouvert. Il peut rester près de l'horloge, fenêtre fermée.
- Les e-mails reportés et les brouillons restent sur cet ordinateur. Les e-mails lus, épinglés, déplacés et supprimés vous suivent partout.
- Les anciens serveurs Exchange d'entreprise ne fonctionnent que s'ils proposent IMAP.

## Où sont vos mots de passe

Uniquement dans le stockage sécurisé de votre propre système : le Gestionnaire d'identification de Windows, le Trousseau de macOS ou Secret Service sous Linux. Ils ne sont jamais écrits dans les fichiers ni les journaux de Foldwing. Les mots de passe Google et Microsoft ne parviennent même pas à Foldwing, car vous vous connectez sur leurs propres pages.

Vos e-mails sont gardés sur votre ordinateur dans une base de données ordinaire. Si d'autres personnes peuvent l'utiliser, activez le chiffrement du disque.

## Mises à jour

Foldwing cherche une nouvelle [version](https://github.com/iN4sser/Foldwing/releases) plusieurs fois par jour, la télécharge et la vérifie avec le SHA-256 que GitHub publie pour le fichier. Elle démarre au prochain lancement, ou tout de suite avec un bouton. Le `.deb` vous montre plutôt la page de téléchargement. Vous pouvez désactiver cela dans Réglages, À propos.

## Licence

[MIT](LICENSE). Voir aussi le [travail de tiers](THIRD_PARTY.md). La compilation est expliquée sur la [page en anglais](README.md#build-it-yourself).
