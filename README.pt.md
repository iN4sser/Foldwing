<p align="center"><img src="app/icons/icon.svg" width="112" alt=""></p>
<h1 align="center">Foldwing</h1>
<p align="center">Um app de e-mail tranquilo para Windows, Mac e Linux.<br><a href="https://in4sser.github.io/Foldwing/?lang=pt">Site</a> · <a href="README.md">English</a> · <a href="README.ar.md">العربية</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.it.md">Italiano</a></p>

![A caixa de entrada do Foldwing](docs/inbox.png)

O Foldwing reúne todos os seus endereços em uma só janela. Seus e-mails vão direto do seu provedor para o seu computador. Sem anúncios, sem conta conosco e sem servidor nosso.

## Baixar

A versão mais recente está em [Releases](https://github.com/iN4sser/Foldwing/releases/latest).

| Sistema | Arquivo | Primeira abertura |
| --- | --- | --- |
| Windows 10 e 11 | `…-setup.exe` | Se o Windows avisar sobre um app desconhecido, escolha "Mais informações" e depois "Executar assim mesmo" |
| macOS 12 ou mais recente | `….dmg` | Se o macOS recusar, abra Ajustes do Sistema, Privacidade e Segurança, e escolha "Abrir Mesmo Assim" |
| Linux | `….AppImage` / `….deb` | Torne o AppImage executável. O `.deb` precisa do Ubuntu 24.04 ou mais recente |

Os avisos aparecem porque os arquivos não são assinados com um certificado pago.

## O que ele faz

- **Todo o seu e-mail:** Gmail, Outlook, Microsoft 365, iCloud, Yahoo e qualquer servidor com IMAP. Tudo junto, ou separado em perfis de trabalho e pessoal com seus próprios horários de notificação.
- **Primeiro as pessoas:** a caixa de entrada põe as pessoas reais na frente. Newsletters, recibos e avisos têm as próprias abas.
- **Nada esquecido:** adie um e-mail, ou receba um lembrete quando ninguém responder ao seu.
- **Escrever com calma:** desfaça um envio, envie mais tarde e guarde modelos e uma assinatura para cada endereço.
- **Arquivos em um só lugar:** todos os anexos que você já recebeu, com busca.
- **Traduzir:** leia um e-mail em qualquer um dos sete idiomas. Ele é traduzido no seu computador e não é enviado a lugar nenhum; cada idioma é baixado uma única vez.
- **Privacidade:** os rastreadores são removidos, as imagens esperam a sua permissão e os links que fingem levar a outro lugar são apontados.
- **Microsoft 365:** caixas de correio compartilhadas, a lista de endereços da empresa e respostas automáticas.
- **Sete idiomas:** português, inglês, árabe (da direita para a esquerda), espanhol, francês, alemão e italiano.

![O Foldwing em árabe e escuro](docs/arabic.png)

## Também no seu navegador

**Foldwing – Alertas de e-mail para Gmail e Outlook** é uma extensão para Chrome, Edge e Firefox. Funciona sozinha, sem o app.

- **Alertas** com o remetente, o assunto e as primeiras linhas, e dois botões que você escolhe. Os códigos de uso único são encontrados e copiados com um clique.
- **Uma janela pequena** para ler, buscar, responder e organizar o e-mail de várias contas do Gmail e do Outlook.
- **Silêncio** à noite, em reuniões ou em tela cheia, exceto para as pessoas que você escolher.
- **Privada:** seu e-mail viaja apenas entre o seu navegador e o seu serviço de e-mail. Leia a [política de privacidade](https://in4sser.github.io/Foldwing/privacy.html?lang=pt).

É grátis. **[Adicione pela Chrome Web Store](https://chromewebstore.google.com/detail/mboodmndcbakhdjokfpgcfckabcadajb)**. Chega em breve aos complementos do Firefox. O código dela não faz parte deste repositório.

![A janela pequena da extensão](docs/extension.png)

## Bom saber

- iCloud e Yahoo pedem uma senha de app, e o Foldwing abre a página certa para você. No Gmail, você entra na própria página do Google. Até o Google verificar o Foldwing, aparece um aviso ali e só 100 pessoas podem entrar; uma senha de app também funciona no Gmail.
- Com o Microsoft 365, talvez o administrador da sua empresa precise [permitir o Foldwing](docs/sign-in.md) antes.
- Envios agendados e lembretes precisam do Foldwing aberto. Ele pode ficar perto do relógio com a janela fechada.
- E-mails adiados e rascunhos ficam neste computador. Os lidos, fixados, movidos e excluídos acompanham você em todo lugar.
- Servidores Exchange antigos de empresas só funcionam se oferecerem IMAP.

## Onde ficam suas senhas

Só no armazenamento seguro do seu próprio sistema: o Gerenciador de Credenciais do Windows, as Chaves do macOS ou o Secret Service no Linux. Elas nunca são gravadas nos arquivos nem nos registros do Foldwing. As senhas do Google e da Microsoft nem chegam ao Foldwing, porque você entra nas páginas deles.

Seus e-mails ficam no seu computador em um banco de dados comum. Se outras pessoas puderem usá-lo, ative a criptografia do disco.

## Atualizações

O Foldwing procura uma nova [versão](https://github.com/iN4sser/Foldwing/releases) algumas vezes por dia, baixa e confere com o SHA-256 que o GitHub publica para o arquivo. Ela começa na próxima abertura, ou na hora com um botão. O `.deb` mostra a página de download. Você pode desativar isso em Configurações, Sobre.

## Licença

[MIT](LICENSE). Veja também o [trabalho de terceiros](THIRD_PARTY.md). Como compilar está na [página em inglês](README.md#build-it-yourself).
