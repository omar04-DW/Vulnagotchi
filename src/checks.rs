//! What the panda looks at: about fifty settings of Windows, arranged in the ten rings of its tail.

use crate::{json::Json, map, signature::{self, Signature}, win::{self, Found, Root}};
use std::path::{Path, PathBuf};
use Root::{Machine, User};

pub const RINGS: [(&str, &str); 10] = [
    ("Pare-feu", "Il garde les portes du PC et arrête ce qui arrive du réseau sans être invité"),
    ("Antivirus", "Il regarde chaque programme avant de le laisser démarrer"),
    ("Antivirus à jour", "Il ne reconnaît que les virus qu’on lui a appris"),
    ("Mises à jour", "Elles bouchent les trous que les pirates connaissent déjà"),
    ("Versions encore suivies", "Un logiciel abandonné garde ses trous pour toujours"),
    ("Disque chiffré", "Sans ton code, le contenu du disque est illisible"),
    ("Démarrage sécurisé", "Il vérifie que Windows n’a pas été remplacé avant même son lancement"),
    ("Contrôle des changements", "Windows te demande avant de laisser un programme tout modifier"),
    ("Accès à distance fermé", "Personne n’entre dans le PC depuis un autre appareil"),
    ("Mémoire protégée", "Les mots de passe et le cœur de Windows sont gardés à part"),
];

/// Advice does not make the panda ill. Hidden means that Windows refuses to answer.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum State { Good, Hidden, Advice, Weak, Bad }
use State::{Advice, Bad, Good, Hidden, Weak};

impl State {
    pub fn name(self) -> &'static str { match self { Good => "bon", Hidden => "cache", Advice => "conseil", Weak => "faible", Bad => "danger" } }
}

#[derive(Clone, PartialEq, Debug)]
pub struct Check {
    pub id: &'static str,
    pub ring: usize,
    pub title: &'static str,
    pub state: State,
    /// What was seen, in one sentence.
    pub seen: String,
    pub why: &'static str,
    pub how: &'static str,
    /// The page of Windows where the person can change it.
    pub page: &'static str,
}

impl Check {
    pub fn json(&self) -> Json {
        map! { "id": self.id, "ring": self.ring, "title": self.title, "state": self.state.name(), "seen": self.seen.as_str(), "why": self.why, "how": self.how, "page": self.page }
    }
}

const SECURITY: &str = "windowsdefender:";
const FIREWALL: &str = "windowsdefender://network";
const VIRUS: &str = "windowsdefender://threatsettings";
const DEVICE: &str = "windowsdefender://devicesecurity";
const UPDATES: &str = "ms-settings:windowsupdate";
const APPS: &str = "ms-settings:appsfeatures";
const REMOTE: &str = "ms-settings:remotedesktop";

/// Every setting that is read. The desktop is told when one of them changes.
pub const WATCHED: [(Root, &str); 17] = [
    (Machine, FIRE), (Machine, DEFENDER_LIVE), (Machine, DEFENDER_FEATURES), (Machine, r"SOFTWARE\Microsoft\Windows Defender\Spynet"), (Machine, r"SOFTWARE\Microsoft\Windows Defender\Signature Updates"),
    (Machine, RANSOM), (Machine, SYSTEM), (Machine, TERMINAL), (Machine, r"SYSTEM\CurrentControlSet\Control\Remote Assistance"), (Machine, HVCI), (Machine, LSA), (Machine, LOGON), (Machine, PAUSE),
    (Machine, RUN), (User, RUN), (User, EXPLORER), (User, r"SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\AutoplayHandlers"),
];

const FIRE: &str = r"SYSTEM\CurrentControlSet\Services\SharedAccess\Parameters\FirewallPolicy";
const DEFENDER: &str = r"SOFTWARE\Microsoft\Windows Defender";
const DEFENDER_LIVE: &str = r"SOFTWARE\Microsoft\Windows Defender\Real-Time Protection";
const DEFENDER_FEATURES: &str = r"SOFTWARE\Microsoft\Windows Defender\Features";
const RANSOM: &str = r"SOFTWARE\Microsoft\Windows Defender\Windows Defender Exploit Guard\Controlled Folder Access";
const SYSTEM: &str = r"SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\System";
const TERMINAL: &str = r"SYSTEM\CurrentControlSet\Control\Terminal Server";
const HVCI: &str = r"SYSTEM\CurrentControlSet\Control\DeviceGuard\Scenarios\HypervisorEnforcedCodeIntegrity";
const LSA: &str = r"SYSTEM\CurrentControlSet\Control\Lsa";
const LOGON: &str = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Winlogon";
const PAUSE: &str = r"SOFTWARE\Microsoft\WindowsUpdate\UX\Settings";
const RUN: &str = r"SOFTWARE\Microsoft\Windows\CurrentVersion\Run";
const EXPLORER: &str = r"SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\Advanced";
const VERSION: &str = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion";

/// Where the answers come from: Windows, or a computer imagined for a test.
pub trait Eyes {
    fn number(&self, root: Root, key: &str, value: &str) -> Found<u32>;
    fn text(&self, root: Root, key: &str, value: &str) -> Found<String>;
    fn bytes(&self, root: Root, key: &str, value: &str) -> Found<Vec<u8>>;
    fn names(&self, root: Root, key: &str, below: bool) -> Found<Vec<String>>;
    fn antivirus(&self) -> Option<Vec<win::Guard>>;
    fn healthy(&self, provider: u32) -> Option<bool>;
    /// Days since the heart of Windows was last replaced.
    fn patched(&self) -> Option<f64>;
    fn encryption(&self) -> Vec<(char, Option<i32>)>;
    fn doors(&self) -> Vec<(u16, String)>;
    fn startup_files(&self) -> Vec<PathBuf>;
    /// Nothing if the file is gone.
    fn signature(&self, path: &Path) -> Option<Signature>;
    /// Hundreds of nanoseconds since 1601.
    fn now(&self) -> i64;
}

pub struct Windows;

