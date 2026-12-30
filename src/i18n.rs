//! Idiomas do programa. Cada texto existe nos cinco idiomas na mesma linha da tabela;
//! um teste garante que nenhum ficou vazio.
//! Ordem das colunas: portugues, ingles, espanhol, frances, alemao.

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Lang {
    #[default]
    Pt,
    En,
    Es,
    Fr,
    De,
}

impl Lang {
    pub const ALL: [Lang; 5] = [Lang::Pt, Lang::En, Lang::Es, Lang::Fr, Lang::De];

    /// Codigo gravado no arquivo de configuracao.
    pub fn code(self) -> &'static str {
        match self {
            Lang::Pt => "pt",
            Lang::En => "en",
            Lang::Es => "es",
            Lang::Fr => "fr",
            Lang::De => "de",
        }
    }

    /// Nome do idioma escrito no proprio idioma.
    pub fn name(self) -> &'static str {
        match self {
            Lang::Pt => "Português",
            Lang::En => "English",
            Lang::Es => "Español",
            Lang::Fr => "Français",
            Lang::De => "Deutsch",
        }
    }

    pub fn from_code(text: &str) -> Option<Lang> {
        Lang::ALL.into_iter().find(|l| l.code() == text.trim().to_ascii_lowercase())
    }

    /// Entende nomes do Windows como "pt-BR", "en-US" ou "es_MX". Idioma desconhecido vira ingles.
    pub fn from_locale(locale: &str) -> Lang {
        let base = locale.split(['-', '_']).next().unwrap_or("");
        Lang::from_code(base).unwrap_or(Lang::En)
    }
}

macro_rules! texts {
    ($($key:ident => [$pt:expr, $en:expr, $es:expr, $fr:expr, $de:expr]),* $(,)?) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum S { $($key),* }
        const TABLE: &[[&str; 5]] = &[ $([$pt, $en, $es, $fr, $de]),* ];
    };
}

