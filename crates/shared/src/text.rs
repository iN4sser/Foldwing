//! Every text of the app in all seven languages, side by side so none is forgotten.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lang {
    En,
    Ar,
    Es,
    Pt,
    Fr,
    De,
    It,
}
impl Lang {
    pub const ALL: [Lang; 7] = [Lang::En, Lang::Ar, Lang::Es, Lang::Pt, Lang::Fr, Lang::De, Lang::It];
    pub fn code(self) -> &'static str {
        ["en", "ar", "es", "pt", "fr", "de", "it"][self as usize]
    }
    pub fn name(self) -> &'static str {
        ["English", "العربية", "Español", "Português", "Français", "Deutsch", "Italiano"][self as usize]
    }
    /// The setting if there is one, otherwise the language of the system.
    pub fn choose(setting: &str, system: &str) -> Lang {
        let find = |s: &str| Lang::ALL.into_iter().find(|l| s.to_lowercase().starts_with(l.code()));
        find(setting).or_else(|| find(system)).unwrap_or(Lang::En)
    }
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Tx(pub [&'static str; 7]);
impl Tx {
    pub fn get(self, l: Lang) -> &'static str {
        self.0[l as usize]
    }
}
macro_rules! texts {
    ($($name:ident = $en:literal, $ar:literal, $es:literal, $pt:literal, $fr:literal, $de:literal, $it:literal;)*) => {
        $(pub const $name: Tx = Tx([$en, $ar, $es, $pt, $fr, $de, $it]);)*
        /// For the tests.
        pub const EVERY: &[(&str, Tx)] = &[$((stringify!($name), $name)),*];
    };
}
texts! {
// Places
INBOX = "Inbox", "الوارد", "Recibidos", "Caixa de entrada", "Boîte de réception", "Posteingang", "Posta in arrivo";
PINNED = "Pinned", "المثبّتة", "Fijados", "Fixados", "Épinglés", "Angeheftet", "In evidenza";
SNOOZED = "Snoozed", "المؤجّلة", "Pospuestos", "Adiados", "Reportés", "Später", "Posticipati";
FOLLOW = "Waiting for an answer", "بانتظار الرد", "Esperando respuesta", "Aguardando resposta", "En attente de réponse", "Warten auf Antwort", "In attesa di risposta";
SENT = "Sent", "المرسلة", "Enviados", "Enviados", "Envoyés", "Gesendet", "Inviati";
DRAFTS = "Drafts", "المسودات", "Borradores", "Rascunhos", "Brouillons", "Entwürfe", "Bozze";
OUTBOX = "Outbox", "الصادر", "Bandeja de salida", "Caixa de saída", "Boîte d'envoi", "Postausgang", "Posta in uscita";
ARCHIVE_PLACE = "Archive", "الأرشيف", "Archivo", "Arquivo", "Archives", "Archiv", "Archivio";
FILES = "Attachments", "المرفقات", "Adjuntos", "Anexos", "Pièces jointes", "Anhänge", "Allegati";
JUNK = "Spam", "المزعجة", "Spam", "Spam", "Indésirables", "Spam", "Spam";
TRASH = "Trash", "المهملات", "Papelera", "Lixeira", "Corbeille", "Papierkorb", "Cestino";
ALL_INBOXES = "All inboxes", "كل الوارد", "Todas las bandejas", "Todas as caixas de entrada", "Toutes les boîtes de réception", "Alle Posteingänge", "Tutte le caselle";
VIEWS = "Show", "عرض", "Mostrar", "Mostrar", "Afficher", "Anzeigen", "Mostra";
DRAFTS_HERE = "Drafts on this computer", "مسودات على هذا الجهاز", "Borradores en este ordenador", "Rascunhos neste computador", "Brouillons sur cet ordinateur", "Entwürfe auf diesem Computer", "Bozze su questo computer";
FOLD = "Show or hide folders", "إظهار المجلدات أو إخفاؤها", "Mostrar u ocultar carpetas", "Mostrar ou ocultar pastas", "Afficher ou masquer les dossiers", "Ordner zeigen oder verbergen", "Mostra o nascondi cartelle";
LABELS = "Labels", "التصنيفات", "Etiquetas", "Etiquetas", "Libellés", "Labels", "Etichette";
SETTINGS = "Settings", "الإعدادات", "Ajustes", "Configurações", "Réglages", "Einstellungen", "Impostazioni";
ALL = "All", "الكل", "Todo", "Tudo", "Tout", "Alle", "Tutto";
PERSONAL = "Personal", "شخصي", "Personal", "Pessoal", "Personnel", "Privat", "Personale";
WORK = "Work", "العمل", "Trabajo", "Trabalho", "Travail", "Arbeit", "Lavoro";

// Groups of the inbox
PEOPLE = "People", "الأشخاص", "Personas", "Pessoas", "Personnes", "Personen", "Persone";
NEWS = "Newsletters", "النشرات", "Boletines", "Boletins", "Newsletters", "Newsletter", "Newsletter";
RECEIPTS = "Receipts", "الفواتير", "Recibos", "Recibos", "Reçus", "Belege", "Ricevute";
NOTICES = "Notices", "التنبيهات", "Avisos", "Avisos", "Avis", "Hinweise", "Avvisi";

// The list
SEARCH = "Search all mail", "ابحث في كل البريد", "Buscar en todo el correo", "Buscar em todos os e-mails", "Rechercher partout", "Alle E-Mails durchsuchen", "Cerca in tutta la posta";
SEARCH_TIPS = "You can also write from: to: subject: or file:", "يمكنك أيضًا كتابة from: أو to: أو subject: أو file:", "También puedes escribir from: to: subject: o file:", "Você também pode escrever from: to: subject: ou file:", "Vous pouvez aussi écrire from: to: subject: ou file:", "Auch möglich: from: to: subject: oder file:", "Puoi anche scrivere from: to: subject: o file:";
UNREAD_ONLY = "Unread only", "غير المقروءة فقط", "Solo no leídos", "Só não lidos", "Non lus seulement", "Nur ungelesene", "Solo non letti";
EMPTY_INBOX = "All done here", "انتهى كل شيء هنا", "Todo listo por aquí", "Tudo em dia por aqui", "Tout est fait ici", "Hier ist alles erledigt", "Qui è tutto fatto";
EMPTY_INBOX_MORE = "New emails land here by themselves.", "تصل الرسائل الجديدة إلى هنا تلقائيًا.", "Los correos nuevos llegan aquí solos.", "Os novos e-mails chegam aqui sozinhos.", "Les nouveaux e-mails arrivent ici tout seuls.", "Neue E-Mails kommen von selbst hierher.", "Le nuove email arrivano qui da sole.";
EMPTY = "Nothing here", "لا شيء هنا", "No hay nada aquí", "Nada por aqui", "Rien ici", "Hier ist nichts", "Qui non c'è niente";
NOT_FOUND = "Nothing found for “{}”", "لا نتائج عن «{}»", "No hay resultados para «{}»", "Nada encontrado para “{}”", "Aucun résultat pour « {} »", "Nichts gefunden für „{}“", "Nessun risultato per “{}”";
NO_SUBJECT = "(no subject)", "(بلا موضوع)", "(sin asunto)", "(sem assunto)", "(sans objet)", "(kein Betreff)", "(senza oggetto)";
SELECTED = "{} selected", "{} محددة", "{} seleccionados", "{} selecionados", "{} sélectionnés", "{} ausgewählt", "{} selezionati";
PICK_ONE = "Choose an email to read it", "اختر رسالة لقراءتها", "Elige un correo para leerlo", "Escolha um e-mail para ler", "Choisissez un e-mail à lire", "Wähle eine E-Mail zum Lesen", "Scegli un'email da leggere";
LOADING_MAIL = "Getting your emails: {} to go", "جارٍ جلب رسائلك، بقي {}", "Recibiendo tus correos: faltan {}", "Recebendo seus e-mails: faltam {}", "Récupération de vos e-mails : encore {}", "E-Mails werden geholt: noch {}", "Sto scaricando le email: ne mancano {}";
CHECKING = "Checking for new mail", "جارٍ التحقق من البريد", "Buscando correo nuevo", "Verificando novos e-mails", "Recherche de nouveaux e-mails", "Suche nach neuen E-Mails", "Controllo della posta";
CHECK_NOW = "Check now", "تحقق الآن", "Comprobar ahora", "Verificar agora", "Vérifier", "Jetzt prüfen", "Controlla ora";
DRAG_HERE = "Drop files to attach them", "أفلت الملفات لإرفاقها", "Suelta archivos para adjuntarlos", "Solte arquivos para anexar", "Déposez des fichiers pour les joindre", "Dateien zum Anhängen ablegen", "Rilascia i file per allegarli";

// What can be done with an email
NEW = "New email", "رسالة جديدة", "Nuevo correo", "Novo e-mail", "Nouvel e-mail", "Neue E-Mail", "Nuova email";
REPLY = "Reply", "رد", "Responder", "Responder", "Répondre", "Antworten", "Rispondi";
REPLY_ALL = "Reply to all", "رد على الكل", "Responder a todos", "Responder a todos", "Répondre à tous", "Allen antworten", "Rispondi a tutti";
FORWARD = "Forward", "إعادة توجيه", "Reenviar", "Encaminhar", "Transférer", "Weiterleiten", "Inoltra";
ARCHIVE = "Archive", "أرشفة", "Archivar", "Arquivar", "Archiver", "Archivieren", "Archivia";
TO_INBOX = "Move to inbox", "نقل إلى الوارد", "Mover a recibidos", "Mover para a entrada", "Remettre en réception", "In den Posteingang", "Sposta in arrivo";
DELETE = "Delete", "حذف", "Eliminar", "Excluir", "Supprimer", "Löschen", "Elimina";
IS_JUNK = "This is spam", "رسالة مزعجة", "Es spam", "É spam", "C'est un indésirable", "Das ist Spam", "È spam";
PIN = "Pin", "تثبيت", "Fijar", "Fixar", "Épingler", "Anheften", "Metti in evidenza";
UNPIN = "Unpin", "إلغاء التثبيت", "Quitar fijado", "Desafixar", "Détacher", "Lösen", "Togli evidenza";
MARK_READ = "Mark as read", "تحديد كمقروءة", "Marcar como leído", "Marcar como lido", "Marquer comme lu", "Als gelesen markieren", "Segna come letta";
MARK_UNREAD = "Mark as unread", "تحديد كغير مقروءة", "Marcar como no leído", "Marcar como não lido", "Marquer comme non lu", "Als ungelesen markieren", "Segna come non letta";
SNOOZE = "Snooze", "تأجيل", "Posponer", "Adiar", "Reporter", "Später erinnern", "Posticipa";
UNSNOOZE = "Bring back now", "إرجاعها الآن", "Traer ahora", "Trazer de volta", "Ramener maintenant", "Jetzt zurückholen", "Riporta adesso";
LATER_TODAY = "Later today", "لاحقًا اليوم", "Más tarde hoy", "Mais tarde hoje", "Plus tard aujourd'hui", "Später heute", "Più tardi oggi";
TOMORROW = "Tomorrow morning", "صباح الغد", "Mañana por la mañana", "Amanhã de manhã", "Demain matin", "Morgen früh", "Domani mattina";
IN_DAYS = "In {} days", "بعد {} أيام", "En {} días", "Em {} dias", "Dans {} jours", "In {} Tagen", "Tra {} giorni";
NEXT_WEEK = "In a week", "بعد أسبوع", "En una semana", "Em uma semana", "Dans une semaine", "In einer Woche", "Tra una settimana";
PICK_TIME = "Pick a time", "اختر وقتًا", "Elegir hora", "Escolher horário", "Choisir un moment", "Zeit wählen", "Scegli un orario";
MOVE_TO = "Move to", "نقل إلى", "Mover a", "Mover para", "Déplacer vers", "Verschieben nach", "Sposta in";
LABEL = "Label", "تصنيف", "Etiquetar", "Etiquetar", "Libellé", "Label", "Etichetta";
GROUP_AS = "Always sort this sender under", "ضع هذا المرسل دائمًا في", "Poner siempre a este remitente en", "Pôr sempre este remetente em", "Toujours classer cet expéditeur dans", "Diesen Absender immer einordnen unter", "Metti sempre questo mittente in";
REMIND = "Remind me if nobody answers", "ذكّرني إذا لم يصل رد", "Avisarme si nadie responde", "Avisar se ninguém responder", "Me prévenir sans réponse", "Erinnern, wenn keiner antwortet", "Avvisami se nessuno risponde";
REMIND_OFF = "No reminder", "بلا تذكير", "Sin aviso", "Sem aviso", "Pas de rappel", "Keine Erinnerung", "Nessun promemoria";
REMIND_DAYS = "After {} days", "بعد {} أيام", "Tras {} días", "Após {} dias", "Après {} jours", "Nach {} Tagen", "Dopo {} giorni";
WAITING_SINCE = "No answer since {}", "لا رد منذ {}", "Sin respuesta desde {}", "Sem resposta desde {}", "Sans réponse depuis {}", "Keine Antwort seit {}", "Nessuna risposta dal {}";
SNOOZED_UNTIL = "Snoozed until {}", "مؤجّلة حتى {}", "Pospuesto hasta {}", "Adiado até {}", "Reporté au {}", "Zurückgestellt bis {}", "Posticipata al {}";
MORE = "More", "المزيد", "Más", "Mais", "Plus", "Mehr", "Altro";
BACK = "Back", "رجوع", "Atrás", "Voltar", "Retour", "Zurück", "Indietro";
CLOSE = "Close", "إغلاق", "Cerrar", "Fechar", "Fermer", "Schließen", "Chiudi";
CANCEL = "Cancel", "إلغاء", "Cancelar", "Cancelar", "Annuler", "Abbrechen", "Annulla";
SAVE = "Save", "حفظ", "Guardar", "Salvar", "Enregistrer", "Speichern", "Salva";
ADD = "Add", "إضافة", "Añadir", "Adicionar", "Ajouter", "Hinzufügen", "Aggiungi";
REMOVE = "Remove", "إزالة", "Quitar", "Remover", "Retirer", "Entfernen", "Rimuovi";
UNDO = "Undo", "تراجع", "Deshacer", "Desfazer", "Annuler", "Rückgängig", "Annulla";
PRINT = "Print", "طباعة", "Imprimir", "Imprimir", "Imprimer", "Drucken", "Stampa";
D_ARCHIVED = "Archived", "تمت الأرشفة", "Archivado", "Arquivado", "Archivé", "Archiviert", "Archiviata";
D_TRASHED = "Moved to trash", "نُقلت إلى المهملات", "Movido a la papelera", "Movido para a lixeira", "Mis à la corbeille", "In den Papierkorb verschoben", "Spostata nel cestino";
D_MOVED = "Moved", "تم النقل", "Movido", "Movido", "Déplacé", "Verschoben", "Spostata";
D_SNOOZED = "Snoozed", "تم التأجيل", "Pospuesto", "Adiado", "Reporté", "Zurückgestellt", "Posticipata";
D_SAVED = "Saved", "تم الحفظ", "Guardado", "Salvo", "Enregistré", "Gespeichert", "Salvato";
D_UNSUBSCRIBED = "You are unsubscribed", "تم إلغاء اشتراكك", "Te has dado de baja", "Inscrição cancelada", "Vous êtes désabonné", "Du bist abgemeldet", "Iscrizione annullata";

// Reading
TO_ME = "to {}", "إلى {}", "para {}", "para {}", "à {}", "an {}", "a {}";
CC = "Cc", "نسخة", "Cc", "Cc", "Cc", "Cc", "Cc";
BCC = "Bcc", "نسخة مخفية", "Cco", "Cco", "Cci", "Bcc", "Ccn";
FACES = "Show company logos beside emails", "عرض شعارات الشركات بجانب الرسائل", "Mostrar logotipos de empresas junto a los correos", "Mostrar logotipos de empresas ao lado dos e-mails", "Afficher les logos des entreprises à côté des e-mails", "Firmenlogos neben E-Mails anzeigen", "Mostra i loghi delle aziende accanto alle email";
FACES_MORE = "Foldwing gets a logo from the company's own website, about once a month. That website then sees your internet address, as with any visit.", "يجلب Foldwing الشعار من موقع الشركة نفسها مرة في الشهر تقريبًا. ويرى ذلك الموقع عنوان الإنترنت الخاص بك كما في أي زيارة.", "Foldwing obtiene el logotipo de la web de la propia empresa, más o menos una vez al mes. Esa web ve entonces tu dirección de internet, como en cualquier visita.", "O Foldwing busca o logotipo no site da própria empresa, mais ou menos uma vez por mês. Esse site vê então o seu endereço de internet, como em qualquer visita.", "Foldwing récupère le logo sur le site de l'entreprise, environ une fois par mois. Ce site voit alors votre adresse internet, comme lors d'une visite.", "Foldwing holt ein Logo von der Website der Firma selbst, etwa einmal im Monat. Diese Website sieht dann deine Internetadresse, wie bei jedem Besuch.", "Foldwing prende il logo dal sito dell'azienda stessa, circa una volta al mese. Quel sito vede allora il tuo indirizzo internet, come in ogni visita.";
DARK_MAIL = "Dark emails in the dark theme", "رسائل داكنة في المظهر الداكن", "Correos oscuros en el tema oscuro", "E-mails escuros no tema escuro", "E-mails sombres dans le thème sombre", "Dunkle E-Mails im dunklen Design", "Email scure nel tema scuro";
ORIGINAL_COLORS = "Original colors", "الألوان الأصلية", "Colores originales", "Cores originais", "Couleurs d'origine", "Originalfarben", "Colori originali";
DARK_COLORS = "Dark colors", "ألوان داكنة", "Colores oscuros", "Cores escuras", "Couleurs sombres", "Dunkle Farben", "Colori scuri";
TRANSLATE = "Translate", "ترجمة", "Traducir", "Traduzir", "Traduire", "Übersetzen", "Traduci";
TRANSLATING = "Translating", "جارٍ الترجمة", "Traduciendo", "Traduzindo", "Traduction en cours", "Wird übersetzt", "Traduzione in corso";
TRANSLATE_TO = "Translate into", "الترجمة إلى", "Traducir al", "Traduzir para", "Traduire en", "Übersetzen in", "Traduci in";
TRANSLATED = "Translated on this computer", "تُرجمت على هذا الجهاز", "Traducido en este equipo", "Traduzido neste computador", "Traduit sur cet ordinateur", "Auf diesem Computer übersetzt", "Tradotto su questo computer";
TRANSLATE_FROM = "Language of the email", "لغة الرسالة", "Idioma del correo", "Idioma do e-mail", "Langue de l'e-mail", "Sprache der E-Mail", "Lingua dell'email";
SHOW_ORIGINAL = "Show original", "عرض الأصل", "Ver original", "Mostrar original", "Afficher l'original", "Original anzeigen", "Mostra originale";
LEARN_TITLE = "Download the languages?", "تنزيل اللغات؟", "¿Descargar los idiomas?", "Baixar os idiomas?", "Télécharger les langues ?", "Sprachen herunterladen?", "Scaricare le lingue?";
LEARN_MORE = "Foldwing translates on this computer, so your email is not sent anywhere. For that it downloads the languages once from Mozilla: {}.", "يترجم Foldwing على هذا الجهاز، فلا تُرسل رسالتك إلى أي مكان. ولهذا ينزّل اللغات مرة واحدة من Mozilla: {}.", "Foldwing traduce en este equipo, así que tu correo no se envía a ningún sitio. Para eso descarga los idiomas una sola vez de Mozilla: {}.", "O Foldwing traduz neste computador, então seu e-mail não é enviado a lugar nenhum. Para isso, baixa os idiomas uma única vez da Mozilla: {}.", "Foldwing traduit sur cet ordinateur, votre e-mail n'est donc envoyé nulle part. Pour cela, il télécharge les langues une seule fois depuis Mozilla : {}.", "Foldwing übersetzt auf diesem Computer, deine E-Mail wird also nirgendwohin gesendet. Dafür lädt es die Sprachen einmal von Mozilla herunter: {}.", "Foldwing traduce su questo computer, quindi la tua email non viene inviata da nessuna parte. Per farlo scarica le lingue una sola volta da Mozilla: {}.";
LEARN_NOW = "Download", "تنزيل", "Descargar", "Baixar", "Télécharger", "Herunterladen", "Scarica";
LEARNING = "Downloading the languages: {}%", "جارٍ تنزيل اللغات: {}%", "Descargando los idiomas: {} %", "Baixando os idiomas: {}%", "Téléchargement des langues : {} %", "Sprachen werden heruntergeladen: {} %", "Scarico le lingue: {}%";
LANGUAGES_HELD = "Downloaded languages for translation", "لغات الترجمة المنزّلة", "Idiomas descargados para traducir", "Idiomas baixados para traduzir", "Langues téléchargées pour traduire", "Heruntergeladene Sprachen zum Übersetzen", "Lingue scaricate per tradurre";
E_LANGUAGE = "The language didn't download correctly. Please try again.", "لم تُنزّل اللغة بشكل صحيح. حاول مرة أخرى.", "El idioma no se descargó bien. Inténtalo de nuevo.", "O idioma não foi baixado corretamente. Tente de novo.", "La langue n'a pas été téléchargée correctement. Réessayez.", "Die Sprache wurde nicht richtig heruntergeladen. Versuche es noch einmal.", "La lingua non è stata scaricata correttamente. Riprova.";
E_TRANSLATE = "This email couldn't be translated on this computer.", "تعذّرت ترجمة هذه الرسالة على هذا الجهاز.", "Este correo no se pudo traducir en este equipo.", "Não foi possível traduzir este e-mail neste computador.", "Cet e-mail n'a pas pu être traduit sur cet ordinateur.", "Diese E-Mail konnte auf diesem Computer nicht übersetzt werden.", "Non è stato possibile tradurre questa email su questo computer.";
E_TONGUE = "Foldwing can translate English, Arabic, Spanish, Portuguese, French, German and Italian. This email seems to be in another language or has too little text.", "يترجم Foldwing الإنجليزية والعربية والإسبانية والبرتغالية والفرنسية والألمانية والإيطالية. يبدو أن هذه الرسالة بلغة أخرى أو أن نصها قصير جدًا.", "Foldwing traduce inglés, árabe, español, portugués, francés, alemán e italiano. Este correo parece estar en otro idioma o tiene muy poco texto.", "O Foldwing traduz inglês, árabe, espanhol, português, francês, alemão e italiano. Este e-mail parece estar em outro idioma ou tem pouco texto.", "Foldwing traduit l'anglais, l'arabe, l'espagnol, le portugais, le français, l'allemand et l'italien. Cet e-mail semble être dans une autre langue ou contient trop peu de texte.", "Foldwing übersetzt Englisch, Arabisch, Spanisch, Portugiesisch, Französisch, Deutsch und Italienisch. Diese E-Mail scheint in einer anderen Sprache zu sein oder hat zu wenig Text.", "Foldwing traduce inglese, arabo, spagnolo, portoghese, francese, tedesco e italiano. Questa email sembra in un'altra lingua o ha troppo poco testo.";
SHOW_PICTURES = "Show pictures", "عرض الصور", "Mostrar imágenes", "Mostrar imagens", "Afficher les images", "Bilder anzeigen", "Mostra immagini";
PICTURES_HIDDEN = "Pictures are hidden, so the sender does not learn when you read this.", "الصور مخفية كي لا يعرف المرسل متى قرأت الرسالة.", "Las imágenes están ocultas para que el remitente no sepa cuándo lees esto.", "As imagens estão ocultas para que o remetente não saiba quando você leu.", "Les images sont masquées pour que l'expéditeur ne sache pas quand vous lisez.", "Bilder sind ausgeblendet, damit der Absender nicht erfährt, wann du liest.", "Le immagini sono nascoste, così il mittente non sa quando leggi.";
TRACKERS = "Trackers removed: {}", "أدوات تتبّع أُزيلت: {}", "Rastreadores eliminados: {}", "Rastreadores removidos: {}", "Traceurs supprimés : {}", "Tracker entfernt: {}", "Tracciatori rimossi: {}";
UNSUBSCRIBE = "Unsubscribe", "إلغاء الاشتراك", "Darse de baja", "Cancelar inscrição", "Se désabonner", "Abmelden", "Annulla iscrizione";
QUOTED = "Show earlier text", "عرض النص السابق", "Mostrar texto anterior", "Mostrar texto anterior", "Afficher le texte précédent", "Früheren Text zeigen", "Mostra testo precedente";
GETTING_TEXT = "Getting the full email", "جارٍ جلب الرسالة كاملة", "Recibiendo el correo completo", "Recebendo o e-mail completo", "Récupération de l'e-mail complet", "Die ganze E-Mail wird geholt", "Scarico l'email completa";
W_NAME = "The name shows another address. This really came from {}.", "الاسم يعرض عنوانًا آخر، والرسالة وصلت فعليًا من {}.", "El nombre muestra otra dirección. En realidad viene de {}.", "O nome mostra outro endereço. Na verdade veio de {}.", "Le nom affiche une autre adresse. Cet e-mail vient en réalité de {}.", "Der Name zeigt eine andere Adresse. In Wirklichkeit kommt das von {}.", "Il nome mostra un altro indirizzo. In realtà viene da {}.";
W_LOOKALIKE = "You know someone with this name at {}, but this is a different address.", "تعرف شخصًا بهذا الاسم على {}، لكن هذا عنوان مختلف.", "Conoces a alguien con este nombre en {}, pero esta es otra dirección.", "Você conhece alguém com esse nome em {}, mas este é outro endereço.", "Vous connaissez ce nom avec l'adresse {}, mais celle-ci est différente.", "Du kennst jemanden mit diesem Namen unter {}, aber das ist eine andere Adresse.", "Conosci qualcuno con questo nome a {}, ma questo è un altro indirizzo.";
W_REPLY = "Your answer would go to {}, not to the sender.", "سيصل ردك إلى {} وليس إلى المرسل.", "Tu respuesta iría a {}, no al remitente.", "Sua resposta iria para {}, não para o remetente.", "Votre réponse irait à {}, pas à l'expéditeur.", "Deine Antwort ginge an {}, nicht an den Absender.", "La tua risposta andrebbe a {}, non al mittente.";
W_PROOF = "Your mail server could not confirm who sent this. Be careful with links and files.", "لم يتمكن خادم بريدك من تأكيد هوية المرسل. احذر من الروابط والملفات.", "Tu servidor no pudo confirmar quién lo envió. Cuidado con los enlaces y archivos.", "Seu servidor não conseguiu confirmar quem enviou. Cuidado com links e arquivos.", "Votre serveur n'a pas pu confirmer l'expéditeur. Attention aux liens et aux fichiers.", "Dein Mailserver konnte den Absender nicht bestätigen. Vorsicht bei Links und Dateien.", "Il tuo server non ha potuto confermare il mittente. Attenzione a link e file.";
LINK_TITLE = "Check this link first", "تحقق من هذا الرابط أولًا", "Revisa este enlace primero", "Confira este link primeiro", "Vérifiez d'abord ce lien", "Prüfe diesen Link zuerst", "Controlla prima questo link";
LINK_OTHER = "The text names one website, but the link opens another:", "النص يذكر موقعًا، لكن الرابط يفتح موقعًا آخر:", "El texto nombra un sitio, pero el enlace abre otro:", "O texto cita um site, mas o link abre outro:", "Le texte cite un site, mais le lien en ouvre un autre :", "Der Text nennt eine Website, der Link öffnet eine andere:", "Il testo indica un sito, ma il link ne apre un altro:";
LINK_DISGUISE = "This address is written to look like another one:", "كُتب هذا العنوان ليشبه عنوانًا آخر:", "Esta dirección está escrita para parecerse a otra:", "Este endereço foi escrito para parecer outro:", "Cette adresse est écrite pour ressembler à une autre :", "Diese Adresse soll wie eine andere aussehen:", "Questo indirizzo è scritto per sembrare un altro:";
LINK_NUMBER = "This link leads to a bare number, not to a named website:", "يقود هذا الرابط إلى رقم وليس إلى موقع معروف الاسم:", "Este enlace lleva a un número, no a un sitio con nombre:", "Este link leva a um número, não a um site com nome:", "Ce lien mène à un numéro, pas à un site nommé :", "Dieser Link führt zu einer Nummer statt zu einer benannten Website:", "Questo link porta a un numero, non a un sito con un nome:";
OPEN_ANYWAY = "Open anyway", "فتح على أي حال", "Abrir de todos modos", "Abrir mesmo assim", "Ouvrir quand même", "Trotzdem öffnen", "Apri comunque";
OPEN = "Open", "فتح", "Abrir", "Abrir", "Ouvrir", "Öffnen", "Apri";
SAVE_AS = "Save as", "حفظ باسم", "Guardar como", "Salvar como", "Enregistrer sous", "Speichern unter", "Salva con nome";
RISKY_FILE = "This file is a program. Open it only if you expected it.", "هذا الملف برنامج. لا تفتحه إلا إذا كنت تتوقعه.", "Este archivo es un programa. Ábrelo solo si lo esperabas.", "Este arquivo é um programa. Abra só se você o esperava.", "Ce fichier est un programme. Ouvrez-le seulement si vous l'attendiez.", "Diese Datei ist ein Programm. Öffne sie nur, wenn du sie erwartet hast.", "Questo file è un programma. Aprilo solo se lo aspettavi.";

// Writing
TO = "To", "إلى", "Para", "Para", "À", "An", "A";
FROM = "From", "من", "De", "De", "De", "Von", "Da";
SUBJECT = "Subject", "الموضوع", "Asunto", "Assunto", "Objet", "Betreff", "Oggetto";
WRITE_HERE = "Write your email", "اكتب رسالتك", "Escribe tu correo", "Escreva seu e-mail", "Écrivez votre e-mail", "Schreibe deine E-Mail", "Scrivi la tua email";
SEND = "Send", "إرسال", "Enviar", "Enviar", "Envoyer", "Senden", "Invia";
SEND_LATER = "Send later", "إرسال لاحقًا", "Enviar más tarde", "Enviar depois", "Envoyer plus tard", "Später senden", "Invia più tardi";
SEND_LATER_NOTE = "Foldwing must be running at that time.", "يجب أن يكون Foldwing قيد التشغيل في ذلك الوقت.", "Foldwing debe estar abierto a esa hora.", "O Foldwing precisa estar aberto nessa hora.", "Foldwing doit être ouvert à ce moment-là.", "Foldwing muss dann laufen.", "Foldwing deve essere aperto a quell'ora.";
ATTACH = "Attach files", "إرفاق ملفات", "Adjuntar archivos", "Anexar arquivos", "Joindre des fichiers", "Dateien anhängen", "Allega file";
TEMPLATES = "Templates", "القوالب", "Plantillas", "Modelos", "Modèles", "Vorlagen", "Modelli";
SAVE_TEMPLATE = "Save this as a template", "حفظ كقالب", "Guardar como plantilla", "Salvar como modelo", "Enregistrer comme modèle", "Als Vorlage speichern", "Salva come modello";
NO_TEMPLATES = "No templates yet. Write an email and save it as one.", "لا قوالب بعد. اكتب رسالة واحفظها كقالب.", "Aún no hay plantillas. Escribe un correo y guárdalo como tal.", "Ainda não há modelos. Escreva um e-mail e salve-o como modelo.", "Aucun modèle. Écrivez un e-mail et enregistrez-le comme modèle.", "Noch keine Vorlagen. Schreibe eine E-Mail und speichere sie als Vorlage.", "Ancora nessun modello. Scrivi un'email e salvala come modello.";
DISCARD = "Discard", "تجاهل", "Descartar", "Descartar", "Supprimer", "Verwerfen", "Scarta";
SENDING = "Your email is on its way", "رسالتك في الطريق", "Tu correo va en camino", "Seu e-mail está a caminho", "Votre e-mail est en route", "Deine E-Mail ist unterwegs", "La tua email è in viaggio";
SCHEDULED = "Will be sent {}", "ستُرسل {}", "Se enviará {}", "Será enviado {}", "Sera envoyé {}", "Wird gesendet {}", "Sarà inviata {}";
NOT_SENT = "An email could not be sent", "تعذّر إرسال رسالة", "No se pudo enviar un correo", "Um e-mail não pôde ser enviado", "Un e-mail n'a pas pu être envoyé", "Eine E-Mail konnte nicht gesendet werden", "Un'email non è stata inviata";
TRY_AGAIN = "Try again", "حاول مجددًا", "Reintentar", "Tentar de novo", "Réessayer", "Nochmal versuchen", "Riprova";
EDIT = "Edit", "تعديل", "Editar", "Editar", "Modifier", "Bearbeiten", "Modifica";
NO_FILE_HINT = "You wrote about an attachment, but there is none. Send anyway?", "ذكرت مرفقًا ولا يوجد مرفق. هل تريد الإرسال؟", "Mencionas un adjunto, pero no hay ninguno. ¿Enviar igual?", "Você mencionou um anexo, mas não há nenhum. Enviar assim mesmo?", "Vous parlez d'une pièce jointe, mais il n'y en a pas. Envoyer quand même ?", "Du erwähnst einen Anhang, aber es gibt keinen. Trotzdem senden?", "Parli di un allegato, ma non c'è. Inviare lo stesso?";
WROTE = "{} wrote on {}:", "كتب {} في {}:", "{} escribió el {}:", "{} escreveu em {}:", "{} a écrit le {} :", "{} schrieb am {}:", "{} ha scritto il {}:";
FORWARDED = "Forwarded email from {}, {}", "رسالة معاد توجيهها من {}، {}", "Correo reenviado de {}, {}", "E-mail encaminhado de {}, {}", "E-mail transféré de {}, {}", "Weitergeleitete E-Mail von {}, {}", "Email inoltrata da {}, {}";
BOLD = "Bold", "عريض", "Negrita", "Negrito", "Gras", "Fett", "Grassetto";
ITALIC = "Italic", "مائل", "Cursiva", "Itálico", "Italique", "Kursiv", "Corsivo";
UNDERLINE = "Underline", "تحته خط", "Subrayado", "Sublinhado", "Souligné", "Unterstrichen", "Sottolineato";
LIST = "List", "قائمة", "Lista", "Lista", "Liste", "Liste", "Elenco";
NUMBERS = "Numbered list", "قائمة مرقمة", "Lista numerada", "Lista numerada", "Liste numérotée", "Nummerierte Liste", "Elenco numerato";
QUOTE = "Quote", "اقتباس", "Cita", "Citação", "Citation", "Zitat", "Citazione";
LINK = "Link", "رابط", "Enlace", "Link", "Lien", "Link", "Link";
LINK_ADDRESS = "Address of the link", "عنوان الرابط", "Dirección del enlace", "Endereço do link", "Adresse du lien", "Adresse des Links", "Indirizzo del link";
CLEAR = "Clear formatting", "مسح التنسيق", "Quitar formato", "Limpar formatação", "Effacer la mise en forme", "Formatierung entfernen", "Rimuovi formattazione";

// Attachments page
FILES_SEARCH = "Search files, senders and subjects", "ابحث في الملفات والمرسلين والمواضيع", "Buscar archivos, remitentes y asuntos", "Buscar arquivos, remetentes e assuntos", "Rechercher fichiers, expéditeurs et objets", "Dateien, Absender und Betreffe suchen", "Cerca file, mittenti e oggetti";
FILES_EMPTY = "Files from your emails gather here.", "تجتمع هنا ملفات رسائلك.", "Aquí se reúnen los archivos de tus correos.", "Os arquivos dos seus e-mails ficam aqui.", "Les fichiers de vos e-mails se retrouvent ici.", "Hier sammeln sich die Dateien aus deinen E-Mails.", "Qui si raccolgono i file delle tue email.";
S_PICTURES = "Pictures", "الصور", "Imágenes", "Imagens", "Images", "Bilder", "Immagini";
S_DOCUMENTS = "Documents", "المستندات", "Documentos", "Documentos", "Documents", "Dokumente", "Documenti";
S_SHEETS = "Spreadsheets", "الجداول", "Hojas de cálculo", "Planilhas", "Tableurs", "Tabellen", "Fogli di calcolo";
S_OTHER = "Other", "أخرى", "Otros", "Outros", "Autres", "Andere", "Altri";
GO_TO_EMAIL = "Go to the email", "الانتقال إلى الرسالة", "Ir al correo", "Ir para o e-mail", "Aller à l'e-mail", "Zur E-Mail", "Vai all'email";

// Adding an account
WELCOME = "Your mail, neatly folded", "بريدك، مرتّب بعناية", "Tu correo, bien doblado", "Seu e-mail, bem dobrado", "Vos e-mails, bien pliés", "Deine Post, ordentlich gefaltet", "La tua posta, ben piegata";
WELCOME_MORE = "Add your first address. Your emails go straight from your provider to this computer, and nowhere else.", "أضف عنوانك الأول. تنتقل رسائلك من مزوّد بريدك إلى هذا الجهاز مباشرة، ولا تمر بأي مكان آخر.", "Añade tu primera dirección. Tus correos van directos de tu proveedor a este equipo y a ningún otro sitio.", "Adicione seu primeiro endereço. Seus e-mails vão direto do provedor para este computador e para nenhum outro lugar.", "Ajoutez votre première adresse. Vos e-mails vont directement de votre fournisseur à cet ordinateur, et nulle part ailleurs.", "Füge deine erste Adresse hinzu. Deine E-Mails kommen direkt vom Anbieter auf diesen Computer und gehen nirgendwo sonst hin.", "Aggiungi il tuo primo indirizzo. Le email vanno direttamente dal provider a questo computer e da nessun'altra parte.";
ADD_ACCOUNT = "Add an account", "إضافة حساب", "Añadir una cuenta", "Adicionar uma conta", "Ajouter un compte", "Konto hinzufügen", "Aggiungi un account";
EMAIL = "Email address", "عنوان البريد", "Dirección de correo", "Endereço de e-mail", "Adresse e-mail", "E-Mail-Adresse", "Indirizzo email";
CONTINUE = "Continue", "متابعة", "Continuar", "Continuar", "Continuer", "Weiter", "Continua";
LOOKING = "Looking up the settings", "جارٍ البحث عن الإعدادات", "Buscando los ajustes", "Procurando as configurações", "Recherche des réglages", "Einstellungen werden gesucht", "Cerco le impostazioni";
YOUR_NAME = "Your name, as others see it", "اسمك كما يراه الآخرون", "Tu nombre, como lo ven los demás", "Seu nome, como os outros veem", "Votre nom, tel que les autres le voient", "Dein Name, wie andere ihn sehen", "Il tuo nome, come lo vedono gli altri";
PASSWORD = "Password", "كلمة المرور", "Contraseña", "Senha", "Mot de passe", "Passwort", "Password";
APP_PASSWORD = "App password", "كلمة مرور التطبيق", "Contraseña de aplicación", "Senha de app", "Mot de passe d'application", "App-Passwort", "Password per le app";
APP_PASSWORD_WHY = "This provider wants a separate password for mail apps. You create it on their website.", "يطلب هذا المزوّد كلمة مرور منفصلة لتطبيقات البريد، وتنشئها في موقعه.", "Este proveedor pide una contraseña aparte para las apps de correo. Se crea en su sitio web.", "Este provedor pede uma senha separada para apps de e-mail. Você a cria no site dele.", "Ce fournisseur demande un mot de passe distinct pour les applications. Vous le créez sur son site.", "Dieser Anbieter verlangt ein eigenes Passwort für Mail-Apps. Du erstellst es auf seiner Website.", "Questo provider chiede una password separata per le app di posta. La crei sul suo sito.";
CREATE_IT = "Create one", "إنشاء واحدة", "Crear una", "Criar uma", "En créer un", "Jetzt erstellen", "Creane una";
KEPT_SAFE = "Kept in your computer's own safe storage, never in Foldwing's files.", "تُحفظ في الخزنة الآمنة لجهازك، ولا تُكتب أبدًا في ملفات Foldwing.", "Se guarda en el almacén seguro de tu equipo, nunca en los archivos de Foldwing.", "Fica no cofre seguro do seu computador, nunca nos arquivos do Foldwing.", "Conservé dans le coffre de votre ordinateur, jamais dans les fichiers de Foldwing.", "Liegt im sicheren Speicher deines Computers, nie in den Dateien von Foldwing.", "Resta nell'archivio sicuro del computer, mai nei file di Foldwing.";
SIGN_IN_GOOGLE = "Sign in with Google", "تسجيل الدخول عبر Google", "Iniciar sesión con Google", "Entrar com o Google", "Se connecter avec Google", "Mit Google anmelden", "Accedi con Google";
SIGN_IN_MICROSOFT = "Sign in with Microsoft", "تسجيل الدخول عبر Microsoft", "Iniciar sesión con Microsoft", "Entrar com a Microsoft", "Se connecter avec Microsoft", "Mit Microsoft anmelden", "Accedi con Microsoft";
SIGN_IN_WHERE = "The page opens in your browser. Foldwing never sees your password.", "تُفتح الصفحة في متصفحك، ولا يرى Foldwing كلمة مرورك أبدًا.", "La página se abre en tu navegador. Foldwing nunca ve tu contraseña.", "A página abre no seu navegador. O Foldwing nunca vê sua senha.", "La page s'ouvre dans votre navigateur. Foldwing ne voit jamais votre mot de passe.", "Die Seite öffnet sich in deinem Browser. Foldwing sieht dein Passwort nie.", "La pagina si apre nel browser. Foldwing non vede mai la tua password.";
WAITING_BROWSER = "Waiting for you in the browser", "بانتظارك في المتصفح", "Esperándote en el navegador", "Esperando você no navegador", "On vous attend dans le navigateur", "Wartet auf dich im Browser", "Ti aspetto nel browser";
SIGNED_IN_PAGE = "You are signed in. You can close this page and go back to Foldwing.", "تم تسجيل دخولك. يمكنك إغلاق هذه الصفحة والعودة إلى Foldwing.", "Has iniciado sesión. Puedes cerrar esta página y volver a Foldwing.", "Você entrou. Pode fechar esta página e voltar ao Foldwing.", "Vous êtes connecté. Vous pouvez fermer cette page et revenir à Foldwing.", "Du bist angemeldet. Du kannst diese Seite schließen und zu Foldwing zurückkehren.", "Accesso effettuato. Puoi chiudere questa pagina e tornare a Foldwing.";
USE_PASSWORD = "Use a password instead", "استخدام كلمة مرور بدلًا من ذلك", "Usar una contraseña", "Usar uma senha", "Utiliser un mot de passe", "Stattdessen Passwort verwenden", "Usa una password";
SERVERS = "Server settings", "إعدادات الخادم", "Ajustes del servidor", "Configurações do servidor", "Réglages du serveur", "Servereinstellungen", "Impostazioni del server";
SERVERS_GUESS = "These settings are a guess. Compare them with what your provider says.", "هذه الإعدادات تخمين، فقارنها بما يذكره مزوّد بريدك.", "Estos ajustes son una suposición. Compáralos con los de tu proveedor.", "Estas configurações são um palpite. Compare com as do seu provedor.", "Ces réglages sont une supposition. Comparez-les à ceux de votre fournisseur.", "Diese Einstellungen sind geraten. Vergleiche sie mit denen deines Anbieters.", "Queste impostazioni sono un'ipotesi. Confrontale con quelle del provider.";
INCOMING = "Incoming (IMAP)", "الوارد (IMAP)", "Entrada (IMAP)", "Entrada (IMAP)", "Réception (IMAP)", "Eingang (IMAP)", "In arrivo (IMAP)";
OUTGOING = "Outgoing (SMTP)", "الصادر (SMTP)", "Salida (SMTP)", "Saída (SMTP)", "Envoi (SMTP)", "Ausgang (SMTP)", "In uscita (SMTP)";
PORT = "Port", "المنفذ", "Puerto", "Porta", "Port", "Port", "Porta";
USER = "User name", "اسم المستخدم", "Usuario", "Usuário", "Identifiant", "Benutzername", "Nome utente";
SHARED = "Open a shared mailbox", "فتح صندوق بريد مشترك", "Abrir un buzón compartido", "Abrir uma caixa compartilhada", "Ouvrir une boîte partagée", "Freigegebenes Postfach öffnen", "Apri una casella condivisa";
SHARED_MORE = "For addresses like info@ that your company shares with you.", "لعناوين مثل info@ تشاركها شركتك معك.", "Para direcciones como info@ que tu empresa comparte contigo.", "Para endereços como info@ que sua empresa compartilha com você.", "Pour les adresses comme info@ que votre entreprise partage avec vous.", "Für Adressen wie info@, die deine Firma mit dir teilt.", "Per indirizzi come info@ che la tua azienda condivide con te.";

// Settings
T_ACCOUNTS = "Accounts", "الحسابات", "Cuentas", "Contas", "Comptes", "Konten", "Account";
T_LOOK = "Look", "المظهر", "Aspecto", "Aparência", "Apparence", "Aussehen", "Aspetto";
T_READING = "Reading and writing", "القراءة والكتابة", "Leer y escribir", "Ler e escrever", "Lire et écrire", "Lesen und Schreiben", "Lettura e scrittura";
T_SORTING = "Rules and labels", "القواعد والتصنيفات", "Reglas y etiquetas", "Regras e etiquetas", "Règles et libellés", "Regeln und Labels", "Regole ed etichette";
T_ABOUT = "About", "حول", "Acerca de", "Sobre", "À propos", "Über", "Informazioni";
LANGUAGE = "Language", "اللغة", "Idioma", "Idioma", "Langue", "Sprache", "Lingua";
AUTO_LANGUAGE = "Same as the system", "لغة النظام", "Como el sistema", "Igual ao sistema", "Comme le système", "Wie das System", "Come il sistema";
THEME = "Theme", "السمة", "Tema", "Tema", "Thème", "Design", "Tema";
AUTO = "Automatic", "تلقائي", "Automático", "Automático", "Automatique", "Automatisch", "Automatico";
LIGHT = "Light", "فاتح", "Claro", "Claro", "Clair", "Hell", "Chiaro";
DARK = "Dark", "داكن", "Oscuro", "Escuro", "Sombre", "Dunkel", "Scuro";
ACCENT = "Accent color", "اللون المميز", "Color de acento", "Cor de destaque", "Couleur d'accent", "Akzentfarbe", "Colore principale";
DENSITY = "Email list", "قائمة الرسائل", "Lista de correos", "Lista de e-mails", "Liste des e-mails", "E-Mail-Liste", "Elenco email";
ROOMY = "Roomy", "واسعة", "Amplia", "Espaçosa", "Aérée", "Geräumig", "Spaziosa";
COMPACT = "Compact", "متراصّة", "Compacta", "Compacta", "Compacte", "Kompakt", "Compatta";
FOCUS = "Sort the inbox into groups", "تقسيم الوارد إلى مجموعات", "Ordenar los recibidos en grupos", "Separar a entrada em grupos", "Trier la réception en groupes", "Posteingang in Gruppen sortieren", "Dividi la posta in gruppi";
FOCUS_MORE = "Real people first. Newsletters, receipts and notices get their own tabs.", "الأشخاص الحقيقيون أولًا، وللنشرات والفواتير والتنبيهات تبويباتها.", "Primero las personas. Boletines, recibos y avisos tienen su pestaña.", "Pessoas de verdade primeiro. Boletins, recibos e avisos têm suas abas.", "Les vraies personnes d'abord. Newsletters, reçus et avis ont leurs onglets.", "Echte Personen zuerst. Newsletter, Belege und Hinweise haben eigene Tabs.", "Prima le persone vere. Newsletter, ricevute e avvisi hanno le loro schede.";
PICTURES = "Always show pictures from the internet", "عرض صور الإنترنت دائمًا", "Mostrar siempre imágenes de internet", "Sempre mostrar imagens da internet", "Toujours afficher les images d'internet", "Bilder aus dem Internet immer zeigen", "Mostra sempre le immagini da internet";
PICTURES_MORE = "Known trackers are removed either way.", "تُزال أدوات التتبّع المعروفة في كل الأحوال.", "Los rastreadores conocidos se eliminan siempre.", "Rastreadores conhecidos são removidos sempre.", "Les traceurs connus sont supprimés dans tous les cas.", "Bekannte Tracker werden in jedem Fall entfernt.", "I tracciatori noti vengono rimossi comunque.";
UNDO_TIME = "Time to take back a sent email", "مهلة التراجع عن الإرسال", "Tiempo para recuperar un envío", "Tempo para desfazer o envio", "Délai pour annuler un envoi", "Zeit zum Zurückholen nach dem Senden", "Tempo per annullare un invio";
SECONDS = "{} seconds", "{} ثانية", "{} segundos", "{} segundos", "{} secondes", "{} Sekunden", "{} secondi";
OFF = "Off", "إيقاف", "No", "Desligado", "Désactivé", "Aus", "No";
FOLLOW_DEFAULT = "Reminder when nobody answers", "تذكير عند عدم وصول رد", "Aviso cuando nadie responde", "Aviso quando ninguém responder", "Rappel sans réponse", "Erinnerung, wenn keiner antwortet", "Promemoria se nessuno risponde";
FOLLOW_DEFAULT_MORE = "For every new email. You can change it while writing.", "لكل رسالة جديدة، ويمكنك تغييره أثناء الكتابة.", "Para cada correo nuevo. Puedes cambiarlo al escribir.", "Para cada novo e-mail. Você pode mudar ao escrever.", "Pour chaque nouvel e-mail. Vous pouvez le changer en écrivant.", "Für jede neue E-Mail. Beim Schreiben änderbar.", "Per ogni nuova email. Puoi cambiarlo mentre scrivi.";
KEEP = "Keep full emails on this computer", "الاحتفاظ بالرسائل كاملة على هذا الجهاز", "Guardar correos completos en este equipo", "Manter e-mails completos neste computador", "Garder les e-mails complets sur cet ordinateur", "Ganze E-Mails auf diesem Computer behalten", "Tieni le email complete su questo computer";
KEEP_MORE = "Older ones are listed too and open when you are online.", "تظهر الأقدم في القائمة أيضًا وتُفتح عند اتصالك بالإنترنت.", "Los más antiguos también aparecen y se abren con conexión.", "Os mais antigos também aparecem e abrem quando há conexão.", "Les plus anciens sont listés aussi et s'ouvrent en ligne.", "Ältere stehen auch in der Liste und öffnen sich mit Internet.", "Anche le più vecchie sono in elenco e si aprono quando sei online.";
DAYS = "{} days", "{} يومًا", "{} días", "{} dias", "{} jours", "{} Tage", "{} giorni";
ONE_YEAR = "One year", "سنة واحدة", "Un año", "Um ano", "Un an", "Ein Jahr", "Un anno";
EVERYTHING = "Everything", "كل شيء", "Todo", "Tudo", "Tout", "Alles", "Tutto";
NOTIFY = "Notifications", "الإشعارات", "Notificaciones", "Notificações", "Notifications", "Benachrichtigungen", "Notifiche";
NOTIFY_PEOPLE = "Only for emails from people", "لرسائل الأشخاص فقط", "Solo para correos de personas", "Só para e-mails de pessoas", "Seulement pour les e-mails de personnes", "Nur bei E-Mails von Personen", "Solo per le email delle persone";
TRY_NOTIFY = "Show a test notification", "عرض إشعار تجريبي", "Mostrar una notificación de prueba", "Mostrar uma notificação de teste", "Afficher une notification d'essai", "Testbenachrichtigung zeigen", "Mostra una notifica di prova";
TRY_MORE = "Nothing appears? Turn off Do Not Disturb, and allow Foldwing in your system's notification settings.", "لا يظهر شيء؟ أوقف وضع عدم الإزعاج، واسمح لتطبيق Foldwing في إعدادات الإشعارات بجهازك.", "¿No aparece nada? Desactiva No molestar y permite Foldwing en los ajustes de notificaciones del sistema.", "Nada aparece? Desative o Não perturbe e permita o Foldwing nas configurações de notificações do sistema.", "Rien n'apparaît ? Désactivez Ne pas déranger et autorisez Foldwing dans les réglages de notifications du système.", "Nichts zu sehen? Schalte Nicht stören aus und erlaube Foldwing in den Benachrichtigungseinstellungen deines Systems.", "Non appare nulla? Disattiva Non disturbare e consenti Foldwing nelle impostazioni delle notifiche del sistema.";
STAY = "Keep running when the window is closed", "الاستمرار بعد إغلاق النافذة", "Seguir activo al cerrar la ventana", "Continuar ao fechar a janela", "Rester actif fenêtre fermée", "Nach dem Schließen weiterlaufen", "Resta attivo a finestra chiusa";
STAY_MORE = "New mail, reminders and scheduled emails keep working. Quit from the icon near the clock.", "يستمر وصول البريد والتذكيرات والرسائل المجدولة. للخروج استخدم الأيقونة قرب الساعة.", "El correo, los avisos y los envíos programados siguen funcionando. Sal desde el icono junto al reloj.", "E-mails, avisos e envios agendados continuam. Para sair, use o ícone perto do relógio.", "Le courrier, les rappels et les envois programmés continuent. Quittez depuis l'icône près de l'horloge.", "Neue Mails, Erinnerungen und geplante E-Mails laufen weiter. Beenden über das Symbol bei der Uhr.", "Posta, promemoria e invii programmati continuano. Esci dall'icona vicino all'orologio.";
PROFILES = "Profiles", "الملفات الشخصية", "Perfiles", "Perfis", "Profils", "Profile", "Profili";
PROFILES_MORE = "Keep work and private mail apart. Each profile can have its own hours for notifications.", "افصل بريد العمل عن بريدك الخاص، ولكل ملف ساعات إشعاراته.", "Separa el correo de trabajo del privado. Cada perfil puede tener su horario de notificaciones.", "Separe o trabalho do pessoal. Cada perfil pode ter seu horário de notificações.", "Séparez travail et privé. Chaque profil peut avoir ses heures de notification.", "Trenne Arbeit und Privates. Jedes Profil kann eigene Zeiten für Benachrichtigungen haben.", "Separa lavoro e privato. Ogni profilo può avere i suoi orari per le notifiche.";
PROFILE = "Profile", "الملف الشخصي", "Perfil", "Perfil", "Profil", "Profil", "Profilo";
NAME = "Name", "الاسم", "Nombre", "Nome", "Nom", "Name", "Nome";
HOURS = "Notify only at these hours", "الإشعار في هذه الساعات فقط", "Notificar solo en este horario", "Notificar só neste horário", "Notifier seulement à ces heures", "Nur zu diesen Zeiten benachrichtigen", "Notifica solo in questi orari";
SIGNATURE = "Signature", "التوقيع", "Firma", "Assinatura", "Signature", "Signatur", "Firma";
AWAY = "Automatic replies", "الردود التلقائية", "Respuestas automáticas", "Respostas automáticas", "Réponses automatiques", "Automatische Antworten", "Risposte automatiche";
AWAY_IN = "To people in your company", "لزملائك في الشركة", "Para personas de tu empresa", "Para pessoas da sua empresa", "Aux personnes de votre entreprise", "An Personen in deiner Firma", "Alle persone della tua azienda";
AWAY_OUT = "To everyone else", "لغيرهم", "Para los demás", "Para os demais", "À tous les autres", "An alle anderen", "A tutti gli altri";
REMOVE_ACCOUNT = "Remove this account", "إزالة هذا الحساب", "Quitar esta cuenta", "Remover esta conta", "Retirer ce compte", "Dieses Konto entfernen", "Rimuovi questo account";
REMOVE_ACCOUNT_SURE = "This deletes its emails and password from this computer. Your mailbox online stays as it is.", "سيُحذف بريده وكلمة مروره من هذا الجهاز، ويبقى صندوق بريدك على الإنترنت كما هو.", "Borra sus correos y su contraseña de este equipo. Tu buzón en línea no cambia.", "Apaga os e-mails e a senha deste computador. Sua caixa on-line fica como está.", "Supprime ses e-mails et son mot de passe de cet ordinateur. Votre boîte en ligne ne change pas.", "Löscht E-Mails und Passwort von diesem Computer. Dein Postfach online bleibt, wie es ist.", "Elimina email e password da questo computer. La casella online resta com'è.";
SIGN_IN_AGAIN = "Sign in again", "تسجيل الدخول مجددًا", "Iniciar sesión de nuevo", "Entrar de novo", "Se reconnecter", "Erneut anmelden", "Accedi di nuovo";
RULES = "Rules", "القواعد", "Reglas", "Regras", "Règles", "Regeln", "Regole";
RULES_MORE = "Rules act on new emails as they arrive.", "تُطبَّق القواعد على الرسائل الجديدة عند وصولها.", "Las reglas actúan sobre los correos nuevos al llegar.", "As regras agem sobre os novos e-mails ao chegarem.", "Les règles agissent sur les nouveaux e-mails à leur arrivée.", "Regeln wirken auf neue E-Mails, sobald sie ankommen.", "Le regole agiscono sulle nuove email quando arrivano.";
NEW_RULE = "New rule", "قاعدة جديدة", "Nueva regla", "Nova regra", "Nouvelle règle", "Neue Regel", "Nuova regola";
RULE_IF = "If", "إذا كان", "Si", "Se", "Si", "Wenn", "Se";
RULE_HAS = "contains", "يحتوي على", "contiene", "contém", "contient", "enthält", "contiene";
RULE_THEN = "then", "فعندها", "entonces", "então", "alors", "dann", "allora";
TEXT = "Text", "النص", "Texto", "Texto", "Texte", "Text", "Testo";
NEW_LABEL = "New label", "تصنيف جديد", "Nueva etiqueta", "Nova etiqueta", "Nouveau libellé", "Neues Label", "Nuova etichetta";
NEW_PROFILE = "New profile", "ملف جديد", "Nuevo perfil", "Novo perfil", "Nouveau profil", "Neues Profil", "Nuovo profilo";
VERSION = "Version {}", "الإصدار {}", "Versión {}", "Versão {}", "Version {}", "Version {}", "Versione {}";
ABOUT_TEXT = "Free and open. No ads, no account with us, no server of ours.", "مجاني ومفتوح المصدر. بلا إعلانات، وبلا حساب لدينا، وبلا خادم لنا.", "Libre y abierto. Sin anuncios, sin cuenta con nosotros, sin servidor nuestro.", "Livre e aberto. Sem anúncios, sem conta conosco, sem servidor nosso.", "Libre et ouvert. Sans publicité, sans compte chez nous, sans serveur à nous.", "Frei und offen. Keine Werbung, kein Konto bei uns, kein Server von uns.", "Libero e aperto. Niente pubblicità, nessun account da noi, nessun nostro server.";
SOURCE = "Source code", "الشفرة المصدرية", "Código fuente", "Código-fonte", "Code source", "Quellcode", "Codice sorgente";
UPDATES = "Update Foldwing by itself", "تحديث Foldwing تلقائيًا", "Actualizar Foldwing automáticamente", "Atualizar o Foldwing automaticamente", "Mettre Foldwing à jour automatiquement", "Foldwing automatisch aktualisieren", "Aggiorna Foldwing automaticamente";
NEW_VERSION = "Foldwing {} is ready", "الإصدار {} من Foldwing جاهز", "Foldwing {} está listo", "O Foldwing {} está pronto", "Foldwing {} est prêt", "Foldwing {} ist da", "Foldwing {} è pronto";
UPDATE_NOW = "Update and restart", "تحديث وإعادة تشغيل", "Actualizar y reiniciar", "Atualizar e reiniciar", "Mettre à jour et redémarrer", "Aktualisieren und neu starten", "Aggiorna e riavvia";
OPEN_PAGE = "Open the download page", "فتح صفحة التنزيل", "Abrir la página de descarga", "Abrir a página de download", "Ouvrir la page de téléchargement", "Download-Seite öffnen", "Apri la pagina di download";
NO_UPDATE = "You have the newest version", "لديك أحدث إصدار", "Tienes la versión más reciente", "Você tem a versão mais recente", "Vous avez la dernière version", "Du hast die neueste Version", "Hai la versione più recente";
REGISTRATION = "Your company's own sign-in registration", "تسجيل الدخول الخاص بشركتك", "Registro de acceso propio de tu empresa", "Registro de login próprio da sua empresa", "Inscription de connexion de votre entreprise", "Eigene Anmelde-Registrierung deiner Firma", "Registrazione di accesso della tua azienda";
REGISTRATION_MORE = "For IT teams: a public client ID from Microsoft Entra. Never a client secret.", "لفرق التقنية: معرّف عميل عام من Microsoft Entra، وليس سرّ العميل أبدًا.", "Para equipos de TI: un ID de cliente público de Microsoft Entra. Nunca un secreto.", "Para equipes de TI: um ID de cliente público do Microsoft Entra. Nunca um segredo.", "Pour les équipes informatiques : un ID client public de Microsoft Entra. Jamais un secret.", "Für IT-Teams: eine öffentliche Client-ID aus Microsoft Entra. Nie ein Client-Geheimnis.", "Per i team IT: un ID client pubblico di Microsoft Entra. Mai un segreto.";
SHORTCUTS = "Keyboard shortcuts", "اختصارات لوحة المفاتيح", "Atajos de teclado", "Atalhos de teclado", "Raccourcis clavier", "Tastenkürzel", "Scorciatoie da tastiera";
K_MOVE = "Next and previous email", "الرسالة التالية والسابقة", "Correo siguiente y anterior", "Próximo e-mail e anterior", "E-mail suivant et précédent", "Nächste und vorherige E-Mail", "Email successiva e precedente";

// Notifications and the icon near the clock
N_FOLLOW = "No answer yet", "لم يصل رد بعد", "Aún sin respuesta", "Ainda sem resposta", "Toujours pas de réponse", "Noch keine Antwort", "Ancora nessuna risposta";
N_TRY = "New emails will show up like this.", "ستظهر الرسائل الجديدة هكذا.", "Así aparecerán los correos nuevos.", "Os novos e-mails vão aparecer assim.", "Les nouveaux e-mails s'afficheront ainsi.", "So erscheinen neue E-Mails.", "Le nuove email appariranno così.";
N_IGNORE = "Ignore", "تجاهل", "Ignorar", "Ignorar", "Ignorer", "Ignorieren", "Ignora";
N_COPY = "Copy code {}", "نسخ الرمز {}", "Copiar código {}", "Copiar código {}", "Copier le code {}", "Code {} kopieren", "Copia codice {}";
N_OPTIONS = "Options", "خيارات", "Opciones", "Opções", "Options", "Optionen", "Opzioni";
N_MANY = "{} new emails", "{} رسائل جديدة", "{} correos nuevos", "{} novos e-mails", "{} nouveaux e-mails", "{} neue E-Mails", "{} nuove email";
SHOW = "Open Foldwing", "فتح Foldwing", "Abrir Foldwing", "Abrir o Foldwing", "Ouvrir Foldwing", "Foldwing öffnen", "Apri Foldwing";
QUIT = "Quit", "خروج", "Salir", "Sair", "Quitter", "Beenden", "Esci";

// What can go wrong
E_UNKNOWN = "Something went wrong. Please try again.", "حدث خطأ. حاول مجددًا.", "Algo salió mal. Inténtalo de nuevo.", "Algo deu errado. Tente de novo.", "Un problème est survenu. Réessayez.", "Etwas ist schiefgelaufen. Versuche es nochmal.", "Qualcosa è andato storto. Riprova.";
E_OFFLINE = "No connection to the mail server. Foldwing keeps trying.", "لا اتصال بخادم البريد. سيواصل Foldwing المحاولة.", "Sin conexión con el servidor de correo. Foldwing seguirá intentándolo.", "Sem conexão com o servidor de e-mail. O Foldwing continua tentando.", "Pas de connexion au serveur de messagerie. Foldwing continue d'essayer.", "Keine Verbindung zum Mailserver. Foldwing versucht es weiter.", "Nessuna connessione al server di posta. Foldwing continua a provare.";
E_PASSWORD = "The server did not accept the user name or password.", "لم يقبل الخادم اسم المستخدم أو كلمة المرور.", "El servidor no aceptó el usuario o la contraseña.", "O servidor não aceitou o usuário ou a senha.", "Le serveur a refusé l'identifiant ou le mot de passe.", "Der Server hat Benutzername oder Passwort nicht angenommen.", "Il server non ha accettato nome utente o password.";
E_SMTP_PASSWORD = "Receiving works, but the outgoing server refused the password.", "الاستقبال يعمل، لكن خادم الإرسال رفض كلمة المرور.", "La recepción funciona, pero el servidor de salida rechazó la contraseña.", "O recebimento funciona, mas o servidor de saída recusou a senha.", "La réception fonctionne, mais le serveur d'envoi a refusé le mot de passe.", "Empfangen klappt, aber der Ausgangsserver hat das Passwort abgelehnt.", "La ricezione funziona, ma il server di uscita ha rifiutato la password.";
E_SMTP_OFFLINE = "The outgoing server does not answer. Check its name and port.", "خادم الإرسال لا يستجيب. تحقق من اسمه ومنفذه.", "El servidor de salida no responde. Revisa su nombre y puerto.", "O servidor de saída não responde. Confira o nome e a porta.", "Le serveur d'envoi ne répond pas. Vérifiez son nom et son port.", "Der Ausgangsserver antwortet nicht. Prüfe Name und Port.", "Il server di uscita non risponde. Controlla nome e porta.";
E_SIGN_IN = "Please sign in again.", "سجّل الدخول مجددًا.", "Inicia sesión de nuevo.", "Entre de novo.", "Veuillez vous reconnecter.", "Bitte melde dich erneut an.", "Accedi di nuovo.";
E_SIGN_IN_FAILED = "The sign-in did not work. Please try again.", "لم ينجح تسجيل الدخول. حاول مجددًا.", "No se pudo iniciar sesión. Inténtalo de nuevo.", "O login não funcionou. Tente de novo.", "La connexion a échoué. Réessayez.", "Die Anmeldung hat nicht geklappt. Versuche es nochmal.", "L'accesso non è riuscito. Riprova.";
E_ADMIN = "Your company's IT admin has to approve Foldwing once before you can sign in.", "يجب أن يوافق مسؤول التقنية في شركتك على Foldwing مرة واحدة قبل تسجيل دخولك.", "El administrador de TI de tu empresa debe aprobar Foldwing una vez antes de que puedas entrar.", "O administrador de TI da sua empresa precisa aprovar o Foldwing uma vez antes de você entrar.", "L'administrateur informatique de votre entreprise doit approuver Foldwing une fois avant votre connexion.", "Die IT deiner Firma muss Foldwing einmal genehmigen, bevor du dich anmelden kannst.", "L'amministratore IT della tua azienda deve approvare Foldwing una volta prima che tu possa accedere.";
E_REGISTRATION = "This sign-in is not set up in this version yet.", "تسجيل الدخول هذا غير مُعدّ في هذا الإصدار بعد.", "Este acceso aún no está configurado en esta versión.", "Este login ainda não está configurado nesta versão.", "Cette connexion n'est pas encore configurée dans cette version.", "Diese Anmeldung ist in dieser Version noch nicht eingerichtet.", "Questo accesso non è ancora configurato in questa versione.";
E_VAULT = "Your system's safe storage for passwords is locked or missing, and Foldwing keeps passwords nowhere else.", "خزنة كلمات المرور في نظامك مقفلة أو غير موجودة، ولا يحفظ Foldwing كلمات المرور في أي مكان آخر.", "El almacén seguro de contraseñas del sistema está bloqueado o falta, y Foldwing no las guarda en otro sitio.", "O cofre de senhas do sistema está bloqueado ou ausente, e o Foldwing não guarda senhas em outro lugar.", "Le coffre à mots de passe du système est verrouillé ou absent, et Foldwing ne les garde nulle part ailleurs.", "Der sichere Passwortspeicher deines Systems ist gesperrt oder fehlt, und Foldwing speichert Passwörter nirgendwo sonst.", "L'archivio sicuro delle password è bloccato o assente, e Foldwing non le conserva altrove.";
E_NOT_SAFE = "This server offers no protected connection, so Foldwing does not send your password to it.", "لا يوفر هذا الخادم اتصالًا محميًا، لذا لن يرسل Foldwing كلمة مرورك إليه.", "Este servidor no ofrece conexión protegida, así que Foldwing no le envía tu contraseña.", "Este servidor não oferece conexão protegida, então o Foldwing não envia sua senha.", "Ce serveur n'offre pas de connexion protégée, Foldwing ne lui envoie donc pas votre mot de passe.", "Dieser Server bietet keine geschützte Verbindung, darum sendet Foldwing ihm dein Passwort nicht.", "Questo server non offre una connessione protetta, quindi Foldwing non gli invia la password.";
E_CERTIFICATE = "The server could not prove who it is, so Foldwing did not connect.", "لم يتمكن الخادم من إثبات هويته، لذا لم يتصل Foldwing.", "El servidor no pudo demostrar quién es, así que Foldwing no se conectó.", "O servidor não conseguiu provar quem é, então o Foldwing não se conectou.", "Le serveur n'a pas pu prouver son identité, Foldwing ne s'est donc pas connecté.", "Der Server konnte seine Identität nicht beweisen, darum hat Foldwing sich nicht verbunden.", "Il server non ha potuto dimostrare chi è, quindi Foldwing non si è collegato.";
E_ADDRESS = "This email address is not complete.", "عنوان البريد هذا غير مكتمل.", "Esta dirección no está completa.", "Este endereço não está completo.", "Cette adresse e-mail est incomplète.", "Diese E-Mail-Adresse ist nicht vollständig.", "Questo indirizzo email non è completo.";
E_RECEIVER = "Add someone to send this to.", "أضف من سترسل إليه.", "Añade a quién enviarlo.", "Adicione para quem enviar.", "Ajoutez un destinataire.", "Füge jemanden hinzu, an den das gehen soll.", "Aggiungi un destinatario.";
E_REFUSED_RECEIVER = "The server says this address does not exist or does not accept the email.", "يقول الخادم إن هذا العنوان غير موجود أو لا يقبل الرسالة.", "El servidor dice que esta dirección no existe o no acepta el correo.", "O servidor diz que este endereço não existe ou não aceita o e-mail.", "Le serveur indique que cette adresse n'existe pas ou refuse l'e-mail.", "Der Server sagt, dass es diese Adresse nicht gibt oder sie die E-Mail nicht annimmt.", "Il server dice che questo indirizzo non esiste o non accetta l'email.";
E_BIG = "The files are too big for an email. The limit is 25 MB.", "الملفات أكبر من أن تُرسل بالبريد. الحد 25 ميغابايت.", "Los archivos son demasiado grandes. El límite es 25 MB.", "Os arquivos são grandes demais. O limite é 25 MB.", "Les fichiers sont trop volumineux. La limite est de 25 Mo.", "Die Dateien sind zu groß für eine E-Mail. Die Grenze ist 25 MB.", "I file sono troppo grandi. Il limite è 25 MB.";
E_REFUSED = "The mail server refused this.", "رفض خادم البريد هذا الطلب.", "El servidor de correo lo rechazó.", "O servidor de e-mail recusou.", "Le serveur de messagerie a refusé.", "Der Mailserver hat das abgelehnt.", "Il server di posta ha rifiutato.";
E_ACCESS = "You do not have access to this.", "ليس لديك إذن بالوصول إلى هذا.", "No tienes acceso a esto.", "Você não tem acesso a isto.", "Vous n'avez pas accès à ceci.", "Du hast darauf keinen Zugriff.", "Non hai accesso a questo.";
E_FOLDER = "This account has no folder for that.", "لا يوجد في هذا الحساب مجلد لذلك.", "Esta cuenta no tiene carpeta para eso.", "Esta conta não tem pasta para isso.", "Ce compte n'a pas de dossier pour cela.", "Dieses Konto hat dafür keinen Ordner.", "Questo account non ha una cartella per questo.";
E_OTHER_ACCOUNT = "An email can only move within its own account.", "لا يمكن نقل الرسالة إلا داخل حسابها.", "Un correo solo puede moverse dentro de su cuenta.", "Um e-mail só pode ser movido dentro da própria conta.", "Un e-mail ne peut être déplacé que dans son compte.", "Eine E-Mail kann nur innerhalb ihres Kontos verschoben werden.", "Un'email può spostarsi solo nel proprio account.";
E_FILE = "This file is not here. If you are offline, try again later.", "هذا الملف غير متوفر. إن كنت غير متصل فحاول لاحقًا.", "Este archivo no está aquí. Si no tienes conexión, inténtalo luego.", "Este arquivo não está aqui. Se estiver sem conexão, tente depois.", "Ce fichier n'est pas ici. Si vous êtes hors ligne, réessayez plus tard.", "Diese Datei ist nicht hier. Falls du offline bist, versuche es später.", "Questo file non è qui. Se sei offline, riprova più tardi.";
E_NOTIFY = "Notifications from Foldwing are turned off in your system's settings.", "إشعارات Foldwing متوقفة في إعدادات جهازك.", "Las notificaciones de Foldwing están desactivadas en los ajustes del sistema.", "As notificações do Foldwing estão desativadas nas configurações do sistema.", "Les notifications de Foldwing sont désactivées dans les réglages du système.", "Benachrichtigungen von Foldwing sind in den Systemeinstellungen ausgeschaltet.", "Le notifiche di Foldwing sono disattivate nelle impostazioni del sistema.";
E_WRITE = "The file could not be saved there.", "تعذّر حفظ الملف هناك.", "No se pudo guardar el archivo ahí.", "Não foi possível salvar o arquivo ali.", "Impossible d'enregistrer le fichier à cet endroit.", "Die Datei konnte dort nicht gespeichert werden.", "Impossibile salvare il file lì.";
E_LATE = "Too late, this email has already left.", "فات الأوان، غادرت الرسالة.", "Demasiado tarde, este correo ya salió.", "Tarde demais, este e-mail já saiu.", "Trop tard, cet e-mail est déjà parti.", "Zu spät, diese E-Mail ist schon unterwegs.", "Troppo tardi, l'email è già partita.";
E_UNSURE = "Foldwing stopped while sending this. Check your sent mail before you send it again.", "توقف Foldwing أثناء إرسال هذه الرسالة. راجع المرسلة قبل إعادة إرسالها.", "Foldwing se cerró mientras la enviaba. Revisa los enviados antes de repetir.", "O Foldwing parou durante o envio. Confira os enviados antes de reenviar.", "Foldwing s'est arrêté pendant l'envoi. Vérifiez vos envois avant de recommencer.", "Foldwing wurde beim Senden beendet. Prüfe die gesendeten E-Mails, bevor du es nochmal sendest.", "Foldwing si è fermato durante l'invio. Controlla gli inviati prima di riprovare.";
E_UPDATE = "The update could not be confirmed, so nothing was changed.", "تعذّر التحقق من التحديث، لذا لم يتغير شيء.", "No se pudo confirmar la actualización, así que no cambió nada.", "A atualização não pôde ser confirmada, então nada mudou.", "La mise à jour n'a pas pu être confirmée, rien n'a changé.", "Das Update konnte nicht bestätigt werden, es wurde nichts geändert.", "L'aggiornamento non è stato confermato, quindi nulla è cambiato.";
E_LAST_PROFILE = "One profile has to stay.", "يجب أن يبقى ملف واحد.", "Debe quedar un perfil.", "Um perfil precisa ficar.", "Un profil doit rester.", "Ein Profil muss bleiben.", "Deve restare un profilo.";
}
/// The sentence for a code of the engine.
pub fn error(code: &str, l: Lang) -> &'static str {
    match code {
        "offline" => E_OFFLINE,
        "password" => E_PASSWORD,
        "smtp-password" => E_SMTP_PASSWORD,
        "smtp-offline" => E_SMTP_OFFLINE,
        "sign-in" => E_SIGN_IN,
        "sign-in-failed" => E_SIGN_IN_FAILED,
        "needs-admin" => E_ADMIN,
        "no-registration" => E_REGISTRATION,
        "no-vault" => E_VAULT,
        "not-safe" => E_NOT_SAFE,
        "certificate" => E_CERTIFICATE,
        "bad-address" => E_ADDRESS,
        "no-receiver" => E_RECEIVER,
        "refused-receiver" => E_REFUSED_RECEIVER,
        "too-big" => E_BIG,
        "refused" => E_REFUSED,
        "no-access" => E_ACCESS,
        "no-folder" => E_FOLDER,
        "other-account" => E_OTHER_ACCOUNT,
        "no-file" => E_FILE,
        "no-write" => E_WRITE,
        "no-notify" => E_NOTIFY,
        "too-late" => E_LATE,
        "unsure" => E_UNSURE,
        "no-update" => E_UPDATE,
        "no-language" => E_LANGUAGE,
        "translate" => E_TRANSLATE,
        "tongue" => E_TONGUE,
        "last-profile" => E_LAST_PROFILE,
        _ => E_UNKNOWN,
    }
    .get(l)
}
#[test]
fn every_text_is_complete() {
    for (name, t) in EVERY {
        for (l, s) in Lang::ALL.iter().zip(t.0) {
            assert!(!s.trim().is_empty(), "{name} {l:?}");
            assert_eq!(s.matches("{}").count(), t.0[0].matches("{}").count(), "{name} {l:?}");
        }
    }
}
