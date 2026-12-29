//! Thinks like a pirate. Each attack is a road with walls across it, and each wall is made of
//! protections: it falls as soon as one of them is missing. The attack arrives when no wall is left.
//!
//! It is a model made to understand, not a proof: nothing is ever tried on the computer.

use crate::{checks::{Check, State}, json::Json, map};

pub struct Wall {
    /// What the pirate does here.
    pub act: &'static str,
    /// Why it does not work when the wall stands.
    pub holds: &'static str,
    pub needs: &'static [&'static str],
}
pub struct Attack { pub id: &'static str, pub title: &'static str, pub start: &'static str, pub goal: &'static str, pub walls: &'static [Wall] }

const fn wall(act: &'static str, holds: &'static str, needs: &'static [&'static str]) -> Wall { Wall { act, holds, needs } }

pub const ATTACKS: [Attack; 12] = [
    Attack { id: "facture", title: "La fausse facture", start: "Tu reçois un mail pressé : « facture impayée », avec un fichier joint", goal: "Il se sert de ta session comme si c’était la sienne", walls: &[
        wall("Le fichier s’appelle facture.pdf.exe, mais Windows cache la fin", "Tu vois « .exe » : ce n’est pas une facture", &["extensions"]),
        wall("Tu l’ouvres, et le programme inconnu démarre", "SmartScreen t’arrête avec son écran bleu", &["filtre"]),
        wall("Il s’installe avant que l’antivirus réagisse", "L’antivirus le reconnaît et le met en quarantaine", &["av-actif", "av-direct", "av-liste", "av-nuage"]),
    ] },
    Attack { id: "rancon", title: "Le rançongiciel", start: "Tu télécharges un jeu gratuit sur un site douteux", goal: "Tes photos sont chiffrées, et il demande de l’argent", walls: &[
        wall("Le virus est caché dans l’installateur", "L’antivirus le voit dans le fichier", &["av-actif", "av-direct", "av-liste", "av-exclusions"]),
        wall("Il essaie d’éteindre l’antivirus", "Le verrou et la liste noire des pilotes l’en empêchent", &["av-verrou", "pilotes-interdits"]),
        wall("Il réécrit tes documents un par un", "Seuls les programmes connus peuvent toucher à ces dossiers", &["av-rancon"]),
    ] },
    Attack { id: "ver", title: "Le ver qui voyage seul", start: "Un PC déjà infecté rejoint ton réseau. Personne ne clique sur rien", goal: "Ton PC est infecté à son tour, et cherche le suivant", walls: &[
        wall("Il frappe aux portes de tous les PC", "Le pare-feu ne répond même pas", &["feu-public", "feu-prive", "feu-domaine", "feu-entrees"]),
        wall("Il parle au vieux partage de fichiers", "SMB 1 n’existe plus ici", &["partage-ancien"]),
        wall("Il passe par un trou publié le mois dernier", "La mise à jour l’a déjà bouché", &["maj-date", "maj-relance", "maj-pause", "maj-service", "version"]),
    ] },
    Attack { id: "cafe", title: "Le voisin du café", start: "Il est sur le même Wi-Fi que toi, avec un café et un scanner de réseau", goal: "Il lit et remplace des fichiers sur ton PC", walls: &[
        wall("Il fait la liste des appareils, et de leurs portes", "Ton PC reste muet sur un réseau public", &["feu-public", "feu-entrees"]),
        wall("Il cherche un programme qui attend un appel", "Aucun programme n’écoute, à part Windows", &["portes"]),
        wall("Il propose un faux dossier partagé", "Ton PC refuse les partages sans mot de passe", &["partage-invite", "partage-ancien"]),
    ] },
    Attack { id: "robot", title: "Le robot qui devine", start: "Un robot essaie des adresses au hasard, jour et nuit", goal: "Il a ton écran, ton clavier et ta souris, depuis l’autre bout du monde", walls: &[
        wall("Il cherche une porte faite pour travailler de loin", "Aucune n’est ouverte", &["bureau-distance", "ssh", "registre-distance"]),
        wall("Le pare-feu le laisse frapper", "Le pare-feu bloque ce qui arrive sans invitation", &["feu-public", "feu-prive", "feu-entrees"]),
        wall("Il essaie les comptes sans mot de passe", "Ces comptes ne marchent que devant le PC", &["comptes-vides"]),
    ] },
    Attack { id: "technicien", title: "Le faux technicien", start: "Le téléphone sonne : « Bonjour, ici Microsoft, votre PC a un virus »", goal: "Il installe son outil, et revient quand il veut", walls: &[
        wall("Il te demande de lui montrer ton écran", "L’assistance à distance est fermée", &["assistance"]),
        wall("Il lance son programme, qui réclame tous les droits", "Windows te pose la question, et tu peux dire non", &["uac", "uac-question"]),
        wall("Il clique sur « Oui » à ta place", "L’écran assombri ne lui obéit pas", &["uac-ecran"]),
    ] },
    Attack { id: "secrets", title: "Le voleur de mots de passe", start: "Un petit programme est déjà entré, avec peu de droits", goal: "Il a tes mots de passe, et peut passer aux autres PC", walls: &[
        wall("Il demande tous les droits", "Windows ne les donne pas sans toi", &["uac", "uac-question", "installateurs"]),
        wall("Il lance Mimikatz, un outil très connu", "L’antivirus l’arrête : il le connaît par cœur", &["av-actif", "av-direct", "av-liste"]),
        wall("Il lit les mots de passe dans la mémoire", "Ils sont gardés à part, même pour un administrateur", &["secrets", "secrets-clairs", "vieux-secrets"]),
    ] },
    Attack { id: "video", title: "La vidéo piégée", start: "Un ami partage une vidéo ou une archive, sans savoir qu’elle est piégée", goal: "Un programme caché tourne avec tous les droits", walls: &[
        wall("Ton vieux lecteur l’ouvre et se fait avoir", "Le logiciel est à jour, le piège ne marche pas", &["logiciels"]),
        wall("Le code caché télécharge la suite", "L’antivirus demande en ligne, et la bloque", &["av-actif", "av-direct", "av-nuage"]),
        wall("Il monte en grade grâce à un trou de Windows", "Ce trou est déjà bouché", &["maj-date", "maj-relance", "version"]),
    ] },
    Attack { id: "fantome", title: "Le fantôme sous Windows", start: "Un virus a déjà des droits, et veut devenir invisible", goal: "Il vit sous Windows, où l’antivirus ne regarde pas", walls: &[
        wall("Il installe un pilote piégé", "Windows refuse les pilotes sans signature ou interdits", &["pilotes-test", "pilotes-interdits", "debogage"]),
        wall("Il glisse son code dans le cœur de Windows", "Le cœur est isolé, même pour lui", &["noyau"]),
        wall("Il remplace le premier programme du démarrage", "Le démarrage sécurisé ne le reconnaît pas, et s’arrête", &["secure-boot"]),
    ] },
    Attack { id: "vol", title: "Le PC volé", start: "Tu oublies ton sac dans le train", goal: "Il lit tes photos, tes mails et tes papiers", walls: &[
        wall("Il allume le PC, tout simplement", "Il faut ton code", &["ouverture-auto"]),
        wall("Il branche le disque sur un autre PC", "Le disque est illisible sans sa clé", &["disque", "disques", "puce"]),
    ] },
    Attack { id: "cle", title: "La clé USB trouvée", start: "Une clé traîne par terre, avec « Photos » écrit dessus", goal: "Un programme inconnu tourne sur ton PC", walls: &[
        wall("Tu la branches, et Windows l’ouvre tout seul", "Windows attend que tu décides", &["usb"]),
        wall("« vacances.jpg.exe » ressemble à une photo", "Tu vois « .exe » à la fin", &["extensions"]),
        wall("Le programme démarre", "L’antivirus le regarde avant", &["av-actif", "av-direct", "av-liste"]),
    ] },
    Attack { id: "dormeur", title: "L’invité qui reste", start: "Un logiciel gratuit en installe un autre, sans le dire", goal: "Il te suit pendant des mois, et ouvre la porte à d’autres", walls: &[
        wall("Il se cache dans l’installateur", "Les programmes indésirables sont bloqués", &["av-indesirables"]),
        wall("Il s’inscrit pour revenir à chaque démarrage", "Je connais tous ceux qui démarrent avec Windows", &["demarrage"]),
        wall("Il attend dans un coin que personne ne regarde", "Une analyse récente a fait le tour du PC", &["av-analyse", "av-exclusions"]),
    ] },
];

