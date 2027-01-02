<p align="center"><img src="app/icons/icon.svg" width="112" alt=""></p>
<h1 align="center">Foldwing</h1>
<p align="center">Una app de correo tranquila para Windows, Mac y Linux.<br><a href="https://in4sser.github.io/Foldwing/?lang=es">Sitio web</a> · <a href="README.md">English</a> · <a href="README.ar.md">العربية</a> · <a href="README.pt.md">Português</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.it.md">Italiano</a></p>

![La bandeja de entrada de Foldwing](docs/inbox.png)

Foldwing reúne todas tus direcciones en una sola ventana. Tus correos van directamente de tu proveedor a tu ordenador. Sin anuncios, sin cuenta con nosotros y sin servidor nuestro.

## Descargar

La versión más reciente está en [Releases](https://github.com/iN4sser/Foldwing/releases/latest).

| Sistema | Archivo | Primer inicio |
| --- | --- | --- |
| Windows 10 y 11 | `…-setup.exe` | Si Windows avisa de una aplicación desconocida, elige "Más información" y luego "Ejecutar de todas formas" |
| macOS 12 o posterior | `….dmg` | Si macOS se niega, abre Ajustes del Sistema, Privacidad y seguridad, y elige "Abrir igualmente" |
| Linux | `….AppImage` / `….deb` | Haz ejecutable el AppImage. El `.deb` necesita Ubuntu 24.04 o posterior |

Los avisos aparecen porque los archivos no están firmados con un certificado de pago.

## Qué hace

- **Todo tu correo:** Gmail, Outlook, Microsoft 365, iCloud, Yahoo y cualquier servidor con IMAP. Todo junto, o separado en perfiles de trabajo y personal con sus propias horas de avisos.
- **Primero las personas:** la bandeja pone delante a las personas reales. Boletines, recibos y avisos tienen sus propias pestañas.
- **Nada se olvida:** pospón un correo, o recibe un aviso cuando nadie haya respondido al tuyo.
- **Escribir con calma:** deshaz un envío, envía más tarde y guarda plantillas y una firma para cada dirección.
- **Los archivos en un solo lugar:** todos los adjuntos que has recibido, con búsqueda.
- **Traducir:** lee un correo en cualquiera de los siete idiomas. Se traduce en tu ordenador y no se envía a ningún sitio; cada idioma se descarga una sola vez.
- **Privacidad:** se eliminan los rastreadores, las imágenes esperan tu permiso y se señalan los enlaces que fingen llevar a otro sitio.
- **Microsoft 365:** buzones compartidos, la libreta de direcciones de la empresa y respuestas automáticas.
- **Siete idiomas:** español, inglés, árabe (de derecha a izquierda), portugués, francés, alemán e italiano.

![Foldwing en árabe y oscuro](docs/arabic.png)

## También en tu navegador

**Foldwing – Avisos de correo para Gmail y Outlook** es una extensión para Chrome, Edge y Firefox. Funciona por sí sola, sin la app.

- **Avisos** con el remitente, el asunto y las primeras líneas, y dos botones que eliges tú. Encuentra los códigos de un solo uso y los copia con un clic.
- **Una ventana pequeña** para leer, buscar, responder y ordenar el correo de varias cuentas de Gmail y Outlook.
- **Silencio** por la noche, en reuniones o a pantalla completa, salvo para las personas que elijas.
- **Privada:** tu correo solo viaja entre tu navegador y tu servicio de correo. Lee la [política de privacidad](https://in4sser.github.io/Foldwing/privacy.html?lang=es).

Es gratis. **[Añádela desde la Chrome Web Store](https://chromewebstore.google.com/detail/mboodmndcbakhdjokfpgcfckabcadajb)**. Llegará pronto a los complementos de Firefox. Su código no forma parte de este repositorio.

![La ventana pequeña de la extensión](docs/extension.png)

## Bueno saberlo

- iCloud y Yahoo piden una contraseña de aplicación, y Foldwing te abre la página correcta. En Gmail inicias sesión en la propia página de Google. Hasta que Google revise Foldwing, allí aparece una advertencia y solo pueden entrar 100 personas; Gmail también admite una contraseña de aplicación.
- Con Microsoft 365, quizá el administrador de tu empresa deba [permitir Foldwing](docs/sign-in.md) primero.
- Los envíos programados y los avisos necesitan que Foldwing esté abierto. Puede quedarse junto al reloj con la ventana cerrada.
- Los correos pospuestos y los borradores se quedan en este ordenador. Los leídos, fijados, movidos y eliminados te siguen a todas partes.
- Los servidores Exchange antiguos de empresas solo funcionan si ofrecen IMAP.

## Dónde están tus contraseñas

Solo en el almacén seguro de tu propio sistema: el Administrador de credenciales de Windows, el Llavero de macOS o Secret Service en Linux. Nunca se escriben en los archivos ni en los registros de Foldwing. Las contraseñas de Google y Microsoft ni siquiera llegan a Foldwing, porque inicias sesión en sus propias páginas.

Tus correos se guardan en tu ordenador en una base de datos normal. Si otras personas pueden usarlo, activa el cifrado del disco.

## Actualizaciones

Foldwing busca una [versión](https://github.com/iN4sser/Foldwing/releases) nueva varias veces al día, la descarga y la comprueba con el SHA-256 que GitHub publica para el archivo. La nueva versión arranca en el siguiente inicio, o al momento con un botón. El `.deb` te muestra la página de descarga. Puedes desactivarlo en Ajustes, Acerca de.

## Licencia

[MIT](LICENSE). Consulta también el [trabajo de terceros](THIRD_PARTY.md). Cómo compilarlo está en la [página en inglés](README.md#build-it-yourself).