texts! {
    // Abas
    TabPanel => ["PAINEL", "PANEL", "PANEL", "PANNEAU", "PANEL"],
    TabSettings => ["AJUSTES", "SETTINGS", "AJUSTES", "RÉGLAGES", "ANPASSEN"],
    TabApps => ["APPS", "APPS", "APPS", "APPS", "APPS"],
    TabSupport => ["APOIAR", "SUPPORT", "APOYAR", "SOUTENIR", "SPENDEN"],
    TabContact => ["CONTATO", "CONTACT", "CONTACTO", "CONTACT", "KONTAKT"],
    // Estado
    StNoVideo => ["SEM VÍDEO", "NO VIDEO", "SIN VÍDEO", "SANS VIDÉO", "KEIN VIDEO"],
    StPlaying => ["REPRODUZINDO", "PLAYING", "REPRODUCIENDO", "LECTURE", "WIEDERGABE"],
    StPaused => ["PAUSADO", "PAUSED", "EN PAUSA", "EN PAUSE", "PAUSIERT"],
    PauseManual => ["por você", "by you", "por ti", "par vous", "durch Sie"],
    PauseLocked => ["tela bloqueada", "screen locked", "pantalla bloqueada", "écran verrouillé", "Bildschirm gesperrt"],
    PauseDisplayOff => ["monitor desligado", "display off", "monitor apagado", "écran éteint", "Monitor aus"],
    PauseBattery => ["na bateria", "on battery", "con batería", "sur batterie", "im Akkubetrieb"],
    PauseCovered => ["janela maximizada", "maximized window", "ventana maximizada", "fenêtre maximisée", "maximiertes Fenster"],
    // Painel
    DropHint => [
        "Arraste um vídeo ou GIF para esta janela",
        "Drag a video or GIF into this window",
        "Arrastra un vídeo o GIF a esta ventana",
        "Glissez une vidéo ou un GIF dans cette fenêtre",
        "Ziehen Sie ein Video oder GIF in dieses Fenster"
    ],
    BtnChoose => ["ESCOLHER VÍDEO", "CHOOSE VIDEO", "ELEGIR VÍDEO", "CHOISIR UNE VIDÉO", "VIDEO WÄHLEN"],
    BtnPause => ["PAUSAR", "PAUSE", "PAUSAR", "PAUSE", "PAUSE"],
    BtnResume => ["CONTINUAR", "RESUME", "CONTINUAR", "REPRENDRE", "WEITER"],
    BtnRemove => ["REMOVER", "REMOVE", "QUITAR", "RETIRER", "ENTFERNEN"],
    SoundOff => ["SOM: OFF", "SOUND: OFF", "SONIDO: OFF", "SON : OFF", "TON: AUS"],
    SoundOn => ["SOM: ON", "SOUND: ON", "SONIDO: ON", "SON : ON", "TON: AN"],
    SecFit => ["AJUSTE NA TELA", "SCREEN FIT", "AJUSTE EN PANTALLA", "AJUSTEMENT", "BILDANPASSUNG"],
    FitCover => ["Preencher", "Fill", "Rellenar", "Remplir", "Füllen"],
    FitContain => ["Mostrar inteiro", "Show whole", "Mostrar entero", "Image entière", "Ganz anzeigen"],
    FitStretch => ["Esticar", "Stretch", "Estirar", "Étirer", "Strecken"],
    FitHint => [
        "Ideal: 16:9 (sem cortes nem bordas)",
        "Best: 16:9 (no crop, no bars)",
        "Ideal: 16:9 (sin cortes ni bordes)",
        "Idéal : 16:9 (sans coupe ni bords)",
        "Ideal: 16:9 (ohne Schnitt/Ränder)"
    ],
    FitMore => [
        "Mais vídeos: motionbgs.com",
        "More videos: motionbgs.com",
        "Más vídeos: motionbgs.com",
        "Vidéos : motionbgs.com",
        "Videos: motionbgs.com"
    ],
    SecRecent => ["MEUS VÍDEOS", "MY VIDEOS", "MIS VÍDEOS", "MES VIDÉOS", "MEINE VIDEOS"],
    RecentEmpty => [
        "Os vídeos usados aparecem aqui.",
        "Videos you use appear here.",
        "Los vídeos usados aparecen aquí.",
        "Vos vidéos récentes apparaissent ici.",
        "Zuletzt genutzte Videos erscheinen hier."
    ],
    SecRotate => ["TROCA AUTOMÁTICA", "AUTO ROTATION", "CAMBIO AUTOMÁTICO", "CHANGEMENT AUTO", "AUTOMATISCHER WECHSEL"],
    PickFolder => ["Escolher pasta", "Choose folder", "Elegir carpeta", "Choisir dossier", "Ordner wählen"],
    NoFolder => ["usa Meus vídeos", "uses My videos", "usa Mis vídeos", "utilise Mes vidéos", "nutzt Meine Videos"],
    No => ["Não", "No", "No", "Non", "Aus"],
    SecOptions => ["OPÇÕES", "OPTIONS", "OPCIONES", "OPTIONS", "OPTIONEN"],
    OptCovered => [
        "Pausar com janela maximizada",
        "Pause when a window is maximized",
        "Pausar con ventana maximizada",
        "Pause si fenêtre maximisée",
        "Pause bei maximiertem Fenster"
    ],
    OptBattery => ["Pausar na bateria", "Pause on battery", "Pausar con batería", "Pause sur batterie", "Im Akkubetrieb pausieren"],
    OptAutostart => ["Iniciar com o Windows", "Start with Windows", "Iniciar con Windows", "Démarrer avec Windows", "Mit Windows starten"],
    OptUpdates => [
        "Avisar sobre versão nova",
        "Notify about new versions",
        "Avisar de nueva versión",
        "Prévenir des nouvelles versions",
        "Über neue Version informieren"
    ],
    // Rodape
    CreatedBy => ["Criado por", "Created by", "Creado por", "Créé par", "Erstellt von"],
    BtnSite => ["Meu site", "My website", "Mi sitio", "Mon site", "Meine Website"],
    BtnDiag => ["Diagnóstico", "Diagnostics", "Diagnóstico", "Diagnostic", "Diagnose"],
    BtnDownload => ["Baixar versão {}", "Download version {}", "Descargar versión {}", "Télécharger la v. {}", "Version {} laden"],
    FooterPromo => [
        "Ligue seu PC de qualquer lugar",
        "Turn on your PC from anywhere",
        "Enciende tu PC desde cualquier lugar",
        "Allumez votre PC de n'importe où",
        "Schalten Sie Ihren PC von überall ein"
    ],
    // Apoiar
    SupTitle => [
        "Gostou? O VideoDesk é gratuito.",
        "Like it? VideoDesk is free.",
        "¿Te gusta? VideoDesk es gratis.",
        "Il vous plaît ? VideoDesk est gratuit.",
        "Gefällt es Ihnen? VideoDesk ist kostenlos."
    ],
    SupSub => [
        "Apoie o criador com qualquer valor: PIX (Brasil) ou PayPal (qualquer país).",
        "Support the creator with any amount: PIX (Brazil) or PayPal (anywhere).",
        "Apoya al creador con cualquier monto: PIX (Brasil) o PayPal (cualquier país).",
        "Soutenez le créateur, quel que soit le montant : PIX (Brésil) ou PayPal (partout).",
        "Unterstützen Sie den Entwickler mit jedem Betrag: PIX (Brasilien) oder PayPal (weltweit)."
    ],
    SupPixName => ["PIX (Brasil)", "PIX (Brazil)", "PIX (Brasil)", "PIX (Brésil)", "PIX (Brasilien)"],
    SupPixHint => [
        "Aponte a câmera do app do banco",
        "Scan with your bank app",
        "Apunta la cámara de tu app del banco",
        "Scannez avec l'appli de votre banque",
        "Mit der Banking-App scannen"
    ],
    SupPaypalHint => [
        "Aponte a câmera ou abra o link",
        "Scan with your camera or open the link",
        "Escanea con la cámara o abre el enlace",
        "Scannez ou ouvrez le lien",
        "Mit der Kamera scannen oder Link öffnen"
    ],
    CopyPixKey => ["Copiar chave PIX", "Copy PIX key", "Copiar clave PIX", "Copier la clé PIX", "PIX-Schlüssel kopieren"],
    CopyPixCode => ["Copia e cola", "Copy & paste code", "Copiar código", "Copier le code", "Code kopieren"],
    OpenPaypal => ["Abrir PayPal", "Open PayPal", "Abrir PayPal", "Ouvrir PayPal", "PayPal öffnen"],
    CopyLink => ["Copiar link", "Copy link", "Copiar enlace", "Copier le lien", "Link kopieren"],
    Copied => ["Copiado ✓", "Copied ✓", "Copiado ✓", "Copié ✓", "Kopiert ✓"],
    SupFoot => [
        "Obrigado por ajudar o VideoDesk a continuar evoluindo!",
        "Thank you for helping VideoDesk keep improving!",
        "¡Gracias por ayudar a que VideoDesk siga mejorando!",
        "Merci d'aider VideoDesk à continuer d'évoluer !",
        "Danke, dass Sie die Weiterentwicklung von VideoDesk unterstützen!"
    ],
    // Contato
    ContactTitle => [
        "Achou um problema ou tem uma ideia?",
        "Found a problem or have an idea?",
        "¿Encontraste un problema o tienes una idea?",
        "Un problème ou une idée ?",
        "Problem gefunden oder eine Idee?"
    ],
    ContactSub => [
        "Relate um bug ou sugira uma melhoria. Sua mensagem ajuda o VideoDesk a evoluir.",
        "Report a bug or suggest an improvement. Your message helps VideoDesk grow.",
        "Informa de un error o sugiere una mejora. Tu mensaje ayuda a mejorar VideoDesk.",
        "Signalez un bug ou proposez une amélioration. Votre message fait avancer VideoDesk.",
        "Melden Sie einen Fehler oder schlagen Sie etwas vor. Ihre Nachricht hilft VideoDesk."
    ],
    BtnGmail => [
        "Escrever pelo Gmail (no navegador)",
        "Write with Gmail (in the browser)",
        "Escribir con Gmail (en el navegador)",
        "Écrire avec Gmail (dans le navigateur)",
        "Mit Gmail schreiben (im Browser)"
    ],
    BtnMailApp => ["Programa de e-mail", "Email app", "Programa de correo", "Application e-mail", "E-Mail-Programm"],
    BtnCopyEmail => ["Copiar e-mail", "Copy email", "Copiar correo", "Copier l'e-mail", "E-Mail kopieren"],
    BtnGithub => ["Relatar no GitHub", "Report on GitHub", "Informar en GitHub", "Signaler sur GitHub", "Auf GitHub melden"],
    ContactHint => [
        "Se for um erro, conte o que você fez e anexe o texto do botão Diagnóstico.",
        "If it is an error, say what you did and attach the text from the Diagnostics button.",
        "Si es un error, cuenta qué hiciste y adjunta el texto del botón Diagnóstico.",
        "S'il s'agit d'une erreur, dites ce que vous avez fait et joignez le texte du bouton Diagnostic.",
        "Bei einem Fehler: Beschreiben Sie Ihre Schritte und hängen Sie den Text der Schaltfläche Diagnose an."
    ],
    // Apps do criador
    AppsTitle => [
        "Outros apps do criador",
        "More apps by the creator",
        "Más apps del creador",
        "Autres applis du créateur",
        "Weitere Apps des Entwicklers"
    ],
    AppsSub => [
        "Projetos de Ezequiel Schuster. Os links abrem no seu navegador.",
        "Projects by Ezequiel Schuster. Links open in your browser.",
        "Proyectos de Ezequiel Schuster. Los enlaces se abren en tu navegador.",
        "Projets d'Ezequiel Schuster. Les liens s'ouvrent dans votre navigateur.",
        "Projekte von Ezequiel Schuster. Links öffnen sich im Browser."
    ],
    LigueLine => [
        "Ligue seu PC pelo celular",
        "Turn on your PC from your phone",
        "Enciende tu PC desde el móvil",
        "Allumez votre PC depuis votre téléphone",
        "Schalten Sie Ihren PC per Smartphone ein"
    ],
    LigueNote => [
        "Pelo celular ou navegador, na hora ou em horário marcado. Sem abrir porta no roteador e sem IP público.",
        "From your phone or browser, right now or at a scheduled time. No router port forwarding, no public IP.",
        "Desde el móvil o el navegador, al instante o a la hora programada. Sin abrir puertos ni IP pública.",
        "Depuis votre téléphone ou navigateur, tout de suite ou à l'heure programmée. Sans port ouvert ni IP publique.",
        "Per Smartphone oder Browser, sofort oder zur geplanten Zeit. Ohne Port-Freigabe und ohne öffentliche IP."
    ],
    JarvisLine => [
        "Assistente de voz offline",
        "Offline voice assistant",
        "Asistente de voz sin conexión",
        "Assistant vocal hors ligne",
        "Offline-Sprachassistent"
    ],
    JarvisNote => [
        "Em Rust e em português. Roda no seu PC, sem API paga e sem enviar sua voz para a nuvem.",
        "Written in Rust, in Portuguese. Runs on your PC, with no paid API and no voice sent to the cloud.",
        "En Rust y en portugués. Funciona en tu PC, sin API de pago y sin enviar tu voz a la nube.",
        "En Rust et en portugais. Fonctionne sur votre PC, sans API payante ni voix envoyée au cloud.",
        "In Rust, auf Portugiesisch. Läuft auf Ihrem PC, ohne kostenpflichtige API und ohne Cloud."
    ],
    BtnOpenSite => ["Abrir site", "Open website", "Abrir sitio", "Ouvrir le site", "Website öffnen"],
    BtnOpenGithub => ["Ver no GitHub", "View on GitHub", "Ver en GitHub", "Voir sur GitHub", "Auf GitHub ansehen"],
    AppsAll => [
        "Ver todos os projetos no GitHub",
        "See all projects on GitHub",
        "Ver todos los proyectos en GitHub",
        "Voir tous les projets sur GitHub",
        "Alle Projekte auf GitHub ansehen"
    ],
    // Ajustes
    SetLang => ["IDIOMA", "LANGUAGE", "IDIOMA", "LANGUE", "SPRACHE"],
    LangAuto => ["Automático", "Automatic", "Automático", "Automatique", "Automatisch"],
    SetTheme => ["TEMA", "THEME", "TEMA", "THÈME", "DESIGN"],
    ThemeDark => ["Escuro", "Dark", "Oscuro", "Sombre", "Dunkel"],
    ThemeBlack => ["Preto", "Black", "Negro", "Noir", "Schwarz"],
    ThemeLight => ["Claro", "Light", "Claro", "Clair", "Hell"],
    SetAccent => ["COR DE DESTAQUE", "ACCENT COLOR", "COLOR DE ÉNFASIS", "COULEUR D'ACCENT", "AKZENTFARBE"],
    AccentCustom => ["Outra cor...", "Other color...", "Otro color...", "Autre couleur...", "Andere Farbe..."],
    ResetColors => ["Restaurar padrão", "Restore default", "Restaurar valores", "Rétablir par défaut", "Standard wiederherstellen"],
    SetNews => ["NOVIDADES", "NEWS", "NOVEDADES", "NOUVEAUTÉS", "NEUIGKEITEN"],
    OptNews => [
        "Mostrar novidades do criador após atualizar",
        "Show creator news after updating",
        "Mostrar novedades del creador tras actualizar",
        "Afficher les nouveautés après une mise à jour",
        "Neuigkeiten des Entwicklers nach Updates zeigen"
    ],
    SetNote => [
        "As mudanças valem na hora e ficam salvas.",
        "Changes apply instantly and are saved.",
        "Los cambios se aplican al instante y se guardan.",
        "Les changements s'appliquent tout de suite et sont enregistrés.",
        "Änderungen gelten sofort und werden gespeichert."
    ],
    // Cartao de novidades (aparece uma vez depois de atualizar)
    NewsBadge => [
        "NOVIDADE DO CRIADOR",
        "NEWS FROM THE CREATOR",
        "NOVEDAD DEL CREADOR",
        "NOUVEAUTÉ DU CRÉATEUR",
        "NEUES VOM ENTWICKLER"
    ],
    NewsText => [
        "Novo projeto do criador: agora você também pode ligar seu PC de qualquer lugar, pelo celular.",
        "New project from the creator: now you can also turn on your PC from anywhere, using your phone.",
        "Nuevo proyecto del creador: ahora también puedes encender tu PC desde cualquier lugar, con el móvil.",
        "Nouveau projet du créateur : vous pouvez aussi allumer votre PC de n'importe où, depuis votre téléphone.",
        "Neues Projekt des Entwicklers: Jetzt können Sie Ihren PC auch von überall per Smartphone einschalten."
    ],
    NewsOpen => ["Conhecer", "Check it out", "Conocer", "Découvrir", "Ansehen"],
    NewsApps => ["Ver apps do criador", "Creator's apps", "Apps del creador", "Applis du créateur", "Apps des Entwicklers"],
    NewsClose => ["Fechar", "Close", "Cerrar", "Fermer", "Schließen"],
    NewsNever => ["Não mostrar novamente", "Don't show again", "No mostrar de nuevo", "Ne plus afficher", "Nicht mehr anzeigen"],
    // Menu da bandeja e dica
    MenuOpen => ["Abrir o VideoDesk", "Open VideoDesk", "Abrir VideoDesk", "Ouvrir VideoDesk", "VideoDesk öffnen"],
    MenuChoose => ["Escolher vídeo...", "Choose video...", "Elegir vídeo...", "Choisir une vidéo...", "Video wählen..."],
    MenuPause => ["Pausar", "Pause", "Pausar", "Pause", "Pause"],
    MenuResume => ["Continuar", "Resume", "Continuar", "Reprendre", "Fortsetzen"],
    MenuNext => [
        "Próximo vídeo da pasta",
        "Next video in folder",
        "Siguiente vídeo de la carpeta",
        "Vidéo suivante du dossier",
        "Nächstes Video im Ordner"
    ],
    MenuSound => ["Som ligado", "Sound on", "Sonido activado", "Son activé", "Ton an"],
    MenuContact => [
        "Relatar problema ou sugerir...",
        "Report a problem or suggest...",
        "Informar de un problema o sugerir...",
        "Signaler un problème ou suggérer...",
        "Problem melden oder vorschlagen..."
    ],
    MenuLog => ["Abrir diagnóstico", "Open diagnostics", "Abrir diagnóstico", "Ouvrir le diagnostic", "Diagnose öffnen"],
    MenuExit => ["Sair", "Exit", "Salir", "Quitter", "Beenden"],
    TipBy => [
        "VideoDesk - por Ezequiel Schuster",
        "VideoDesk - by Ezequiel Schuster",
        "VideoDesk - por Ezequiel Schuster",
        "VideoDesk - par Ezequiel Schuster",
        "VideoDesk - von Ezequiel Schuster"
    ],
    TipPaused => ["VideoDesk - pausado: {}", "VideoDesk - paused: {}", "VideoDesk - en pausa: {}", "VideoDesk - en pause : {}", "VideoDesk - pausiert: {}"],
    // Mensagens
    ErrNotFound => [
        "O vídeo não foi encontrado:\n{}",
        "The video was not found:\n{}",
        "No se encontró el vídeo:\n{}",
        "La vidéo est introuvable :\n{}",
        "Das Video wurde nicht gefunden:\n{}"
    ],
    ErrOpen => [
        "Não foi possível abrir o vídeo.\n\n{}",
        "The video could not be opened.\n\n{}",
        "No se pudo abrir el vídeo.\n\n{}",
        "Impossible d'ouvrir la vidéo.\n\n{}",
        "Das Video konnte nicht geöffnet werden.\n\n{}"
    ],
    ErrFolderEmpty => [
        "Essa pasta não tem vídeos nem GIFs.",
        "This folder has no videos or GIFs.",
        "Esta carpeta no tiene vídeos ni GIF.",
        "Ce dossier ne contient ni vidéos ni GIF.",
        "Dieser Ordner enthält keine Videos oder GIFs."
    ],
    ErrNotAccepted => [
        "Este tipo de arquivo não é aceito. Use MP4 ou GIF.",
        "This file type is not supported. Use MP4 or GIF.",
        "Este tipo de archivo no es compatible. Usa MP4 o GIF.",
        "Ce type de fichier n'est pas pris en charge. Utilisez MP4 ou GIF.",
        "Dieser Dateityp wird nicht unterstützt. Verwenden Sie MP4 oder GIF."
    ],
    ErrNoDecode => [
        "O Windows não conseguiu decodificar a imagem deste vídeo.\n\nUse um MP4 com codec H.264.",
        "Windows could not decode the picture of this video.\n\nUse an MP4 with the H.264 codec.",
        "Windows no pudo decodificar la imagen de este vídeo.\n\nUsa un MP4 con códec H.264.",
        "Windows n'a pas pu décoder l'image de cette vidéo.\n\nUtilisez un MP4 avec le codec H.264.",
        "Windows konnte das Bild dieses Videos nicht dekodieren.\n\nVerwenden Sie ein MP4 mit H.264-Codec."
    ],
    ErrPlay => [
        "Este vídeo não pôde ser reproduzido (código 0x{}).\n\nUse um arquivo MP4 com codec H.264. Vídeos H.265/HEVC precisam da extensão HEVC da Microsoft Store.",
        "This video could not be played (code 0x{}).\n\nUse an MP4 file with the H.264 codec. H.265/HEVC videos need the HEVC extension from the Microsoft Store.",
        "Este vídeo no se pudo reproducir (código 0x{}).\n\nUsa un archivo MP4 con códec H.264. Los vídeos H.265/HEVC necesitan la extensión HEVC de Microsoft Store.",
        "Cette vidéo n'a pas pu être lue (code 0x{}).\n\nUtilisez un fichier MP4 avec le codec H.264. Les vidéos H.265/HEVC nécessitent l'extension HEVC du Microsoft Store.",
        "Dieses Video konnte nicht abgespielt werden (Code 0x{}).\n\nVerwenden Sie eine MP4-Datei mit H.264-Codec. H.265/HEVC-Videos benötigen die HEVC-Erweiterung aus dem Microsoft Store."
    ],
    ErrNoMedia => [
        "O recurso de mídia do Windows não está disponível.\n\nNas edições N do Windows, instale o \"Media Feature Pack\" em Recursos opcionais.",
        "The Windows media feature is not available.\n\nOn Windows N editions, install the \"Media Feature Pack\" in Optional features.",
        "La función multimedia de Windows no está disponible.\n\nEn las ediciones N de Windows, instala el \"Media Feature Pack\" en Características opcionales.",
        "La fonctionnalité multimédia de Windows n'est pas disponible.\n\nSur les éditions N de Windows, installez le « Media Feature Pack » dans Fonctionnalités facultatives.",
        "Die Windows-Medienfunktion ist nicht verfügbar.\n\nBei Windows-N-Editionen installieren Sie das „Media Feature Pack“ unter Optionale Features."
    ],
    NotifyTitle => [
        "VideoDesk tem versão nova",
        "A new VideoDesk version is available",
        "Hay una nueva versión de VideoDesk",
        "Nouvelle version de VideoDesk",
        "Neue VideoDesk-Version verfügbar"
    ],
    NotifyText => [
        "A versão {} já pode ser baixada. Clique para abrir.",
        "Version {} is ready to download. Click to open.",
        "La versión {} ya se puede descargar. Haz clic para abrir.",
        "La version {} est disponible. Cliquez pour ouvrir.",
        "Version {} steht zum Download bereit. Zum Öffnen klicken."
    ],
    DlgVideo => [
        "Escolha o vídeo da área de trabalho",
        "Choose the desktop video",
        "Elige el vídeo del escritorio",
        "Choisissez la vidéo du bureau",
        "Video für den Desktop wählen"
    ],
    DlgFolder => ["Escolha a pasta: todos os vídeos dela vão para Meus vídeos", "Choose a folder: all its videos go to My videos", "Elige una carpeta: todos sus vídeos van a Mis vídeos", "Choisissez un dossier : toutes ses vidéos vont dans Mes vidéos", "Ordner wählen: alle Videos kommen zu Meine Videos"],
    FilterVideos => [
        "Vídeos e GIFs (mp4, gif, m4v, mov, wmv, avi, mkv, webm)",
        "Videos and GIFs (mp4, gif, m4v, mov, wmv, avi, mkv, webm)",
        "Vídeos y GIF (mp4, gif, m4v, mov, wmv, avi, mkv, webm)",
        "Vidéos et GIF (mp4, gif, m4v, mov, wmv, avi, mkv, webm)",
        "Videos und GIFs (mp4, gif, m4v, mov, wmv, avi, mkv, webm)"
    ],
    FilterAll => ["Todos os arquivos", "All files", "Todos los archivos", "Tous les fichiers", "Alle Dateien"],
    MailSubject => [
        "VideoDesk {} - bug ou sugestão",
        "VideoDesk {} - bug or suggestion",
        "VideoDesk {} - error o sugerencia",
        "VideoDesk {} - bug ou suggestion",
        "VideoDesk {} - Fehler oder Vorschlag"
    ],
    MailBody => [
        "Escreva aqui o problema ou a ideia:\r\n\r\n\r\nVersão: {}\r\nWindows build: {}\r\n",
        "Write the problem or idea here:\r\n\r\n\r\nVersion: {}\r\nWindows build: {}\r\n",
        "Escribe aquí el problema o la idea:\r\n\r\n\r\nVersión: {}\r\nWindows build: {}\r\n",
        "Décrivez ici le problème ou l'idée :\r\n\r\n\r\nVersion : {}\r\nWindows build : {}\r\n",
        "Beschreiben Sie hier das Problem oder die Idee:\r\n\r\n\r\nVersion: {}\r\nWindows-Build: {}\r\n"
    ],
}