/// Something that Windows hides counts as standing: the panda does not invent dangers.
fn missing<'a>(wall: &Wall, checks: &'a [Check]) -> Vec<&'a Check> { checks.iter().filter(|check| check.state >= State::Advice && wall.needs.contains(&check.id)).collect() }

pub fn arrives(attack: &Attack, checks: &[Check]) -> bool { attack.walls.iter().all(|wall| !missing(wall, checks).is_empty()) }

/// How many attacks arrive.
pub fn arriving(checks: &[Check]) -> usize { ATTACKS.iter().filter(|attack| arrives(attack, checks)).count() }

/// What a repair would bring.
#[derive(Debug, PartialEq)]
pub struct Repair { pub id: &'static str, pub title: &'static str, /** Attacks that it makes harder. */ pub helps: usize, /** Attacks that it stops by itself. */ pub stops: usize, worth: f32 }

/// The repairs, the most useful first.
pub fn repairs(checks: &[Check]) -> Vec<Repair> {
    let mut out: Vec<Repair> = checks.iter().filter(|check| check.state >= State::Advice).map(|check| {
        let (mut helps, mut stops, mut worth) = (0, 0, match check.state { State::Bad => 3., State::Weak => 1., _ => 0. });
        for attack in &ATTACKS {
            let walls: Vec<Vec<&Check>> = attack.walls.iter().map(|wall| missing(wall, checks)).collect();
            let standing = walls.iter().filter(|missing| missing.is_empty()).count();
            for wall in walls.iter().filter(|wall| wall.iter().any(|other| other.id == check.id)) {
                helps += 1;
                // Alone in the hole, it raises the wall. With others, it only does its part.
                if standing == 0 && wall.len() == 1 { stops += 1; }
                worth += 12. / ((1 + standing * standing) * wall.len()) as f32;
            }
        }
        Repair { id: check.id, title: check.title, helps, stops, worth: worth + 20. * stops as f32 }
    }).collect();
    out.sort_by(|a, b| b.worth.total_cmp(&a.worth));
    out
}

