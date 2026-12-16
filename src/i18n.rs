//! English, Italian and French for every screen of the launcher.
//!
//! The English text doubles as the lookup key, so a key that has no
//! translation yet still shows something sensible instead of a blank label.

use egui::{Color32, Rect, Rounding, Stroke, Vec2};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    En,
    It,
    Fr,
}

impl Lang {
    pub const ALL: [Lang; 3] = [Lang::En, Lang::It, Lang::Fr];

    pub fn code(self) -> &'static str {
        match self {
            Lang::En => "en",
            Lang::It => "it",
            Lang::Fr => "fr",
        }
    }

    pub fn from_code(code: &str) -> Lang {
        match code.trim().to_ascii_lowercase().as_str() {
            "it" | "italiano" | "italian" => Lang::It,
            "fr" | "francais" | "français" | "french" => Lang::Fr,
            _ => Lang::En,
        }
    }

    /// Name of the language, written in that language.
    pub fn label(self) -> &'static str {
        match self {
            Lang::En => "English",
            Lang::It => "Italiano",
            Lang::Fr => "Français",
        }
    }
}

/// Translate one UI string. `key` is the English wording.
pub fn tr(lang: Lang, key: &'static str) -> &'static str {
    match lang {
        Lang::En => key,
        Lang::It => italian(key),
        Lang::Fr => french(key),
    }
}

fn italian(key: &'static str) -> &'static str {
    match key {
        // Pages
        "Home" => "Home",
        "Mods & Packs" => "Mod e pacchetti",
        "Downloads" => "Download",
        "Console" => "Console",
        "Friends and chat" => "Amici e chat",
        "Sign in to add friends and chat" => "Accedi per aggiungere amici e chattare",
        "Settings" => "Impostazioni",
        "Your instances, ready to launch" => "Le tue istanze, pronte da avviare",
        "Discover and install from Modrinth" => "Scopri e installa da Modrinth",
        "Content installed by this launcher" => "Contenuti installati da questo launcher",
        "Live launcher and game output" => "Output del launcher e del gioco",
        "Chat with your friends in real time" => "Chatta con i tuoi amici in tempo reale",
        "Memory, Java, fast launch and account" => "Memoria, Java, avvio rapido e account",
        // Server
        "Server" => "Server",
        "Host a Minecraft server from this PC" => "Ospita un server Minecraft da questo PC",
        "Paper server" => "Server Paper",
        "Running" => "In esecuzione",
        "Stopped" => "Fermo",
        "A Paper server that the launcher downloads, starts and stops for you." => {
            "Un server Paper che il launcher scarica, avvia e ferma per te."
        }
        "Installed build: {}" => "Build installata: {}",
        "Join at {}" => "Entra con {}",
        "Address copied" => "Indirizzo copiato",
        "Start it, then friends can join with your address." => {
            "Avvialo, poi gli amici potranno entrare con il tuo indirizzo."
        }
        "Start" => "Avvia",
        "Stop" => "Ferma",
        "Server setup" => "Configurazione del server",
        "Minecraft version" => "Versione di Minecraft",
        "Install / update" => "Installa / aggiorna",
        "Install server" => "Installa server",
        "Paper is installed from the official PaperMC API." => {
            "Paper viene scaricato dall'API ufficiale di PaperMC."
        }
        "Port" => "Porta",
        "Max players" => "Giocatori massimi",
        "MOTD" => "MOTD",
        "Online mode (Mojang accounts only)" => "Online mode (solo account Mojang)",
        "Turn online mode off only if you know what you are doing; cracked clients can join when it is off." => {
            "Disattiva l'online mode solo se sai cosa stai facendo: con l'opzione spenta possono entrare anche client non originali."
        }
        "SERVER LOG" => "LOG DEL SERVER",
        "The server output will appear here." => "L'output del server apparirà qui.",
        "For internet access, forward the port on your router or use a tunnel such as playit.gg." => {
            "Per l'accesso da internet apri la porta sul router o usa un tunnel come playit.gg."
        }
        "Stop the server first" => "Prima ferma il server",
        "Choose a Minecraft version" => "Scegli una versione di Minecraft",
        "Install the server first" => "Prima installa il server",
        "Server setup failed: {}" => "Configurazione del server non riuscita: {}",
        "Server started" => "Server avviato",
        "Could not start the server" => "Impossibile avviare il server",
        "Stopping the server…" => "Arresto del server…",
        "PUBLIC ACCESS · PLAYIT.GG" => "ACCESSO PUBBLICO · PLAYIT.GG",
        "Online" => "Online",
        "Offline" => "Offline",
        "Share this server with friends in other cities, without opening ports on your router." => {
            "Condividi il server con amici in altre città, senza aprire porte sul router."
        }
        "Install playit.gg" => "Installa playit.gg",
        "Open playit.gg" => "Apri playit.gg",
        "Agent secret" => "Secret dell'agente",
        "Secret saved" => "Secret salvato",
        "Get a secret" => "Ottieni un secret",
        "Close public access" => "Chiudi accesso pubblico",
        "Open to the internet" => "Apri su internet",
        "Create an agent on playit.gg, copy its secret and paste it here." => {
            "Crea un agente su playit.gg, copia il suo secret e incollalo qui."
        }
        "On playit.gg create a Minecraft Java (TCP) tunnel pointing to 127.0.0.1:{}." => {
            "Su playit.gg crea un tunnel Minecraft Java (TCP) verso 127.0.0.1:{}."
        }
        "Paste your playit agent secret first" => "Prima incolla il secret dell'agente playit",
        "Install playit.gg first" => "Prima installa playit.gg",
        "Connecting to playit.gg…" => "Connessione a playit.gg…",
        "playit.gg started" => "playit.gg avviato",
        "playit.gg failed: {}" => "playit.gg non riuscito: {}",
        "playit.gg stopped" => "playit.gg fermato",
        "Connected; create a Minecraft tunnel on playit.gg" => {
            "Connesso; crea un tunnel Minecraft su playit.gg"
        }
        // Home
        "ONLINE" => "ONLINE",
        "OFFLINE" => "OFFLINE",
        "START GAME" => "AVVIA GIOCO",
        "LAUNCH" => "AVVIA",
        "STOP GAME" => "FERMA GIOCO",
        "PREPARING…" => "PREPARAZIONE…",
        "LAUNCHING…" => "AVVIO…",
        "VERSION" => "VERSIONE",
        "MODS" => "MOD",
        "MEMORY" => "MEMORIA",
        "Allocated to Minecraft" => "Assegnata a Minecraft",
        "FAST LAUNCH" => "AVVIO RAPIDO",
        "On" => "Sì",
        "Off" => "No",
        "Folder" => "Cartella",
        "Configure" => "Configura",
        "Launch failed" => "Avvio non riuscito",
        "STARTING MINECRAFT" => "AVVIO DI MINECRAFT",
        "Preparing files" => "Preparazione dei file",
        "Starting the game" => "Avvio del gioco",
        "Almost there" => "Ci siamo quasi",
        "Waiting for the game window" => "In attesa del gioco",
        "Something went wrong" => "Qualcosa è andato storto",
        "Getting ready" => "Preparazione",
        "SIGN IN TO LOAD YOUR SKIN" => "ACCEDI PER LA TUA SKIN",
        "Good morning!" => "Buongiorno!",
        "Time to play!" => "È ora di giocare!",
        "Welcome back!" => "Bentornato!",
        "Ready to adventure?" => "Pronto per l'avventura?",
        "Noxil Launcher awaits!" => "Noxil Launcher ti aspetta!",
        "Have fun!" => "Divertiti!",
        // Account
        "Not signed in" => "Non connesso",
        "Microsoft · Online" => "Microsoft · Online",
        "Click to sign in" => "Clicca per accedere",
        "Sign in" => "Accedi",
        "Sign out" => "Esci",
        "Signed in" => "Accesso effettuato",
        "Signed out" => "Disconnesso",
        "Account" => "Account",
        "Copy code" => "Copia codice",
        "Try again" => "Riprova",
        "SKIN PREVIEW UNAVAILABLE" => "SKIN NON DISPONIBILE",
        // Mods
        "Mods" => "Mod",
        "Modpacks" => "Modpack",
        "Resource packs" => "Texture pack",
        "Shaders" => "Shader",
        "Search Modrinth…" => "Cerca su Modrinth…",
        "Installed" => "Installati",
        "Searching Modrinth…" => "Ricerca su Modrinth…",
        "Type to search the live Modrinth catalogue" => {
            "Scrivi per cercare nel catalogo live di Modrinth"
        }
        "LIVE" => "LIVE",
        "downloads" => "download",
        "Install" => "Installa",
        "{} mods on disk" => "{} mod su disco",
        "only" => "solo",
        "builds" => "build",
        "Live from Modrinth" => "Live da Modrinth",
        "results" => "risultati",
        "{} installed" => "{} installati",
        "Refresh" => "Aggiorna",
        "Open folder" => "Apri cartella",
        "Nothing installed in this instance yet. Install one from Modrinth." => {
            "Ancora nulla installato in questa istanza. Installane uno da Modrinth."
        }
        "Disable" => "Disattiva",
        "Enable" => "Attiva",
        "Delete" => "Elimina",
        "Confirm" => "Conferma",
        "Cancel" => "Annulla",
        // Downloads
        "{} files" => "{} file",
        "Clear" => "Svuota",
        "Nothing installed yet. Everything you add from Mods & Packs shows up here." => {
            "Ancora niente installato. Tutto ciò che aggiungi da Mod e pacchetti appare qui."
        }
        // Console
        "{} lines" => "{} righe",
        "Copy" => "Copia",
        "Console copied" => "Console copiata",
        // Settings
        "Performance" => "Prestazioni",
        "Fast launch" => "Avvio rapido",
        "Fast launch enabled" => "Avvio rapido attivato",
        "Fast launch disabled" => "Avvio rapido disattivato",
        "Reuses the cached classpath so Play skips file checks and starts almost instantly." => {
            "Riusa il classpath in cache: il gioco salta i controlli dei file e parte quasi subito."
        }
        "Prepare fast launch" => "Prepara avvio rapido",
        "Memory" => "Memoria",
        "Java path (empty = bundled/system)" => "Percorso Java (vuoto = incluso/sistema)",
        "Java path" => "Percorso Java",
        "Background" => "Sfondo",
        "Background image" => "Immagine di sfondo",
        "Crop / zoom" => "Ritaglio / zoom",
        "Horizontal framing" => "Inquadratura orizzontale",
        "Vertical framing" => "Inquadratura verticale",
        "Focal point" => "Punto focale",
        "Top left" => "In alto a sinistra",
        "Center" => "Centro",
        "Bottom right" => "In basso a destra",
        "PNG, JPEG, animated GIF or MP4 video · drag & drop supported" => "PNG, JPEG, GIF animate o video MP4 · supportato il trascinamento",
        "Only PNG, JPEG, GIF or MP4 files are supported" => "Sono supportati solo PNG, JPEG, GIF o MP4",
        "Preparing video background…" => "Preparazione dello sfondo video…",
        "Could not decode this video. Install FFmpeg and try again." => "Impossibile decodificare il video. Installa FFmpeg e riprova.",
        "Default black" => "Nero predefinito",
        "PNG, JPEG or GIF. GIFs animate." => "PNG, JPEG o GIF. Le GIF si animano.",
        "Christmas theme" => "Tema natalizio",
        "Merry Christmas" => "Buon Natale",
        "Snow, frost and festive colours across the launcher." => {
            "Neve, brina e colori festosi in tutto il launcher."
        }
        "Enable Christmas theme" => "Attiva il tema natalizio",
        "Snow falls while the theme is on. Turn it off anytime." => {
            "La neve cade mentre il tema è attivo. Puoi disattivarlo quando vuoi."
        }
        "Choose image…" => "Scegli immagine…",
        "Reset" => "Ripristina",
        ".. up" => ".. su",
        "Only PNG, JPEG or GIF images are supported" => {
            "Sono supportate solo immagini PNG, JPEG o GIF"
        }
        "That image could not be opened" => "Impossibile aprire quell'immagine",
        "Background updated" => "Sfondo aggiornato",
        "Double click a picture to use it" => "Doppio clic su un'immagine per usarla",
        "Drop an image to set it as background" => {
            "Rilascia un'immagine per usarla come sfondo"
        }
        "Background reset" => "Sfondo ripristinato",
        "Data folder" => "Cartella dati",
        // Configure instance
        "Configure instance" => "Configura istanza",
        "Back" => "Indietro",
        "Name" => "Nome",
        "Version" => "Versione",
        "Renderer" => "Renderer",
        "Default" => "Predefinito",
        "Save" => "Salva",
        "Content" => "Contenuti",
        "Instance saved" => "Istanza salvata",
        "The Noxil 1.8.9 jar and Argentum with its dependencies are installed on Play." => {
            "Il jar Noxil 1.8.9 e Argentum con le sue dipendenze vengono installati all'avvio."
        }
        "The Noxil 26.3 jar and Sodium, Lithium, Krypton with their dependencies are installed on Play." => {
            "Il jar Noxil 26.3 e Sodium, Lithium, Krypton con le loro dipendenze vengono installati all'avvio."
        }
        // Instances
        "Close" => "Chiudi",
        "Choose an instance" => "Scegli un'istanza",
        "{} mods" => "{} mod",
        "Active" => "Attiva",
        "+ New instance" => "+ Nuova istanza",
        "Selected {}" => "Selezionata {}",
        "Pick a name and version, then Save" => "Scegli nome e versione, poi Salva",
        // Sign in
        "Sign in with Microsoft" => "Accedi con Microsoft",
        "Open this page and enter the code" => "Apri questa pagina e inserisci il codice",
        "Requesting a device code…" => "Richiesta del codice in corso…",
        // Session and friends backend
        "Friends server" => "Server amici",
        "Where friend lists, requests and chat are sent. Leave empty for the built-in server." => {
            "Dove vengono inviate lista amici, richieste e chat. Lascia vuoto per il server predefinito."
        }
        "Apply" => "Applica",
        "Friends server updated" => "Server amici aggiornato",
        "Session refresh failed" => "Aggiornamento della sessione non riuscito",
        "Signed out" => "Disconnesso",
        "Open logs" => "Apri log",
        "Copy launch log" => "Copia log di avvio",
        "Launch log copied" => "Log di avvio copiato",
        // Friends
        "Add friend" => "Aggiungi amico",
        "Send request" => "Invia richiesta",
        "Request sent to {}" => "Richiesta inviata a {}",
        "Request not sent: {}" => "Richiesta non inviata: {}",
        "Friend list: {}" => "Lista amici: {}",
        "Pending requests" => "Richieste in sospeso",
        "Accept" => "Accetta",
        "Decline" => "Rifiuta",
        "Friend accepted" => "Amico accettato",
        "Accept failed: {}" => "Accettazione fallita: {}",
        "FRIENDS" => "AMICI",
        "No friends yet. Add one above." => "Nessun amico. Aggiungine uno qui sopra.",
        "Select a friend to start chatting" => "Seleziona un amico per iniziare a chattare",
        "Chat with {}" => "Chat con {}",
        "Write a message..." => "Scrivi un messaggio...",
        "Send" => "Invia",
        "now" => "ora",
        "New friend request" => "Nuova richiesta di amicizia",
        "Friend request accepted" => "Richiesta di amicizia accettata",
        // Misc
        "Minecraft closed" => "Minecraft chiuso",
        "Renderer: {}" => "Renderer: {}",
        "Language" => "Lingua",
        // Mod Guard & Crash Doctor
        "Fix duplicates" => "Correggi duplicati",
        "Keeps the newest copy and disables the extras" => {
            "Mantiene la copia più recente e disattiva le altre"
        }
        "Scan" => "Analizza",
        "Details" => "Dettagli",
        "Hide" => "Nascondi",
        "Disable" => "Disattiva",
        "Disable mod" => "Disattiva mod",
        "Open mods folder" => "Apri cartella mod",
        "No duplicate, missing or wrong-version mods found." => {
            "Nessuna mod duplicata, mancante o per un'altra versione."
        }
        "No crash report found" => "Nessun crash report trovato",
        "Open report" => "Apri report",
        "Copy diagnosis" => "Copia diagnosi",
        "Dismiss" => "Ignora",
        "Check now" => "Controlla ora",
        "Likely culprit" => "Probabile colpevole",
        "Mod Guard fixed {} file(s)" => "Mod Guard ha sistemato {} file",
        "Mod guard scan complete" => "Analisi Mod Guard completata",
        "Disabled {}" => "Disattivata {}",
        "Mod Guard: {} issue(s) — open Mods" => {
            "Mod Guard: {} problemi — apri Mod"
        }
        // Invite sheet
        "Invite friends" => "Invita amici",
        "Copies a ready invite and sends it to your friends" => {
            "Copia un invito pronto e lo invia ai tuoi amici"
        }
        "READY TO SEND" => "PRONTO DA INVIARE",
        "FRIENDS ONLINE" => "AMICI ONLINE",
        "Copy invite" => "Copia invito",
        "Copy IP" => "Copia IP",
        "Send to all" => "Invia a tutti",
        "Invite copied" => "Invito copiato",
        "Invite sent" => "Invito inviato",
        "Sign in to invite your friends from here." => {
            "Accedi per invitare i tuoi amici da qui."
        }
        "No friends in the list yet: copy the invite and send it yourself." => {
            "Nessun amico in lista: copia l'invito e invialo tu."
        }
        "Start the playit.gg tunnel on the Server page for an internet address." => {
            "Avvia il tunnel playit.gg nella pagina Server per un indirizzo internet."
        }
        // Server packs
        "SERVER PACK · OPTIONAL" => "PACK DEL SERVER · OPZIONALE",
        "Paste a link to a .zip pack: your friend's launcher will download the mods, create the instance and join." => {
            "Incolla un link a un pack .zip: il launcher del tuo amico scarica le mod, crea l'istanza ed entra."
        }
        "Save pack" => "Salva pack",
        "Install a pack instead" => "Installa un pack",
        "Pack saved: {}" => "Pack salvato: {}",
        "Pack saved to {}" => "Pack salvato in {}",
        "Open packs folder" => "Apri cartella pack",
        "Pack installed: {}" => "Pack installato: {}",
        "Pack ready: start Minecraft when you want to play" => {
            "Pack pronto: avvia Minecraft quando vuoi giocare"
        }
        "Repairing incompatible or missing mods automatically; press Play again when it finishes." => {
            "Riparo automaticamente le mod mancanti o incompatibili; premi Play di nuovo quando ha finito."
        }
        "Pack failed: {}" => "Pack non riuscito: {}",
        "Install a server pack" => "Installa un pack del server",
        "Paste the invite your friend sent you, or a link to a .zip pack. The launcher downloads the mods, creates the instance and starts Minecraft." => {
            "Incolla l'invito che ti ha mandato il tuo amico, o un link a un pack .zip. Il launcher scarica le mod, crea l'istanza e avvia Minecraft."
        }
        "Install & play" => "Installa e gioca",
        "Choose file…" => "Scegli file…",
        "A pack is a normal .zip with pack.json and a mods folder: \"Save pack\" on the invite sheet creates it." => {
            "Un pack è un normale .zip con pack.json e una cartella mods: lo crea \"Salva pack\" nella schermata inviti."
        }
        "Paste a link or choose a pack file" => "Incolla un link o scegli un file pack",
        // Server content & admin
        "SERVER CONTENT" => "CONTENUTI DEL SERVER",
        "Drop plugins, mods and resource packs in the server folder, or install them from a link." => {
            "Metti plugin, mod e texture pack nella cartella del server, oppure installali da un link."
        }
        "Plugins (Paper)" => "Plugin (Paper)",
        "https://…/file.jar" => "https://…/file.jar",
        "PLAYERS · OP & BAN" => "GIOCATORI · OP & BAN",
        "Changes apply instantly" => "Le modifiche sono immediate",
        "Saved for the next start" => "Salvate per il prossimo avvio",
        "Type a nickname, then choose what to do. Works while the server is running and when it is stopped." => {
            "Scrivi un nickname e scegli cosa fare. Funziona sia a server acceso sia spento."
        }
        "Player name" => "Nome giocatore",
        "OP" => "OP",
        "De-op" => "Togli OP",
        "Ban" => "Banna",
        "Unban" => "Sbanna",
        "Operators" => "Operatori",
        "Banned" => "Bannati",
        "none" => "nessuno",
        "Paste a download link" => "Incolla un link di download",
        "Write a player name" => "Scrivi il nome di un giocatore",
        "Saved: {}" => "Salvato: {}",
        "Sent: {}" => "Inviato: {}",
        "Send server mods & packs with the invite" => {
            "Invia mod e pack del server con l'invito"
        }
        "Install server mods or packs from a link to include them" => {
            "Installa mod o pack del server da un link per includerli"
        }
        "{} files inside the invite" => "{} file dentro l'invito",
        "Copy pack code" => "Copia codice pack",
        "Pack code copied" => "Codice pack copiato",
        "in the invite" => "nell'invito",
        "local only" => "solo locale",
        "Nothing installed for this kind yet." => "Non hai ancora installato nulla di questo tipo.",
        "From file…" => "Da file…",
        "Added {}" => "Aggiunto {}",
        "Removed {}" => "Rimosso {}",
        "ONLINE NOW" => "ONLINE ORA",
        "nobody yet" => "ancora nessuno",
        "Join by invite" => "Entra con invito",
        "Minecraft server" => "Server Minecraft",
        "Plugins" => "Plugin",
        "A Minecraft server that the launcher downloads, starts and stops for you. Paper when it exists, otherwise the official vanilla server." => {
            "Un server Minecraft che il launcher scarica, avvia e ferma per te. Paper quando esiste, altrimenti il server vanilla ufficiale."
        }
        "Server jars come from PaperMC or Mojang, picked for the version above." => {
            "I jar del server arrivano da PaperMC o Mojang, scelti per la versione qui sopra."
        }
        "INSTALL FROM MODRINTH" => "INSTALLA DA MODRINTH",
        "Search by name, or leave empty" => "Cerca per nome, o lascia vuoto",
        "Nothing on Modrinth for {} yet" => "Niente su Modrinth per {} per ora",
        "Modrinth: {}" => "Modrinth: {}",
        "Installed {}" => "Installato {}",
        "Install failed: {}" => "Installazione fallita: {}",
        "for {}" => "per {}",
        "Downloading…" => "Scarico…",
        "Backup" => "Backup",
        "Backup started — see Console" => "Backup avviato — vedi Console",
        "Join by invite" => "Entra con invito",
        "server side only" => "solo lato server",
        "Paste a friend's invite and play on their server" => {
            "Incolla l'invito di un amico e gioca sul suo server"
        }
        // Guard page
        "Guard" => "Protezione",
        "Antivirus for mods and automatic crash fixes" => {
            "Antivirus per le mod e correzione automatica dei crash"
        }
        "MOD ANTIVIRUS" => "ANTIVIRUS MOD",
        "CRASH FIX" => "CORREZIONE CRASH",
        "Scanning every jar..." => "Scansione dei jar...",
        "{} mods checked, no threat found" => "{} mod controllate, nessuna minaccia",
        "{} of {} mods flagged" => "{} mod su {} segnalate",
        "Reads every jar of {} and looks for programs, token theft and remote code." => {
            "Legge ogni jar di {} e cerca programmi, furto di token e codice remoto."
        }
        "Reads the last crash of {} and offers the fix." => {
            "Legge l'ultimo crash di {} e propone la soluzione."
        }
        "Scan now" => "Scansiona ora",
        "Quarantine all" => "Metti tutto in quarantena",
        "Quarantine" => "Quarantena",
        "Nothing dangerous: every installed mod looks like a normal mod." => {
            "Niente di pericoloso: ogni mod installata sembra normale."
        }
        "{} files in quarantine" => "{} file in quarantena",
        "Open quarantine" => "Apri quarantena",
        "Open mods folder" => "Apri cartella mod",
        "Open report" => "Apri report",
        "Copy diagnosis" => "Copia diagnosi",
        "Fix: {}" => "Soluzione: {}",
        "Raise RAM to {} MB" => "Porta la RAM a {} MB",
        "Fix duplicate mods" => "Correggi mod duplicate",
        "Find {} on Modrinth" => "Cerca {} su Modrinth",
        "Disable {}" => "Disabilita {}",
        "Quarantined {}" => "{} messa in quarantena",
        "Memory raised to {} MB" => "Memoria portata a {} MB",
        "Disabled {}" => "{} disabilitata",
        "Check now" => "Controlla ora",
        // Crash Fixes screen
        "Crash Fixes" => "Crash Fixes",
        "Every crash and every fix applied, with time and instance" => {
            "Ogni crash e ogni fix applicata, con data ora precisa e istanza"
        }
        "CRASH FIXES" => "CRASH FIXES",
        "Everything the launcher has seen and repaired. Precise time and instance for each." => {
            "Tutto ciò che il launcher ha visto e riparato. Data ora precisa e istanza per ognuno."
        }
        "Clear history" => "Cancella storico",
        "All" => "Tutti",
        "Fixes applied" => "Fix applicate",
        "No fix" => "Senza fix",
        "Crash reports" => "Report di crash",
        "No crashes recorded yet. When something goes wrong, it shows up here with any fix applied." => {
            "Nessun crash registrato. Quando qualcosa va storto, appare qui con le fix applicate."
        }
        "Instance: {}" => "Istanza: {}",
        "crash at {}" => "crash alle {}",
        "Check again" => "Controlla di nuovo",
        "Auto-fix: install {}" => "Auto-fix: installa {}",
        "Auto-fix: update {}" => "Auto-fix: aggiorna {}",
        "No fix applied yet" => "Nessuna fix applicata",
        "MOD REPORTS · EVERY INSTANCE" => "REPORT MOD · OGNI ISTANZA",
        "Scan every instance" => "Scansiona ogni istanza",
        "Scanning every instance..." => "Scansione di ogni istanza...",
        "No mods in any instance." => "Nessuna mod in nessuna istanza.",
        // Home, rail and launcher status
        "Play" => "Avvia il gioco",
        "PLAY" => "AVVIA",
        "PROFILES" => "PROFILI",
        "EXPLORE" => "ESPLORA",
        "CHAT" => "CHAT",
        "LOOKS" => "SKIN",
        "SERVERS" => "SERVER",
        "STORE" => "NEGOZIO",
        "SETTINGS" => "IMPOSTAZIONI",
        "FRIENDS" => "AMICI",
        "LATEST NEWS" => "ULTIME NOTIZIE",
        "No friends yet" => "Nessun amico per ora",
        "Find friends" => "Trova amici",
        "No servers yet" => "Nessun server per ora",
        "Add a server" => "Aggiungi un server",
        "No news yet" => "Nessuna notizia per ora",
        "In Game" => "In gioco",
        "In Launcher" => "Nel launcher",
        "Away" => "Assente",
        "Ready" => "Pronto",
        "Launching" => "Avvio in corso",
        "Launching…" => "Avvio in corso…",
        "Ready to play" => "Pronto a giocare",
        "Stop" => "Ferma",
        "Launch failed" => "Avvio non riuscito",
        "Welcome back" => "Bentornato",
        "Applying skin to your account…" => "Applico la skin al tuo account…",
        "Skin applied to your account" => "Skin applicata al tuo account",
        "Skin uploaded to your Minecraft account" => "Skin caricata sul tuo account Minecraft",
        "Skin saved locally; uploading to your Minecraft account…" => {
            "Skin salvata in locale; caricamento sul tuo account Minecraft…"
        }
        "Skin saved locally. Sign in to upload it to your account." => {
            "Skin salvata in locale. Accedi per caricarla sul tuo account."
        }
        "Skin is active locally, but account upload failed: {}" => {
            "Skin attiva in locale, ma il caricamento sull'account non è riuscito: {}"
        }
        "Could not update the account skin" => "Impossibile aggiornare la skin dell'account",
        "Uploading also changes the skin on your Minecraft account." => {
            "Caricandola cambi anche la skin del tuo account Minecraft."
        }
        _ => key,
    }
}

/// French.

fn french(key: &'static str) -> &'static str {
    match key {
        // Pages
        "Home" => "Accueil",
        "Mods & Packs" => "Mods et packs",
        "Downloads" => "Téléchargements",
        "Console" => "Console",
        "Friends and chat" => "Amis et chat",
        "Sign in to add friends and chat" => "Connectez-vous pour ajouter des amis et discuter",
        "Settings" => "Paramètres",
        "Your instances, ready to launch" => "Vos instances, prêtes à lancer",
        "Discover and install from Modrinth" => "Découvrez et installez depuis Modrinth",
        "Content installed by this launcher" => "Contenu installé par ce launcher",
        "Live launcher and game output" => "Sortie du launcher et du jeu",
        "Chat with your friends in real time" => "Discutez avec vos amis en temps réel",
        "Memory, Java, fast launch and account" => {
            "Mémoire, Java, lancement rapide et compte"
        }
        // Home
        "ONLINE" => "EN LIGNE",
        "OFFLINE" => "HORS LIGNE",
        "START GAME" => "LANCER LE JEU",
        "LAUNCH" => "LANCER",
        "STOP GAME" => "ARRÊTER LE JEU",
        "PREPARING…" => "PRÉPARATION…",
        "LAUNCHING…" => "LANCEMENT…",
        "VERSION" => "VERSION",
        "MODS" => "MODS",
        "MEMORY" => "MÉMOIRE",
        "Allocated to Minecraft" => "Allouée à Minecraft",
        "FAST LAUNCH" => "LANCEMENT RAPIDE",
        "On" => "Oui",
        "Off" => "Non",
        "Folder" => "Dossier",
        "Configure" => "Configurer",
        "Launch failed" => "Échec du lancement",
        "STARTING MINECRAFT" => "DÉMARRAGE DE MINECRAFT",
        "Preparing files" => "Préparation des fichiers",
        "Starting the game" => "Démarrage du jeu",
        "Almost there" => "Presque prêt",
        "Waiting for the game window" => "En attente du jeu",
        "Something went wrong" => "Une erreur est survenue",
        "Getting ready" => "Préparation",
        "SIGN IN TO LOAD YOUR SKIN" => "CONNECTEZ-VOUS POUR VOTRE SKIN",
        "Good morning!" => "Bonjour !",
        "Time to play!" => "C'est l'heure de jouer !",
        "Welcome back!" => "Bon retour !",
        "Ready to adventure?" => "Prêt pour l'aventure ?",
        "Noxil Launcher awaits!" => "Noxil Launcher vous attend !",
        "Have fun!" => "Amusez-vous !",
        // Account
        "Not signed in" => "Non connecté",
        "Microsoft · Online" => "Microsoft · En ligne",
        "Click to sign in" => "Cliquez pour vous connecter",
        "Sign in" => "Se connecter",
        "Sign out" => "Se déconnecter",
        "Signed in" => "Connecté",
        "Signed out" => "Déconnecté",
        "Account" => "Compte",
        "Copy code" => "Copier le code",
        "Try again" => "Réessayer",
        "SKIN PREVIEW UNAVAILABLE" => "APERÇU DE SKIN INDISPONIBLE",
        // Mods
        "Mods" => "Mods",
        "Modpacks" => "Modpacks",
        "Resource packs" => "Packs de ressources",
        "Shaders" => "Shaders",
        "Search Modrinth…" => "Rechercher sur Modrinth…",
        "Installed" => "Installés",
        "Searching Modrinth…" => "Recherche sur Modrinth…",
        "Type to search the live Modrinth catalogue" => {
            "Tapez pour chercher dans le catalogue live Modrinth"
        }
        "LIVE" => "LIVE",
        "downloads" => "téléchargements",
        "Install" => "Installer",
        "{} mods on disk" => "{} mods sur le disque",
        "only" => "uniquement",
        "builds" => "builds",
        "Live from Modrinth" => "Live depuis Modrinth",
        "results" => "résultats",
        "{} installed" => "{} installés",
        "Refresh" => "Rafraîchir",
        "Open folder" => "Ouvrir le dossier",
        "Nothing installed in this instance yet. Install one from Modrinth." => {
            "Rien d'installé dans cette instance. Installez-en un depuis Modrinth."
        }
        "Disable" => "Désactiver",
        "Enable" => "Activer",
        "Delete" => "Supprimer",
        "Confirm" => "Confirmer",
        "Cancel" => "Annuler",
        // Downloads
        "{} files" => "{} fichiers",
        "Clear" => "Vider",
        "Nothing installed yet. Everything you add from Mods & Packs shows up here." => {
            "Rien d'installé. Tout ce que vous ajoutez depuis Mods et packs apparaît ici."
        }
        // Console
        "{} lines" => "{} lignes",
        "Copy" => "Copier",
        "Console copied" => "Console copiée",
        // Settings
        "Performance" => "Performances",
        "Fast launch" => "Lancement rapide",
        "Fast launch enabled" => "Lancement rapide activé",
        "Fast launch disabled" => "Lancement rapide désactivé",
        "Reuses the cached classpath so Play skips file checks and starts almost instantly." => {
            "Réutilise le classpath en cache : le jeu saute les vérifications et démarre presque instantanément."
        }
        "Prepare fast launch" => "Préparer le lancement rapide",
        "Memory" => "Mémoire",
        "Java path (empty = bundled/system)" => "Chemin Java (vide = inclus/système)",
        "Java path" => "Chemin Java",
        "Background" => "Arrière-plan",
        "Background image" => "Image d'arrière-plan",
        "Crop / zoom" => "Recadrage / zoom",
        "Horizontal framing" => "Cadrage horizontal",
        "Vertical framing" => "Cadrage vertical",
        "Focal point" => "Point focal",
        "Top left" => "En haut à gauche",
        "Center" => "Centre",
        "Bottom right" => "En bas à droite",
        "PNG, JPEG, animated GIF or MP4 video · drag & drop supported" => "PNG, JPEG, GIF animé ou vidéo MP4 · glisser-déposer disponible",
        "Only PNG, JPEG, GIF or MP4 files are supported" => "Seuls les fichiers PNG, JPEG, GIF ou MP4 sont pris en charge",
        "Preparing video background…" => "Préparation de la vidéo d'arrière-plan…",
        "Could not decode this video. Install FFmpeg and try again." => "Impossible de décoder cette vidéo. Installez FFmpeg et réessayez.",
        "Default black" => "Noir par défaut",
        "PNG, JPEG or GIF. GIFs animate." => "PNG, JPEG ou GIF. Les GIF s'animent.",
        "Christmas theme" => "Thème de Noël",
        "Merry Christmas" => "Joyeux Noël",
        "Snow, frost and festive colours across the launcher." => {
            "Neige, givre et couleurs festives dans tout le launcher."
        }
        "Enable Christmas theme" => "Activer le thème de Noël",
        "Snow falls while the theme is on. Turn it off anytime." => {
            "La neige tombe tant que le thème est actif. Désactivez-le à tout moment."
        }
        "Choose image…" => "Choisir une image…",
        "Reset" => "Réinitialiser",
        ".. up" => ".. haut",
        "Only PNG, JPEG or GIF images are supported" => {
            "Seules les images PNG, JPEG ou GIF sont prises en charge"
        }
        "That image could not be opened" => "Impossible d'ouvrir cette image",
        "Background updated" => "Arrière-plan mis à jour",
        "Double click a picture to use it" => "Double-cliquez sur une image pour l'utiliser",
        "Drop an image to set it as background" => {
            "Déposez une image pour l'utiliser en arrière-plan"
        }
        "Background reset" => "Arrière-plan réinitialisé",
        "Data folder" => "Dossier de données",
        // Configure instance
        "Configure instance" => "Configurer l'instance",
        "Back" => "Retour",
        "Name" => "Nom",
        "Version" => "Version",
        "Renderer" => "Moteur de rendu",
        "Default" => "Par défaut",
        "Save" => "Enregistrer",
        "Content" => "Contenu",
        "Instance saved" => "Instance enregistrée",
        "The Noxil 1.8.9 jar and Argentum with its dependencies are installed on Play." => {
            "Le jar Noxil 1.8.9 et Argentum avec ses dépendances sont installés au lancement."
        }
        "The Noxil 26.3 jar and Sodium, Lithium, Krypton with their dependencies are installed on Play." => {
            "Le jar Noxil 26.3 et Sodium, Lithium, Krypton avec leurs dépendances sont installés au lancement."
        }
        // Instances
        "Close" => "Fermer",
        "Choose an instance" => "Choisir une instance",
        "{} mods" => "{} mods",
        "Active" => "Active",
        "+ New instance" => "+ Nouvelle instance",
        "Selected {}" => "Sélectionnée {}",
        "Pick a name and version, then Save" => "Choisissez un nom et une version, puis Enregistrer",
        // Sign in
        "Sign in with Microsoft" => "Se connecter avec Microsoft",
        "Open this page and enter the code" => "Ouvrez cette page et saisissez le code",
        "Requesting a device code…" => "Demande d'un code en cours…",
        // Session and friends backend
        "Friends server" => "Serveur des amis",
        "Where friend lists, requests and chat are sent. Leave empty for the built-in server." => {
            "Où sont envoyés la liste d'amis, les demandes et la discussion. Laissez vide pour le serveur par défaut."
        }
        "Apply" => "Appliquer",
        "Friends server updated" => "Serveur des amis mis à jour",
        "Session refresh failed" => "Échec du renouvellement de la session",
        "Signed out" => "Déconnecté",
        "Open logs" => "Ouvrir les journaux",
        "Copy launch log" => "Copier le journal de lancement",
        "Launch log copied" => "Journal de lancement copié",
        // Friends
        "Add friend" => "Ajouter un ami",
        "Send request" => "Envoyer la demande",
        "Request sent to {}" => "Demande envoyée à {}",
        "Request not sent: {}" => "Demande non envoyée : {}",
        "Friend list: {}" => "Liste d'amis : {}",
        "Pending requests" => "Demandes en attente",
        "Accept" => "Accepter",
        "Decline" => "Refuser",
        "Friend accepted" => "Ami accepté",
        "Accept failed: {}" => "Échec de l'acceptation : {}",
        "FRIENDS" => "AMIS",
        "No friends yet. Add one above." => "Aucun ami. Ajoutez-en un ci-dessus.",
        "Select a friend to start chatting" => "Sélectionnez un ami pour discuter",
        "Chat with {}" => "Discussion avec {}",
        "Write a message..." => "Écrivez un message...",
        "Send" => "Envoyer",
        "now" => "maintenant",
        "New friend request" => "Nouvelle demande d'ami",
        "Friend request accepted" => "Demande d'ami acceptée",
        // Misc
        "Minecraft closed" => "Minecraft fermé",
        "Renderer: {}" => "Moteur de rendu : {}",
        "Language" => "Langue",
        // Mod Guard & Crash Doctor
        "Fix duplicates" => "Corriger les doublons",
        "Keeps the newest copy and disables the extras" => {
            "Garde la copie la plus récente et désactive les autres"
        }
        "Scan" => "Analyser",
        "Details" => "Détails",
        "Hide" => "Masquer",
        "Disable" => "Désactiver",
        "Disable mod" => "Désactiver le mod",
        "Open mods folder" => "Ouvrir le dossier des mods",
        "No duplicate, missing or wrong-version mods found." => {
            "Aucun mod en double, manquant ou pour une autre version."
        }
        "No crash report found" => "Aucun rapport de crash trouvé",
        "Open report" => "Ouvrir le rapport",
        "Copy diagnosis" => "Copier le diagnostic",
        "Dismiss" => "Ignorer",
        "Check now" => "Vérifier",
        "Likely culprit" => "Coupable probable",
        "Mod Guard fixed {} file(s)" => "Mod Guard a corrigé {} fichier(s)",
        "Mod guard scan complete" => "Analyse Mod Guard terminée",
        "Disabled {}" => "Désactivé {}",
        "Mod Guard: {} issue(s) — open Mods" => {
            "Mod Guard : {} problème(s) — ouvrez Mods"
        }
        // Invite sheet
        "Invite friends" => "Inviter des amis",
        "Copies a ready invite and sends it to your friends" => {
            "Copie une invitation prête et l'envoie à vos amis"
        }
        "READY TO SEND" => "PRÊT À ENVOYER",
        "FRIENDS ONLINE" => "AMIS EN LIGNE",
        "Copy invite" => "Copier l'invitation",
        "Copy IP" => "Copier l'IP",
        "Send to all" => "Envoyer à tous",
        "Invite copied" => "Invitation copiée",
        "Invite sent" => "Invitation envoyée",
        "Sign in to invite your friends from here." => {
            "Connectez-vous pour inviter vos amis d'ici."
        }
        "No friends in the list yet: copy the invite and send it yourself." => {
            "Aucun ami dans la liste : copiez l'invitation et envoyez-la vous-même."
        }
        "Start the playit.gg tunnel on the Server page for an internet address." => {
            "Lancez le tunnel playit.gg dans la page Serveur pour une adresse internet."
        }
        // Home, rail and launcher status
        "Play" => "Lancer le jeu",
        "PLAY" => "LANCER",
        "PROFILES" => "PROFILS",
        "EXPLORE" => "EXPLORER",
        "CHAT" => "CHAT",
        "LOOKS" => "APPARENCE",
        "SERVERS" => "SERVEURS",
        "STORE" => "BOUTIQUE",
        "SETTINGS" => "RÉGLAGES",
        "FRIENDS" => "AMIS",
        "LATEST NEWS" => "DERNIÈRES NOUVELLES",
        "No friends yet" => "Aucun ami pour l'instant",
        "Find friends" => "Trouver des amis",
        "No servers yet" => "Aucun serveur pour l'instant",
        "Add a server" => "Ajouter un serveur",
        "No news yet" => "Aucune nouvelle pour l'instant",
        "In Game" => "En jeu",
        "In Launcher" => "Dans le launcher",
        "Away" => "Absent",
        "Ready" => "Prêt",
        "Launching" => "Lancement",
        "Launching…" => "Lancement…",
        "Ready to play" => "Prêt à jouer",
        "Stop" => "Arrêter",
        "Launch failed" => "Échec du lancement",
        "Welcome back" => "Bon retour",
        "Applying skin to your account…" => "Application de la skin à votre compte…",
        "Skin applied to your account" => "Skin appliquée à votre compte",
        "Skin uploaded to your Minecraft account" => "Skin envoyée sur votre compte Minecraft",
        "Skin saved locally; uploading to your Minecraft account…" => {
            "Skin enregistrée localement ; envoi vers votre compte Minecraft…"
        }
        "Skin saved locally. Sign in to upload it to your account." => {
            "Skin enregistrée localement. Connectez-vous pour l'envoyer sur votre compte."
        }
        "Skin is active locally, but account upload failed: {}" => {
            "Skin active localement, mais l'envoi vers le compte a échoué : {}"
        }
        "Could not update the account skin" => "Impossible de mettre à jour la skin du compte",
        "Uploading also changes the skin on your Minecraft account." => {
            "L'importer modifie aussi la skin de votre compte Minecraft."
        }
        _ => key,
    }
}

/// A small flag drawn with plain rectangles: England, Italy and France.
pub fn draw_flag(painter: &egui::Painter, lang: Lang, rect: Rect) {
    let band = |x0: f32, x1: f32, color: Color32| {
        painter.rect_filled(
            Rect::from_min_max(
                egui::pos2(rect.left() + rect.width() * x0, rect.top()),
                egui::pos2(rect.left() + rect.width() * x1, rect.bottom()),
            ),
            Rounding::ZERO,
            color,
        );
    };
    match lang {
        Lang::En => {
            painter.rect_filled(rect, Rounding::ZERO, Color32::from_rgb(240, 240, 242));
            let c = Color32::from_rgb(198, 16, 46);
            let thick = rect.height() * 0.24;
            painter.rect_filled(
                Rect::from_center_size(
                    egui::pos2(rect.center().x, rect.center().y),
                    Vec2::new(rect.width(), thick),
                ),
                Rounding::ZERO,
                c,
            );
            painter.rect_filled(
                Rect::from_center_size(
                    egui::pos2(rect.center().x, rect.center().y),
                    Vec2::new(thick, rect.height()),
                ),
                Rounding::ZERO,
                c,
            );
        }
        Lang::It => {
            band(0.0, 1.0 / 3.0, Color32::from_rgb(0, 146, 70));
            band(1.0 / 3.0, 2.0 / 3.0, Color32::from_rgb(241, 241, 241));
            band(2.0 / 3.0, 1.0, Color32::from_rgb(206, 43, 55));
        }
        Lang::Fr => {
            band(0.0, 1.0 / 3.0, Color32::from_rgb(0, 85, 164));
            band(1.0 / 3.0, 2.0 / 3.0, Color32::from_rgb(241, 241, 241));
            band(2.0 / 3.0, 1.0, Color32::from_rgb(239, 65, 53));
        }
    }
    painter.rect_stroke(
        rect,
        Rounding::ZERO,
        Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 60)),
    );
}