impl Eyes for Windows {
    fn number(&self, root: Root, key: &str, value: &str) -> Found<u32> { win::number(root, key, value) }
    fn text(&self, root: Root, key: &str, value: &str) -> Found<String> { win::text(root, key, value) }
    fn bytes(&self, root: Root, key: &str, value: &str) -> Found<Vec<u8>> { win::bytes(root, key, value) }
    fn names(&self, root: Root, key: &str, below: bool) -> Found<Vec<String>> { win::names(root, key, below) }
    fn antivirus(&self) -> Option<Vec<win::Guard>> { win::antivirus() }
    fn healthy(&self, provider: u32) -> Option<bool> { win::healthy(provider) }
    fn patched(&self) -> Option<f64> {
        // Every monthly update brings a new heart. The date given by Windows Update also counts the
        // daily lists of viruses, so it would always look fresh.
        let file = std::fs::metadata(win::folder("SystemRoot").join(r"System32\ntoskrnl.exe")).ok()?;
        let newest = file.created().ok().max(file.modified().ok())?;
        Some(newest.elapsed().unwrap_or_default().as_secs_f64() / 86_400.)
    }
    fn encryption(&self) -> Vec<(char, Option<i32>)> { win::disks().into_iter().map(|disk| (disk, win::encryption(disk))).collect() }
    fn doors(&self) -> Vec<(u16, String)> {
        let programs = win::programs();
        const OURS: [&str; 7] = ["System", "svchost.exe", "lsass.exe", "services.exe", "wininit.exe", "spoolsv.exe", "lsaiso.exe"];
        win::doors().into_iter().filter_map(|(port, pid)| Some((port, programs.get(&pid)?.clone(), pid))).filter(|(_, name, pid)| !(OURS.contains(&name.as_str()) || win::image(*pid).is_some_and(|path| win::of_windows(&path)))).map(|(port, name, _)| (port, name)).collect()
    }
    fn startup_files(&self) -> Vec<PathBuf> {
        ["ProgramData", "APPDATA"].iter().flat_map(|base| std::fs::read_dir(win::folder(base).join(r"Microsoft\Windows\Start Menu\Programs\Startup")).into_iter().flatten().flatten().map(|entry| entry.path())).filter(|path| path.extension().is_some_and(|kind| !kind.eq_ignore_ascii_case("ini") && !kind.eq_ignore_ascii_case("lnk"))).collect()
    }
    fn signature(&self, path: &Path) -> Option<Signature> {
        let file = std::fs::symlink_metadata(path).ok()?;
        // An application of the Store starts through an empty file that only Windows can follow. Its
        // package was already checked when it was installed.
        let store = file.len() == 0 && path.to_string_lossy().to_lowercase().contains(r"\microsoft\windowsapps\");
        Some(if store { Signature::Valid("Microsoft Store".into()) } else { signature::signature(path) })
    }
    fn now(&self) -> i64 { win::file_time() }
}

/// The program inside a command: `"C:\a b\c.exe" --x` or `C:\a b\c.exe --x`.
fn program(command: &str) -> Option<PathBuf> {
    let command = command.trim();
    if let Some(rest) = command.strip_prefix('"') { return rest.split('"').next().filter(|path| !path.is_empty()).map(PathBuf::from); }
    let end = command.to_ascii_lowercase().find(".exe").map(|at| at + 4)?;
    Some(PathBuf::from(&command[..end]))
}

/// "3.0.18" is before "3.0.21".
fn older(version: &str, wanted: &[u32]) -> bool {
    let parts: Vec<u32> = version.split(|letter: char| !letter.is_ascii_digit()).filter(|part| !part.is_empty()).map(|part| part.parse().unwrap_or(u32::MAX)).collect();
    !parts.is_empty() && parts.as_slice() < wanted
}

/// Programs known to be dangerous today: the beginning of the name, the first safe version (none if it is abandoned), the reason.
const OLD: [(&str, &[u32], &str); 14] = [
    ("7-Zip", &[25, 1], "une archive piégée peut écrire hors de son dossier"),
    ("WinRAR", &[7, 13], "une archive piégée peut installer un programme"),
    ("VLC media player", &[3, 0, 21], "une vidéo piégée peut le faire planter ou pire"),
    ("Adobe Flash Player", &[], "abandonné depuis 2020"),
    ("QuickTime", &[], "abandonné sur Windows depuis 2016"),
    ("Microsoft Silverlight", &[], "abandonné depuis 2021"),
    ("Adobe Reader X", &[], "abandonné depuis 2017"),
    ("Java 7", &[], "abandonné depuis 2022"),
    ("Python 2.", &[], "abandonné depuis 2020"),
    ("Microsoft Office Professional Plus 2016", &[], "plus de corrections depuis octobre 2025"),
    ("Microsoft Office Professional Plus 2019", &[], "plus de corrections depuis octobre 2025"),
    ("Microsoft Office Professional Plus 2021", &[], "plus de corrections depuis octobre 2026"),
    ("Microsoft Office Home and Student 2019", &[], "plus de corrections depuis octobre 2025"),
    ("Microsoft Office Home and Student 2021", &[], "plus de corrections depuis octobre 2026"),
];

/// The last day of corrections, in days since 1970, for the home and for the company editions.
fn support(build: u32, company: bool) -> Option<(&'static str, i64)> {
    let (name, home, office) = match build {
        0..=19044 => ("une ancienne version de Windows", (2024, 6, 11), (2024, 6, 11)),
        19045 => ("Windows 10 22H2", (2025, 10, 14), (2025, 10, 14)),
        19046..=22000 => ("Windows 11 21H2", (2023, 10, 10), (2024, 10, 8)),
        22001..=22621 => ("Windows 11 22H2", (2024, 10, 8), (2025, 10, 14)),
        22622..=22631 => ("Windows 11 23H2", (2025, 11, 11), (2026, 11, 10)),
        26100 => ("Windows 11 24H2", (2026, 10, 13), (2027, 10, 12)),
        26200 => ("Windows 11 25H2", (2027, 10, 12), (2028, 10, 10)),
        // A version that this program does not know is a recent one.
        _ => return None,
    };
    let (year, month, day) = if company { office } else { home };
    Some((name, crate::brain::days(year, month, day)))
}

/// Looks at everything. Takes a few tenths of a second.
pub fn look(eyes: &dyn Eyes) -> Vec<Check> {
    let mut out: Vec<Check> = vec![];
    let mut ring = 0;
    macro_rules! check {
        ($id:literal, $title:literal, $page:expr, $seen:expr, $why:literal, $how:literal) => {{
            let (state, seen): (State, String) = $seen;
            out.push(Check { id: $id, ring, title: $title, state, seen, why: $why, how: $how, page: $page });
        }};
    }
    let number = |root, key: &str, value: &str| eyes.number(root, key, value);
    // A setting that must have some value: what to say if it is right, wrong, or hidden.
    let judge = |found: Found<u32>, usual: u32, right: &dyn Fn(u32) -> bool, wrong: State, yes: &str, no: &str| match found {
        Found::Hidden => (Hidden, "Windows ne me laisse pas regarder".to_string()),
        found => if right(found.or(usual)) { (Good, yes.to_string()) } else { (wrong, no.to_string()) },
    };
    let today = eyes.now().div_euclid(864_000_000_000) - 134_774;
    let age = |found: Found<Vec<u8>>| if let Found::Yes(bytes) = found { bytes.first_chunk::<8>().map(|raw| (eyes.now() - i64::from_le_bytes(*raw)) as f64 / 864e9) } else { None }.filter(|days| (0. ..20_000.).contains(days));
    let since = |days: f64| match days as i64 { 0 => "aujourd’hui".to_string(), 1 => "hier".into(), days => format!("il y a {days} jours") };

    // ---- 1. firewall
    let other = eyes.healthy(1) == Some(true);
    for (id, title, profile, wrong) in [("feu-public", "Pare-feu sur les réseaux publics", "PublicProfile", Bad), ("feu-prive", "Pare-feu à la maison", "StandardProfile", Bad), ("feu-domaine", "Pare-feu au travail", "DomainProfile", Weak)] {
        let found = number(Machine, &format!(r"{FIRE}\{profile}"), "EnableFirewall");
        // Another firewall can have taken the place of the one of Windows.
        let (state, seen) = if other && found == Found::Yes(0) { (Good, "Un autre pare-feu a pris le relais".into()) } else { judge(found, 1, &|on| on != 0, wrong, "Allumé", "Éteint") };
        out.push(Check { id, ring, title, state, seen, why: "Sans lui, n’importe quel appareil du même réseau peut frapper aux portes du PC. Dans un café ou à l’école, ça fait beaucoup d’inconnus.", how: "Ouvre la page et allume le pare-feu pour chaque type de réseau.", page: FIREWALL });
    }
    let open: Vec<&str> = [("PublicProfile", "public"), ("StandardProfile", "maison"), ("DomainProfile", "travail")].into_iter().filter(|(profile, _)| number(Machine, &format!(r"{FIRE}\{profile}"), "DefaultInboundAction") == Found::Yes(0)).map(|(_, name)| name).collect();
    check!("feu-entrees", "Ce qui arrive est bloqué d’abord", "wf.msc", if open.is_empty() { (Good, "Rien n’entre sans autorisation".into()) } else { (Bad, format!("Tout peut entrer sur le réseau {}", open.join(", "))) }, "Un pare-feu allumé mais réglé sur « tout laisser entrer » ne sert à rien.", "Dans les propriétés du pare-feu, remets « Connexions entrantes » sur Bloquer.");

    // ---- 2. antivirus
    ring = 1;
    let guards = eyes.antivirus().unwrap_or_default();
    let active: Vec<&str> = guards.iter().filter(|guard| guard.on).map(|guard| guard.name.as_str()).collect();
    let defender = active.is_empty() || active.iter().any(|name| name.contains("Defender"));
    check!("av-actif", "Un antivirus veille", SECURITY, if !active.is_empty() { (Good, format!("{} est allumé", active.join(" et "))) } else { match eyes.healthy(4) { Some(true) => (Good, "Un antivirus est allumé".into()), Some(false) => (Bad, "Aucun antivirus allumé".into()), None => (Hidden, "Le centre de sécurité ne répond pas".into()) } }, "C’est lui qui arrête un fichier piégé avant qu’il démarre. Sans antivirus, un seul mauvais clic suffit.", "Ouvre Sécurité Windows et rallume la protection contre les virus.");
    let passive = |seen: (State, String)| if defender { seen } else { (Good, format!("{} s’en occupe", active.join(" et "))) };
    check!("av-direct", "Protection en temps réel", VIRUS, passive(judge(number(Machine, DEFENDER_LIVE, "DisableRealtimeMonitoring"), 0, &|off| off == 0, Bad, "Chaque fichier est regardé à l’ouverture", "Elle est coupée")), "Sans elle, l’antivirus ne regarde que lorsqu’on le lui demande : trop tard.", "Dans les paramètres de protection, rallume « Protection en temps réel ».");
    check!("av-verrou", "Protection contre les falsifications", VIRUS, passive(judge(number(Machine, DEFENDER_FEATURES, "TamperProtection"), 1, &|value| value % 2 == 1, Weak, "Un virus ne peut pas éteindre l’antivirus", "Un virus pourrait éteindre l’antivirus")), "La première chose que fait un virus moderne est d’éteindre l’antivirus. Ce verrou l’en empêche.", "Dans les paramètres de protection, allume « Protection contre les falsifications ».");
    check!("av-nuage", "Réponse rapide aux nouveaux virus", VIRUS, passive(judge(number(Machine, r"SOFTWARE\Microsoft\Windows Defender\Spynet", "SpyNetReporting"), 2, &|value| value != 0, Weak, "Allumée", "Éteinte")), "Un virus sorti ce matin n’est pas encore dans la liste. L’antivirus peut alors demander en ligne si quelqu’un l’a déjà vu.", "Dans les paramètres de protection, allume « Protection dans le cloud ».");
    check!("av-indesirables", "Blocage des programmes indésirables", "windowsdefender://smartscreenpua", passive(match number(Machine, DEFENDER, "PUAProtection") { Found::Yes(1) => (Good, "Ils sont bloqués".into()), Found::Yes(2) => (Advice, "Ils sont remarqués, mais pas bloqués".into()), Found::Hidden => (Hidden, "Windows ne me laisse pas regarder".into()), _ => (Advice, "Ils ne sont pas bloqués".into()) }), "Ce ne sont pas des virus, mais ils ajoutent des publicités, changent ta page d’accueil ou fouillent tes habitudes.", "Allume « Blocage des applications potentiellement indésirables », avec ses deux cases.");
    check!("av-rancon", "Dossiers protégés contre le chantage", "windowsdefender://ransomwareprotection", passive(judge(number(Machine, RANSOM, "EnableControlledFolderAccess"), 0, &|value| value == 1, Advice, "Seuls les programmes connus peuvent changer tes documents", "Tout programme peut changer tes documents")), "Un rançongiciel chiffre tes photos et demande de l’argent. Cette option l’empêche d’y toucher. Elle peut aussi gêner certains jeux : à toi de voir.", "Allume « Dispositif d’accès contrôlé aux dossiers ». Si un programme de confiance est bloqué, ajoute-le à la liste.");
    check!("av-exclusions", "Endroits que l’antivirus ne regarde pas", VIRUS, passive({
        let lists: Vec<Found<Vec<String>>> = ["Paths", "Processes", "Extensions"].iter().map(|kind| eyes.names(Machine, &format!(r"{DEFENDER}\Exclusions\{kind}"), false)).collect();
        let all: Vec<String> = lists.iter().filter_map(|list| if let Found::Yes(names) = list { Some(names.clone()) } else { None }).flatten().collect();
        if !all.is_empty() { (Weak, format!("Il ignore {}", some(&all))) } else if lists.contains(&Found::Hidden) { (Hidden, "Windows cache cette liste aux programmes normaux, et c’est une bonne chose".into()) } else { (Good, "Il regarde partout".into()) }
    }), "Un virus installé dans un dossier exclu est invisible. Certains tutoriels de jeux piratés demandent justement d’ajouter une exclusion.", "Regarde la liste des exclusions, et enlève celles que tu ne reconnais pas.");
    check!("filtre", "Filtre des téléchargements inconnus", "windowsdefender://smartscreenpua", match eyes.text(Machine, r"SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer", "SmartScreenEnabled") { Found::Yes(text) if text.eq_ignore_ascii_case("off") => (Weak, "SmartScreen est éteint".into()), Found::Hidden => (Hidden, "Windows ne me laisse pas regarder".into()), _ => (Good, "SmartScreen prévient avant de lancer un programme inconnu".into()) }, "C’est l’écran bleu « Windows a protégé votre ordinateur ». Il s’affiche quand un programme n’a presque jamais été vu.", "Allume « Vérifier les applications et les fichiers ».");
    let doubtful = startup(eyes);
    check!("demarrage", "Programmes lancés avec Windows", "ms-settings:startupapps", match doubtful { (count, ref bad, _) if !bad.is_empty() => (Weak, format!("{} : {} à regarder de près", plural(count, "programme"), some(bad))), (count, _, ref unsigned) if !unsigned.is_empty() => (Advice, format!("{} : {} sans signature", plural(count, "programme"), some(unsigned))), (count, ..) => (Good, format!("{}, tous signés", plural(count, "programme"))) }, "Un virus veut revenir après chaque redémarrage, alors il s’inscrit ici. Une signature prouve qui a fait le programme.", "Désactive ceux que tu ne reconnais pas. Rien n’est effacé, tu peux revenir en arrière.");
    check!("usb", "Ouverture automatique des clés USB", "ms-settings:autoplay", if number(User, r"SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\AutoplayHandlers", "DisableAutoplay") == Found::Yes(1) || matches!(number(Machine, r"SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\Explorer", "NoDriveTypeAutoRun"), Found::Yes(value) if value & 0xFF == 0xFF) { (Good, "Éteinte".into()) } else { (Advice, "Windows réagit dès qu’on branche une clé".into()) }, "Une clé trouvée par terre est un piège classique. Mieux vaut décider toi-même quand l’ouvrir.", "Éteins « Exécution automatique ».");
    check!("extensions", "Vrai nom des fichiers", "ms-settings:developers", judge(number(User, EXPLORER, "HideFileExt"), 1, &|hidden| hidden == 0, Advice, "Les noms sont affichés en entier", "La fin des noms est cachée"), "« facture.pdf.exe » s’affiche « facture.pdf » : tu crois ouvrir un document, et tu lances un programme.", "Dans l’Explorateur : Affichage, Afficher, puis coche « Extensions de noms de fichiers ».");

    // ---- 3. antivirus up to date
    ring = 2;
    let fresh = age(eyes.bytes(Machine, r"SOFTWARE\Microsoft\Windows Defender\Signature Updates", "SignaturesLastUpdated"));
    check!("av-liste", "Liste des virus connus", SECURITY, match (defender, fresh) { (true, Some(days)) => (if days > 14. { Bad } else if days > 4. { Weak } else { Good }, format!("Reçue {}", since(days))), _ => match guards.iter().find(|guard| guard.on) { Some(guard) if guard.fresh => (Good, "À jour".into()), Some(_) => (Weak, "Pas à jour".into()), None => (Hidden, "Je ne trouve pas sa date".into()) } }, "Des milliers de nouveaux virus sortent chaque jour. Une vieille liste ne les connaît pas.", "Ouvre Sécurité Windows, « Protection contre les virus », puis « Mises à jour de la protection ».");
    check!("av-analyse", "Dernière analyse du PC", SECURITY, passive(match age(eyes.bytes(Machine, r"SOFTWARE\Microsoft\Windows Defender\Scan", "LastScanRun")) { Some(days) if days > 30. => (Weak, format!("Faite {}", since(days))), Some(days) => (Good, format!("Faite {}", since(days))), None => (Hidden, "Je ne trouve pas sa date".into()) }), "Un virus peut dormir dans un fichier arrivé avant que l’antivirus sache le reconnaître.", "Lance une « Analyse rapide ». Elle prend quelques minutes.");

    // ---- 4. updates of Windows
    ring = 3;
    check!("maj-date", "Dernière grosse mise à jour", UPDATES, match eyes.patched() { Some(days) if days > 90. => (Bad, format!("Installée {}", since(days))), Some(days) if days > 45. => (Weak, format!("Installée {}", since(days))), Some(days) => (Good, format!("Installée {}", since(days))), None => (Hidden, "Je ne trouve pas sa date".into()) }, "Chaque mois, Microsoft publie la liste des trous qu’il a bouchés. Les pirates la lisent aussi, et cherchent les PC en retard.", "Ouvre Windows Update et clique sur « Rechercher des mises à jour ».");
    let restart = eyes.names(Machine, r"SOFTWARE\Microsoft\Windows\CurrentVersion\WindowsUpdate\Auto Update\RebootRequired", false) != Found::No;
    check!("maj-relance", "Redémarrage en attente", UPDATES, if restart { (Weak, "Une mise à jour attend que tu redémarres".into()) } else { (Good, "Rien n’attend".into()) }, "Tant que le PC n’a pas redémarré, le trou est toujours ouvert, même si la mise à jour est téléchargée.", "Enregistre ton travail et redémarre.");
    let paused = eyes.text(Machine, PAUSE, "PauseUpdatesExpiryTime");
    let until = if let Found::Yes(text) = &paused { let parts: Vec<i64> = text.split(|letter: char| !letter.is_ascii_digit()).filter_map(|part| part.parse().ok()).collect(); parts.first_chunk::<3>().filter(|[year, month, day]| (2000..3000).contains(year) && (1..=12).contains(month) && (1..=31).contains(day)).map(|[year, month, day]| (crate::brain::days(*year, *month, *day), format!("{day:02}/{month:02}/{year}"))) } else { None };
    check!("maj-pause", "Mises à jour en pause", UPDATES, match until { Some((day, text)) if day >= today => (Weak, format!("En pause jusqu’au {text}")), _ => (Good, "Elles arrivent normalement".into()) }, "Pendant la pause, les nouveaux trous restent ouverts.", "Clique sur « Reprendre les mises à jour ».");
    check!("maj-service", "Windows Update peut travailler", "services.msc", judge(number(Machine, r"SYSTEM\CurrentControlSet\Services\wuauserv", "Start"), 3, &|start| start != 4, Bad, "Le service est prêt", "Le service a été désactivé"), "Certains « optimiseurs » le désactivent pour gagner un peu de vitesse. Le PC ne reçoit alors plus aucune correction.", "Trouve « Windows Update » dans la liste, et remets son démarrage sur Manuel.");

    // ---- 5. supported versions
    ring = 4;
    let build = eyes.text(Machine, VERSION, "CurrentBuildNumber").or(String::new()).parse::<u32>().ok();
    let edition = eyes.text(Machine, VERSION, "EditionID").or(String::new());
    let company = ["Enterprise", "Education", "Server"].iter().any(|name| edition.starts_with(name));
    check!("version", "Version de Windows", UPDATES, match build { None => (Hidden, "Je ne trouve pas sa version".into()), Some(build) => match support(build, company) { None => (Good, format!("Version récente ({build})")), Some((name, end)) => { let (year, month, day) = crate::brain::date(end); let left = end - today; (if left < 0 { Bad } else if left < 60 { Weak } else { Good }, format!("{name}, {} le {day:02}/{month:02}/{year}", if left < 0 { "abandonnée" } else { "suivie jusqu’" }).replace("jusqu’ le", "jusqu’au")) } } }, "Après cette date, Microsoft ne bouche plus les trous. Le PC marche toujours, mais il devient plus fragile chaque mois.", "Ouvre Windows Update : la nouvelle version y est proposée gratuitement.");
    let old = outdated(eyes);
    check!("logiciels", "Logiciels dépassés", APPS, if old.is_empty() { (Good, "Aucun de ceux que je connais".into()) } else { (Weak, some(&old.iter().map(|(name, why)| format!("{name} ({why})")).collect::<Vec<_>>())) }, "Un vieux lecteur vidéo ou un vieux logiciel d’archives suffit : on t’envoie un fichier piégé, tu l’ouvres, et c’est fini.", "Installe la dernière version depuis le site officiel, ou désinstalle le logiciel si tu ne t’en sers plus.");

    // ---- 6. encrypted disk
    ring = 5;
    let disks = eyes.encryption();
    let home = "ABCDEFGHIJKLMNOPQRSTUVWXYZ".chars().find(|letter| disks.first().is_some_and(|(first, _)| first == letter)).unwrap_or('C');
    let main = if disks.iter().any(|(disk, _)| *disk == 'C') { 'C' } else { home };
    let read = |value: Option<i32>| match value { Some(1 | 6) => (Good, "Chiffré"), Some(3) => (Good, "Chiffrement en cours"), Some(5) => (Weak, "Chiffrement suspendu"), Some(2 | 4) => (Bad, "Lisible par n’importe qui"), Some(0) => (Hidden, "Ce disque ne peut pas être chiffré ici"), _ => (Hidden, "Je ne peux pas le savoir") };
    check!("disque", "Disque de Windows", "ms-settings:deviceencryption", { let (state, seen) = read(disks.iter().find(|(disk, _)| *disk == main).and_then(|(_, value)| *value)); (state, seen.to_string()) }, "Si on te vole ton PC, il suffit de brancher le disque ailleurs pour tout lire, sans ton mot de passe. Chiffré, il est illisible.", "Allume « Chiffrement de l’appareil » ou BitLocker, et garde la clé de secours ailleurs que sur ce PC. Sans elle, tes fichiers seraient perdus en cas de problème.");
    let rest: Vec<String> = disks.iter().filter(|(disk, value)| *disk != main && matches!(value, Some(2 | 4 | 5))).map(|(disk, _)| format!("{disk}:")).collect();
    check!("disques", "Autres disques", "ms-settings:deviceencryption", if rest.is_empty() { (Good, if disks.len() < 2 { "Il n’y en a pas" } else { "Rien à signaler" }.into()) } else { (Weak, format!("Lisible sans mot de passe : {}", rest.join(", "))) }, "Un deuxième disque garde souvent les photos et les sauvegardes, et on oublie de le protéger.", "Fais un clic droit sur le disque, puis « Activer BitLocker ».");

    // ---- 7. secure start
    ring = 6;
    let options = eyes.text(Machine, r"SYSTEM\CurrentControlSet\Control", "SystemStartOptions").or(String::new()).to_ascii_uppercase();
    let option = |name: &str| options.split_whitespace().any(|word| word == name || word.starts_with(&format!("{name}=")));
    check!("secure-boot", "Démarrage sécurisé", DEVICE, match number(Machine, r"SYSTEM\CurrentControlSet\Control\SecureBoot\State", "UEFISecureBootEnabled") { Found::Yes(1) => (Good, "Allumé".into()), Found::Hidden => (Hidden, "Windows ne me laisse pas regarder".into()), Found::Yes(_) => (Bad, "Éteint".into()), Found::No => (Weak, "Ce PC démarre à l’ancienne, sans cette protection".into()) }, "Il empêche un virus de se charger avant Windows. À cet endroit, aucun antivirus ne le verrait.", "Il se rallume dans le BIOS, au démarrage du PC : cherche « Secure Boot ». Si ton disque est chiffré, note d’abord ta clé de secours.");
    check!("puce", "Puce de sécurité", DEVICE, judge(number(Machine, r"SYSTEM\CurrentControlSet\Services\TPM\Enum", "Count"), 0, &|count| count > 0, Weak, "La puce TPM est présente", "Aucune puce TPM trouvée"), "Elle garde les clés du disque et de Windows Hello dans une boîte à part, impossible à copier.", "Elle est souvent là mais éteinte : cherche « TPM », « PTT » ou « fTPM » dans le BIOS.");
    check!("pilotes-test", "Pilotes signés seulement", DEVICE, if option("TESTSIGNING") { (Bad, "Le mode test accepte n’importe quel pilote".into()) } else { (Good, "Windows refuse les pilotes sans signature".into()) }, "Un pilote a tous les droits. En mode test, un virus peut en installer un sans qu’on lui demande qui l’a fait.", "Dans un terminal administrateur, tape : bcdedit /set testsigning off, puis redémarre.");
    check!("debogage", "Windows n’est pas ouvert aux développeurs du noyau", DEVICE, if option("DEBUG") { (Weak, "Le débogage du noyau est allumé".into()) } else { (Good, "Le débogage du noyau est éteint".into()) }, "Ce mode sert à ceux qui fabriquent des pilotes. Il désactive plusieurs protections.", "Dans un terminal administrateur, tape : bcdedit /debug off, puis redémarre.");

    // ---- 8. control of changes
    ring = 7;
    const UAC: &str = "useraccountcontrolsettings.exe";
    check!("uac", "Windows demande avant un gros changement", UAC, judge(number(Machine, SYSTEM, "EnableLUA"), 1, &|on| on != 0, Bad, "Le contrôle est allumé", "Le contrôle est éteint"), "Sans lui, tout programme que tu lances a aussitôt tous les droits sur le PC.", "Remets le curseur au moins sur le deuxième cran en partant du haut, puis redémarre.");
    check!("uac-question", "La question est vraiment posée", UAC, judge(number(Machine, SYSTEM, "ConsentPromptBehaviorAdmin"), 5, &|value| value != 0, Bad, "Tu dois dire oui", "Windows dit oui à ta place"), "Le contrôle peut être allumé, mais réglé pour tout accepter en silence.", "Remonte le curseur : « Toujours m’avertir » ou le cran juste en dessous.");
    check!("uac-ecran", "La question s’affiche à l’abri", UAC, judge(number(Machine, SYSTEM, "PromptOnSecureDesktop"), 1, &|on| on != 0, Weak, "L’écran s’assombrit", "L’écran ne s’assombrit pas"), "Quand l’écran s’assombrit, aucun autre programme ne peut cliquer sur « Oui » à ta place.", "Remonte le curseur d’un cran.");
    let installer = r"SOFTWARE\Policies\Microsoft\Windows\Installer";
    check!("installateurs", "Les installateurs n’ont pas tous les droits", UAC, if number(Machine, installer, "AlwaysInstallElevated") == Found::Yes(1) && number(User, installer, "AlwaysInstallElevated") == Found::Yes(1) { (Bad, "Tout fichier .msi s’installe en administrateur".into()) } else { (Good, "Normal".into()) }, "Avec ce réglage, un simple fichier d’installation prend le contrôle du PC sans poser de question.", "Ce réglage vient d’une entreprise ou d’un tutoriel. Demande à la personne qui gère le PC de l’enlever.");

    // ---- 9. remote access
    ring = 8;
    let service = |name: &str| number(Machine, &format!(r"SYSTEM\CurrentControlSet\Services\{name}"), "Start");
    let desktop = number(Machine, TERMINAL, "fDenyTSConnections") == Found::Yes(0);
    let known = number(Machine, &format!(r"{TERMINAL}\WinStations\RDP-Tcp"), "UserAuthentication").or(1) == 1;
    check!("bureau-distance", "Bureau à distance", REMOTE, match (desktop, known) { (false, _) => (Good, "Fermé".into()), (true, true) => (Weak, "Ouvert, avec un mot de passe demandé d’abord".into()), _ => (Bad, "Ouvert, sans vérification avant la connexion".into()) }, "C’est la porte préférée des rançongiciels : des robots essaient des mots de passe jour et nuit.", "Si tu ne t’en sers pas, éteins-le. Sinon, garde un mot de passe long, et ne l’ouvre jamais sur Internet.");
    check!("assistance", "Assistance à distance", "SystemPropertiesRemote.exe", judge(number(Machine, r"SYSTEM\CurrentControlSet\Control\Remote Assistance", "fAllowToGetHelp"), 1, &|on| on == 0, Advice, "Fermée", "Quelqu’un peut être invité à voir ton écran"), "Les faux techniciens au téléphone s’en servent. Il faut ton accord, mais ils savent le demander.", "Décoche « Autoriser les connexions d’assistance à distance ».");
    check!("ssh", "Commandes à distance", "services.msc", { let on: Vec<&str> = [("sshd", "SSH"), ("WinRM", "WinRM"), ("TlntSvr", "Telnet")].into_iter().filter(|(name, _)| service(name) == Found::Yes(2)).map(|(_, title)| title).collect(); if on.is_empty() { (Good, "Aucune porte de ce genre ne s’ouvre toute seule".into()) } else { (Weak, format!("{} démarre avec Windows", on.join(" et "))) } }, "Ces services laissent taper des commandes depuis un autre PC. Très utile pour un technicien, inutile à la maison.", "Trouve le service dans la liste, et mets son démarrage sur Désactivé si tu ne t’en sers pas.");
    check!("registre-distance", "Réglages lisibles à distance", "services.msc", judge(service("RemoteRegistry"), 4, &|start| start != 2, Weak, "Fermé", "Un autre PC peut lire et changer les réglages"), "Il permet de modifier Windows depuis le réseau.", "Mets le service « Registre à distance » sur Désactivé.");
    let ancient = number(Machine, r"SYSTEM\CurrentControlSet\Services\LanmanServer\Parameters", "SMB1") == Found::Yes(1) || matches!(service("mrxsmb10"), Found::Yes(start) if start < 4);
    check!("partage-ancien", "Vieux partage de fichiers", "optionalfeatures.exe", if ancient { (Bad, "SMB 1 est encore là".into()) } else { (Good, "SMB 1 est absent".into()) }, "En 2017, le virus WannaCry a bloqué des hôpitaux entiers en passant par lui.", "Décoche « Support de partage de fichiers SMB 1.0 », puis redémarre.");
    check!("partage-invite", "Partages sans mot de passe", "ms-settings:network-advancedsettings", judge(number(Machine, r"SYSTEM\CurrentControlSet\Services\LanmanWorkstation\Parameters", "AllowInsecureGuestAuth"), 0, &|on| on == 0, Advice, "Refusés", "Le PC accepte des partages sans mot de passe"), "Un faux dossier partagé peut alors te donner des fichiers piégés sans que rien ne le signale.", "Protège ton disque réseau par un mot de passe, puis enlève cette autorisation.");
    check!("ouverture-auto", "Mot de passe demandé à l’allumage", "netplwiz.exe", if eyes.text(Machine, LOGON, "AutoAdminLogon") == Found::Yes("1".into()) { (Bad, "Le PC s’ouvre tout seul".into()) } else { (Good, "Oui".into()) }, "Celui qui allume le PC a tout de suite tes fichiers, tes mails et tes mots de passe enregistrés. Le chiffrement du disque ne sert alors plus à rien.", "Coche « Les utilisateurs doivent entrer un nom et un mot de passe ».");
    let mut doors: Vec<String> = eyes.doors().into_iter().map(|(_, name)| name.trim_end_matches(".exe").to_string()).collect();
    doors.dedup();
    let doors: Vec<String> = doors.iter().enumerate().filter(|(index, name)| !doors[..*index].contains(name)).map(|(_, name)| name.clone()).collect();
    check!("portes", "Programmes qui attendent un appel", FIREWALL, if doors.is_empty() { (Good, "Aucun, à part Windows".into()) } else { (Advice, some(&doors)) }, "Ces programmes écoutent le réseau. Le pare-feu décide encore qui peut leur parler, mais une porte de moins est une porte de moins.", "Rien d’urgent. Vérifie que tu connais chaque nom, et ferme ou désinstalle ceux qui ne te servent plus.");

    // ---- 10. protected memory
    ring = 9;
    check!("noyau", "Intégrité de la mémoire", "windowsdefender://coreisolation", judge(number(Machine, HVCI, "Enabled"), 0, &|on| on != 0, Weak, "Le cœur de Windows est isolé", "Le cœur de Windows n’est pas isolé"), "Même avec tous les droits, un virus ne peut plus glisser son code dans le cœur de Windows.", "Dans « Isolation du noyau », allume « Intégrité de la mémoire », puis redémarre.");
    check!("secrets", "Mots de passe gardés à part", "windowsdefender://coreisolation", judge(number(Machine, LSA, "RunAsPPL"), 0, &|on| on != 0, Weak, "Aucun programme ne peut les lire en mémoire", "Un programme administrateur peut les lire en mémoire"), "Un outil très connu, Mimikatz, vole les mots de passe à cet endroit. Le pirate s’en sert ensuite pour passer d’un PC à l’autre.", "Dans « Isolation du noyau », allume « Protection de l’autorité de sécurité locale ».");
    check!("secrets-clairs", "Mots de passe jamais écrits en clair", "windowsdefender://coreisolation", judge(number(Machine, r"SYSTEM\CurrentControlSet\Control\SecurityProviders\WDigest", "UseLogonCredential"), 0, &|on| on == 0, Bad, "Oui", "Ton mot de passe est écrit en clair dans la mémoire"), "Personne n’allume ça par hasard : c’est souvent la trace d’une attaque.", "Fais une analyse complète avec l’antivirus, et change ton mot de passe.");
    check!("pilotes-interdits", "Pilotes dangereux refusés", "windowsdefender://coreisolation", judge(number(Machine, r"SYSTEM\CurrentControlSet\Control\CI\Config", "VulnerableDriverBlocklistEnable"), 1, &|on| on != 0, Weak, "La liste noire de Microsoft est appliquée", "La liste noire de Microsoft est ignorée"), "Les pirates installent un vieux pilote troué, mais signé, pour éteindre l’antivirus.", "Dans « Isolation du noyau », allume « Liste de blocage des pilotes vulnérables ».");
    check!("comptes-vides", "Comptes sans mot de passe limités", "ms-settings:signinoptions", judge(number(Machine, LSA, "LimitBlankPasswordUse"), 1, &|on| on != 0, Bad, "Ils ne marchent que devant ce PC", "Ils marchent aussi depuis le réseau"), "Sinon, un compte oublié sans mot de passe ouvre le PC à tout le réseau.", "Donne un mot de passe à chaque compte.");
    check!("vieux-secrets", "Anciens mots de passe faibles", "ms-settings:signinoptions", judge(number(Machine, LSA, "NoLMHash"), 1, &|on| on != 0, Weak, "L’ancienne méthode n’est plus utilisée", "Windows garde aussi une copie facile à deviner"), "L’ancienne façon de ranger les mots de passe se casse en quelques minutes.", "Ce réglage vient d’un très vieux logiciel. Change ton mot de passe après l’avoir enlevé.");
    out
}

fn plural(count: usize, name: &str) -> String { format!("{count} {name}{}", if count > 1 { "s" } else { "" }) }

/// The first names of a list, and how many more.
fn some(names: &[String]) -> String {
    if names.len() > 3 { format!("{} et {}", names[..3].join(", "), plural(names.len() - 3, "autre")) } else { names.join(", ") }
}

/// How many programs start with Windows, those that hide in a strange place, and those that nobody signed.
fn startup(eyes: &dyn Eyes) -> (usize, Vec<String>, Vec<String>) {
    let mut found: Vec<(String, PathBuf)> = vec![];
    for (root, key, approved) in [(Machine, RUN, "Run"), (User, RUN, "Run"), (Machine, r"SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Run", "Run32")] {
        let Found::Yes(names) = eyes.names(root, key, false) else { continue };
        for name in names {
            // An odd first byte means that the person switched it off in the settings.
            if matches!(eyes.bytes(root, &format!(r"SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\{approved}"), &name), Found::Yes(bytes) if bytes.first().is_some_and(|byte| byte % 2 == 1)) { continue; }
            // It does not have to be afraid of itself.
            if let Some(path) = eyes.text(root, key, &name).or(String::new()).as_str().into_program().filter(|path| std::env::current_exe().map_or(true, |me| me != *path)) { found.push((name, path)); }
        }
    }
    found.extend(eyes.startup_files().into_iter().map(|path| (path.file_name().unwrap_or_default().to_string_lossy().into_owned(), path)));
    let (mut count, mut strange, mut unsigned) = (0, vec![], vec![]);
    for (name, path) in &found {
        let short = path.file_stem().map_or(name.clone(), |stem| stem.to_string_lossy().into_owned());
        let place = path.to_string_lossy().to_lowercase();
        let Some(signature) = eyes.signature(path) else { continue };
        count += 1;
        if signature == Signature::Broken || ([r"\temp\", r"\downloads\", r"\users\public\"].iter().any(|folder| place.contains(folder)) && !matches!(signature, Signature::Valid(_))) { strange.push(short); }
        else if signature == Signature::Missing { unsigned.push(short); }
    }
    (count, strange, unsigned)
}

trait IntoProgram { fn into_program(self) -> Option<PathBuf>; }
impl IntoProgram for &str { fn into_program(self) -> Option<PathBuf> { program(self) } }

/// Installed programs that are known to be dangerous, and why.
fn outdated(eyes: &dyn Eyes) -> Vec<(String, &'static str)> {
    const LIST: &str = r"Microsoft\Windows\CurrentVersion\Uninstall";
    let mut out: Vec<(String, &'static str)> = vec![];
    for (root, base) in [(Machine, format!(r"SOFTWARE\{LIST}")), (Machine, format!(r"SOFTWARE\WOW6432Node\{LIST}")), (User, format!(r"SOFTWARE\{LIST}"))] {
        let Found::Yes(keys) = eyes.names(root, &base, true) else { continue };
        for key in keys {
            let key = format!(r"{base}\{key}");
            let Found::Yes(name) = eyes.text(root, &key, "DisplayName") else { continue };
            let version = eyes.text(root, &key, "DisplayVersion").or(String::new());
            for (start, safe, why) in OLD {
                if name.starts_with(start) && (safe.is_empty() || older(&version, safe)) {
                    // The language at the end of the name adds nothing.
                    let short = name.split(" - ").next().unwrap_or(&name).split(" (").next().unwrap_or(&name).to_string();
                    if !out.iter().any(|(known, _)| *known == short) { out.push((short, why)); }
                }
            }
        }
    }
    out
}

/// How bright each ring is, from the worst thing found in it.
pub fn rings(checks: &[Check]) -> [f32; 10] {
    std::array::from_fn(|ring| match checks.iter().filter(|check| check.ring == ring).map(|check| check.state).max() { Some(Bad) => 0., Some(Weak) => 0.45, _ => 1. })
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use std::collections::HashMap;

    /// A computer imagined for a test. Everything is well, except what is written in the maps.
    #[derive(Default)]
    pub struct Dream {
        pub numbers: HashMap<(Root, String, String), Found<u32>>,
        pub texts: HashMap<(Root, String, String), String>,
        pub lists: HashMap<(Root, String), Vec<String>>,
        pub off: bool,
        pub patched: f64,
        pub disk: i32,
        pub doors: Vec<(u16, String)>,
        pub unsigned: Vec<PathBuf>,
    }
    fn name(root: Root, key: &str, value: &str) -> (Root, String, String) { (root, key.into(), value.into()) }
    const NOW: i64 = (134_774 + 20_816) * 864_000_000_000;

    impl Eyes for Dream {
        fn number(&self, root: Root, key: &str, value: &str) -> Found<u32> { self.numbers.get(&name(root, key, value)).cloned().unwrap_or(match value { "UEFISecureBootEnabled" | "Count" | "Enabled" | "RunAsPPL" | "PUAProtection" | "EnableControlledFolderAccess" | "DisableAutoplay" => Found::Yes(1), "HideFileExt" | "fAllowToGetHelp" => Found::Yes(0), _ => Found::No }) }
        fn text(&self, root: Root, key: &str, value: &str) -> Found<String> { self.texts.get(&name(root, key, value)).cloned().map_or_else(|| match value { "CurrentBuildNumber" => Found::Yes("26200".into()), "EditionID" => Found::Yes("Professional".into()), _ => Found::No }, Found::Yes) }
        fn bytes(&self, _: Root, _: &str, value: &str) -> Found<Vec<u8>> { if matches!(value, "SignaturesLastUpdated" | "LastScanRun") { Found::Yes((NOW - 864_000_000_000).to_le_bytes().to_vec()) } else { Found::No } }
        fn names(&self, root: Root, key: &str, _: bool) -> Found<Vec<String>> { self.lists.get(&(root, key.to_string())).cloned().map_or(Found::No, Found::Yes) }
        fn antivirus(&self) -> Option<Vec<win::Guard>> { Some(vec![win::Guard { name: "Antivirus Microsoft Defender".into(), on: !self.off, fresh: true }]) }
        fn healthy(&self, _: u32) -> Option<bool> { Some(!self.off) }
        fn patched(&self) -> Option<f64> { Some(self.patched) }
        fn encryption(&self) -> Vec<(char, Option<i32>)> { vec![('C', Some(if self.disk == 0 { 1 } else { self.disk })), ('D', Some(1))] }
        fn doors(&self) -> Vec<(u16, String)> { self.doors.clone() }
        fn startup_files(&self) -> Vec<PathBuf> { vec![] }
        fn signature(&self, path: &Path) -> Option<Signature> { Some(if self.unsigned.iter().any(|other| other == path) { Signature::Missing } else { Signature::Valid("Exemple".into()) }) }
        fn now(&self) -> i64 { NOW }
    }

    fn state(eyes: &Dream, id: &str) -> State { look(eyes).into_iter().find(|check| check.id == id).unwrap_or_else(|| panic!("{id}")).state }

    #[test]
    fn a_healthy_computer_has_ten_bright_rings() {
        let checks = look(&Dream::default());
        let wrong: Vec<_> = checks.iter().filter(|check| check.state != Good).map(|check| (check.id, check.state, &check.seen)).collect();
        assert!(wrong.is_empty(), "{wrong:?}");
        assert_eq!(rings(&checks), [1.; 10]);
        assert!(checks.len() >= 40);
        let mut ids: Vec<_> = checks.iter().map(|check| check.id).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), checks.len());
        for check in &checks { assert!(!check.seen.is_empty() && !check.why.is_empty() && check.how.len() > 10 && !check.page.is_empty(), "{}", check.id); }
    }

    #[test]
    fn each_mistake_is_seen_and_only_that_one() {
        let set = |root, key: &str, value: &str, number| Dream { numbers: HashMap::from([(name(root, key, value), Found::Yes(number))]), ..Default::default() };
        let public = format!(r"{FIRE}\PublicProfile");
        for (id, wanted, eyes) in [
            ("feu-entrees", Bad, set(Machine, &public, "DefaultInboundAction", 0)),
            ("av-direct", Bad, set(Machine, DEFENDER_LIVE, "DisableRealtimeMonitoring", 1)), ("av-verrou", Weak, set(Machine, DEFENDER_FEATURES, "TamperProtection", 4)), ("av-indesirables", Advice, set(Machine, DEFENDER, "PUAProtection", 2)),
            ("extensions", Advice, set(User, EXPLORER, "HideFileExt", 1)), ("maj-service", Bad, set(Machine, r"SYSTEM\CurrentControlSet\Services\wuauserv", "Start", 4)), ("secure-boot", Bad, set(Machine, r"SYSTEM\CurrentControlSet\Control\SecureBoot\State", "UEFISecureBootEnabled", 0)),
            ("uac", Bad, set(Machine, SYSTEM, "EnableLUA", 0)), ("uac-question", Bad, set(Machine, SYSTEM, "ConsentPromptBehaviorAdmin", 0)), ("bureau-distance", Weak, set(Machine, TERMINAL, "fDenyTSConnections", 0)),
            ("partage-ancien", Bad, set(Machine, r"SYSTEM\CurrentControlSet\Services\LanmanServer\Parameters", "SMB1", 1)), ("noyau", Weak, set(Machine, HVCI, "Enabled", 0)), ("secrets-clairs", Bad, set(Machine, r"SYSTEM\CurrentControlSet\Control\SecurityProviders\WDigest", "UseLogonCredential", 1)),
            ("disque", Bad, Dream { disk: 2, ..Default::default() }), ("maj-date", Weak, Dream { patched: 60., ..Default::default() }), ("maj-date", Bad, Dream { patched: 100., ..Default::default() }), ("portes", Advice, Dream { doors: vec![(27036, "steam.exe".into())], ..Default::default() }),
        ] {
            let wrong: Vec<_> = look(&eyes).into_iter().filter(|check| check.state != Good).map(|check| (check.id, check.state)).collect();
            assert_eq!(wrong, [(id, wanted)]);
        }
        let mut dark = set(Machine, &public, "EnableFirewall", 0);
        dark.off = true;
        assert_eq!((state(&dark, "feu-public"), state(&dark, "av-actif")), (Bad, Bad));
        assert_eq!(rings(&look(&dark))[..2], [0., 0.]);
        // Another firewall took the place of the one of Windows: nothing to fear.
        dark.off = false;
        assert_eq!(state(&dark, "feu-public"), Good);
    }

    #[test]
    fn what_windows_hides_is_never_called_good_nor_bad() {
        let eyes = Dream { numbers: HashMap::from([(name(Machine, SYSTEM, "EnableLUA"), Found::Hidden)]), ..Default::default() };
        assert_eq!(state(&eyes, "uac"), Hidden);
        assert_eq!(rings(&look(&eyes))[7], 1.);
    }

    #[test]
    fn versions_and_dates_are_right() {
        for (build, edition, wanted) in [("26200", "Core", Good), ("26100", "Professional", Bad), ("26100", "Enterprise", Good), ("19045", "Core", Bad), ("22631", "Education", Bad), ("28000", "Core", Good), ("99999", "Core", Good), ("", "", Hidden)] {
            let eyes = Dream { texts: HashMap::from([(name(Machine, VERSION, "CurrentBuildNumber"), build.into()), (name(Machine, VERSION, "EditionID"), edition.into())]), ..Default::default() };
            assert_eq!(state(&eyes, "version"), wanted, "{build} {edition}");
        }
        for (day, wanted) in [("2027-01-20T10:00:00Z", Weak), ("2026-12-01T10:00:00Z", Good), ("bizarre", Good), ("2026-99-99", Good)] {
            assert_eq!(state(&Dream { texts: HashMap::from([(name(Machine, PAUSE, "PauseUpdatesExpiryTime"), day.into())]), ..Default::default() }, "maj-pause"), wanted, "{day}");
        }
        assert!(older("24.09", &[25, 1]) && !older("25.01", &[25, 1]) && !older("25.01.00.0", &[25, 1]) && older("3.0.9", &[3, 0, 21]) && !older("", &[1]));
    }

    #[test]
    fn programs_are_examined() {
        assert_eq!(program(r#""C:\a b\c.exe" --x"#), Some(r"C:\a b\c.exe".into()));
        assert_eq!(program(r"C:\a b\C.EXE /q"), Some(r"C:\a b\C.EXE".into()));
        assert_eq!((program(""), program("\""), program("rien")), (None, None, None));
        let key = |name: &str| format!(r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\{name}");
        let mut eyes = Dream { lists: HashMap::from([((Machine, r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall".into()), vec!["a".into(), "b".into(), "c".into()]), ((User, RUN.into()), vec!["Jeu".into(), "Virus".into()])]), ..Default::default() };
        for (id, title, version) in [("a", "VLC media player", "3.0.18"), ("b", "7-Zip 25.01 (x64)", "25.01"), ("c", "Microsoft Office Professional Plus 2019 - fr-fr", "16.0")] { eyes.texts.insert(name(Machine, &key(id), "DisplayName"), title.into()); eyes.texts.insert(name(Machine, &key(id), "DisplayVersion"), version.into()); }
        assert_eq!(outdated(&eyes).into_iter().map(|(name, _)| name).collect::<Vec<_>>(), ["VLC media player", "Microsoft Office Professional Plus 2019"]);
        eyes.texts.insert(name(User, RUN, "Jeu"), r"C:\Jeux\jeu.exe".into());
        eyes.texts.insert(name(User, RUN, "Virus"), r"C:\Users\moi\AppData\Local\Temp\a.exe".into());
        assert_eq!(state(&eyes, "demarrage"), Good);
        eyes.unsigned = vec![r"C:\Jeux\jeu.exe".into()];
        assert_eq!(state(&eyes, "demarrage"), Advice);
        eyes.unsigned.push(r"C:\Users\moi\AppData\Local\Temp\a.exe".into());
        assert_eq!(state(&eyes, "demarrage"), Weak);
    }

    /// Prints what this computer says. Nothing is expected: every computer is different.
    #[test]
    fn this_computer_can_be_read() {
        win::prepare_objects();
        let start = std::time::Instant::now();
        let checks = look(&Windows);
        for check in &checks { println!("{:>2} {:<8} {} : {}", check.ring + 1, check.state.name(), check.title, check.seen); }
        println!("{} contrôles en {:?}, anneaux {:?}", checks.len(), start.elapsed(), rings(&checks));
        assert!(checks.iter().filter(|check| check.state == Hidden).count() < 12);
    }
}