pub fn json(checks: &[Check]) -> (Json, Json) {
    let attacks: Vec<Json> = ATTACKS.iter().map(|attack| {
        let walls: Vec<Json> = attack.walls.iter().map(|wall| map! {
            "act": wall.act, "holds": wall.holds, "stands": missing(wall, checks).is_empty(),
            "needs": wall.needs.to_vec(), "missing": missing(wall, checks).iter().map(|check| check.id).collect::<Vec<_>>(),
        }).collect();
        map! { "id": attack.id, "title": attack.title, "start": attack.start, "goal": attack.goal, "arrives": arrives(attack, checks), "walls": walls }
    }).collect();
    let repairs: Vec<Json> = repairs(checks).iter().map(|repair| map! { "id": repair.id, "helps": repair.helps, "stops": repair.stops }).collect();
    (attacks.into(), repairs.into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{advice, checks::{look, tests::Dream}};

    fn broken(ids: &[(&str, State)]) -> Vec<Check> {
        let mut checks = look(&Dream::default());
        for (id, state) in ids { checks.iter_mut().find(|check| check.id == *id).unwrap().state = *state; }
        checks
    }

    #[test]
    fn every_protection_is_explained_and_stops_something() {
        let checks = look(&Dream::default());
        for check in &checks {
            assert_eq!(advice::about(check.id).id, check.id);
            assert!(ATTACKS.iter().any(|attack| attack.walls.iter().any(|wall| wall.needs.contains(&check.id))), "{} ne sert à rien", check.id);
        }
        assert_eq!(checks.len(), advice::ALL.len());
        for id in ATTACKS.iter().flat_map(|attack| attack.walls).flat_map(|wall| wall.needs) { assert!(checks.iter().any(|check| check.id == *id), "{id} n’existe pas"); }
        for advice in &advice::ALL {
            assert!(!advice.steps.is_empty() && advice.minutes > 0, "{}", advice.id);
            // A bubble has little room, and says no more than two short sentences.
            assert!(advice.say.chars().count() < 100 && !advice.say.ends_with('.'), "{}", advice.say);
        }
    }

    #[test]
    fn an_attack_arrives_when_no_wall_is_left() {
        assert_eq!(arriving(&broken(&[])), 0);
        assert!(repairs(&broken(&[])).is_empty());
        assert_eq!(arriving(&broken(&[("disque", State::Bad)])), 0);
        assert_eq!(arriving(&broken(&[("disque", State::Bad), ("ouverture-auto", State::Bad)])), 1);
        // What Windows hides is not a hole.
        assert_eq!(arriving(&broken(&[("disque", State::Hidden), ("ouverture-auto", State::Bad)])), 0);
    }

    #[test]
    fn the_most_useful_repair_comes_first() {
        // Without antivirus, almost every road is shorter.
        let checks = broken(&[("usb", State::Advice), ("av-actif", State::Bad), ("assistance", State::Advice)]);
        assert_eq!(repairs(&checks)[0].id, "av-actif");
        // One repair closes the road, the other only one half of a hole.
        let checks = broken(&[("ouverture-auto", State::Weak), ("disque", State::Weak), ("puce", State::Weak)]);
        let best = repairs(&checks);
        assert_eq!((best[0].id, best[0].stops, best[1].stops), ("ouverture-auto", 1, 0));
    }
}