pub fn t(lang: Lang, key: S) -> &'static str {
    TABLE[key as usize][lang as usize]
}

/// Troca cada `{}` do texto, em ordem, pelos argumentos.
pub fn fmt(template: &str, args: &[&str]) -> String {
    let mut out = String::new();
    let mut rest = template;
    for arg in args {
        let Some((head, tail)) = rest.split_once("{}") else { break };
        out += head;
        out += arg;
        rest = tail;
    }
    out + rest
}

/// Quebra o texto em linhas de no maximo `max` caracteres, sem cortar palavras.
pub fn wrap(text: &str, max: usize) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for word in text.split_whitespace() {
        match lines.last_mut() {
            Some(line) if line.chars().count() + 1 + word.chars().count() <= max => {
                line.push(' ');
                line.push_str(word);
            }
            _ => lines.push(word.to_string()),
        }
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_text_is_empty_and_placeholders_match_across_languages() {
        for (i, row) in TABLE.iter().enumerate() {
            let slots = row[0].matches("{}").count();
            for (l, text) in row.iter().enumerate() {
                assert!(!text.trim().is_empty(), "texto {i} vazio no idioma {l}");
                assert_eq!(text.matches("{}").count(), slots, "texto {i} idioma {l}: {{}} diferente");
            }
        }
    }

    /// O cartao de apps tem espaco para 4 linhas de descricao.
    #[test]
    fn app_descriptions_fit_the_cards() {
        for lang in Lang::ALL {
            for key in [S::LigueNote, S::JarvisNote] {
                let lines = wrap(t(lang, key), 42);
                assert!(lines.len() <= 4, "{lang:?} {key:?}: {} linhas", lines.len());
            }
        }
    }

    #[test]
    fn locale_names_map_to_languages() {
        assert_eq!(Lang::from_locale("pt-BR"), Lang::Pt);
        assert_eq!(Lang::from_locale("pt-PT"), Lang::Pt);
        assert_eq!(Lang::from_locale("en-US"), Lang::En);
        assert_eq!(Lang::from_locale("es_MX"), Lang::Es);
        assert_eq!(Lang::from_locale("FR-ca"), Lang::Fr);
        assert_eq!(Lang::from_locale("de-AT"), Lang::De);
        assert_eq!(Lang::from_locale("ja-JP"), Lang::En);
        assert_eq!(Lang::from_locale(""), Lang::En);
    }

    #[test]
    fn language_codes_round_trip() {
        for l in Lang::ALL {
            assert_eq!(Lang::from_code(l.code()), Some(l));
        }
        assert_eq!(Lang::from_code("auto"), None);
    }

    #[test]
    fn placeholders_are_filled_in_order() {
        assert_eq!(fmt("v{} build {}", &["1.6.0", "26100"]), "v1.6.0 build 26100");
        assert_eq!(fmt("sem marcador", &["x"]), "sem marcador");
        assert_eq!(fmt("{} e {}", &["a"]), "a e {}");
        assert_eq!(fmt(t(Lang::En, S::BtnDownload), &["1.6.0"]), "Download version 1.6.0");
    }

    #[test]
    fn wrapping_keeps_words_whole() {
        let lines = wrap("um dois três quatro cinco", 10);
        assert_eq!(lines, ["um dois", "três", "quatro", "cinco"]);
        assert!(lines.iter().all(|l| l.chars().count() <= 10));
        assert!(wrap("", 10).is_empty());
    }
}
