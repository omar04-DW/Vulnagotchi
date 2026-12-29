// Written by tools/demo.py, from src/advice.rs, src/attacks.rs and src/checks.rs.
export const RINGS = [
 {
  "name": "Pare-feu",
  "about": "Il garde les portes du PC et arrête ce qui arrive du réseau sans être invité"
 },
 {
  "name": "Antivirus",
  "about": "Il regarde chaque programme avant de le laisser démarrer"
 },
 {
  "name": "Antivirus à jour",
  "about": "Il ne reconnaît que les virus qu’on lui a appris"
 },
 {
  "name": "Mises à jour",
  "about": "Elles bouchent les trous que les pirates connaissent déjà"
 },
 {
  "name": "Versions encore suivies",
  "about": "Un logiciel abandonné garde ses trous pour toujours"
 },
 {
  "name": "Disque chiffré",
  "about": "Sans ton code, le contenu du disque est illisible"
 },
 {
  "name": "Démarrage sécurisé",
  "about": "Il vérifie que Windows n’a pas été remplacé avant même son lancement"
 },
 {
  "name": "Contrôle des changements",
  "about": "Windows te demande avant de laisser un programme tout modifier"
 },
 {
  "name": "Accès à distance fermé",
  "about": "Personne n’entre dans le PC depuis un autre appareil"
 },
 {
  "name": "Mémoire protégée",
  "about": "Les mots de passe et le cœur de Windows sont gardés à part"
 }
];
export const CHECKS = [
 {
  "id": "feu-public",
  "ring": 0,
  "title": "Pare-feu sur les réseaux publics",
  "why": "Sans lui, n’importe quel appareil du même réseau peut frapper aux portes du PC. Dans un café ou à l’école, ça fait beaucoup d’inconnus.",
  "say": "Dehors, la porte de ton PC est grande ouverte. On la referme ?",
  "pirate": "Assis dans le même café que toi, il fait la liste des appareils du Wi-Fi, repère le tien et essaie ses portes une par une.",
  "steps": [
   "Clique sur « Réseau public »",
   "Mets « Pare-feu Microsoft Defender » sur Activé",
   "Vérifie que la page affiche une coche verte"
  ],
  "change": "Rien ne change au quotidien. Windows te demandera parfois si un programme peut recevoir des appels du réseau",
  "minutes": 1,
  "restart": false
 },
 {
  "id": "feu-prive",
  "ring": 0,
  "title": "Pare-feu à la maison",
  "why": "Sans lui, n’importe quel appareil du même réseau peut frapper aux portes du PC. Dans un café ou à l’école, ça fait beaucoup d’inconnus.",
  "say": "Même à la maison, j’aime bien que la porte soit fermée",
  "pirate": "Il infecte d’abord un appareil mal protégé de la maison, comme une vieille caméra, puis passe de là à ton PC.",
  "steps": [
   "Clique sur « Réseau privé »",
   "Mets « Pare-feu Microsoft Defender » sur Activé",
   "Vérifie que la page affiche une coche verte"
  ],
  "change": "Rien ne change au quotidien. Windows te demandera parfois si un programme peut recevoir des appels du réseau",
  "minutes": 1,
  "restart": false
 },
 {
  "id": "feu-domaine",
  "ring": 0,
  "title": "Pare-feu au travail",
  "why": "Sans lui, n’importe quel appareil du même réseau peut frapper aux portes du PC. Dans un café ou à l’école, ça fait beaucoup d’inconnus.",
  "say": "Le pare-feu du travail dort. Il te servira le jour où tu y brancheras ce PC",
  "pirate": "Dans une entreprise, un seul PC infecté essaie tous les autres. Sans pare-feu, le tien répond.",
  "steps": [
   "Clique sur « Réseau avec domaine »",
   "Mets « Pare-feu Microsoft Defender » sur Activé"
  ],
  "change": "Rien à la maison : ce réglage ne sert que sur le réseau d’une entreprise",
  "minutes": 1,
  "restart": false
 },
 {
  "id": "feu-entrees",
  "ring": 0,
  "title": "Ce qui arrive est bloqué d’abord",
  "why": "Un pare-feu allumé mais réglé sur « tout laisser entrer » ne sert à rien.",
  "say": "J’ai un portier, mais il laisse entrer tout le monde",
  "pirate": "Il n’a rien à contourner : le pare-feu est allumé, mais il répond oui à chaque visiteur.",
  "steps": [
   "À droite, clique sur « Propriétés »",
   "Dans chaque onglet de profil, mets « Connexions entrantes » sur « Bloquer (par défaut) »",
   "Clique sur « OK »"
  ],
  "change": "Rien ne change au quotidien. Windows te demandera parfois si un programme peut recevoir des appels du réseau",
  "minutes": 2,
  "restart": false
 },
 {
  "id": "av-actif",
  "ring": 1,
  "title": "Un antivirus veille",
  "why": "C’est lui qui arrête un fichier piégé avant qu’il démarre. Sans antivirus, un seul mauvais clic suffit.",
  "say": "Je suis tout seul à surveiller, et je n’ai que deux petites pattes",
  "pirate": "Il t’envoie un fichier connu de tous les antivirus. Comme aucun ne regarde, il s’installe sans se cacher.",
  "steps": [
   "Ouvre « Protection contre les virus et menaces »",
   "Clique sur « Activer »",
   "Si un autre antivirus est installé mais périmé, désinstalle-le : Defender reprend alors sa place"
  ],
  "change": "Le PC regarde les fichiers à ta place. Sur une machine récente, on ne sent pas la différence",
  "minutes": 2,
  "restart": false
 },
 {
  "id": "av-direct",
  "ring": 1,
  "title": "Protection en temps réel",
  "why": "Sans elle, l’antivirus ne regarde que lorsqu’on le lui demande : trop tard.",
  "say": "Mon garde du corps regarde ailleurs. Tu lui demandes de revenir ?",
  "pirate": "Son fichier démarre, vole tes mots de passe et s’efface. L’analyse du dimanche ne trouvera plus rien.",
  "steps": [
   "Sous « Paramètres de protection contre les virus et menaces », clique sur « Gérer les paramètres »",
   "Allume « Protection en temps réel »"
  ],
  "change": "Chaque fichier est regardé à l’ouverture. C’est presque toujours invisible",
  "minutes": 1,
  "restart": false
 },
 {
  "id": "av-verrou",
  "ring": 1,
  "title": "Protection contre les falsifications",
  "why": "La première chose que fait un virus moderne est d’éteindre l’antivirus. Ce verrou l’en empêche.",
  "say": "Un virus pourrait éteindre mon garde du corps. Il lui faut un verrou",
  "pirate": "Avant de faire du bruit, il lance une petite commande qui éteint l’antivirus. Sans ce verrou, elle marche.",
  "steps": [
   "Clique sur « Gérer les paramètres »",
   "Descends et allume « Protection contre les falsifications »"
  ],
  "change": "Rien du tout. Toi, tu peux toujours changer les réglages dans cette page",
  "minutes": 1,
  "restart": false
 },
 {
  "id": "av-nuage",
  "ring": 1,
  "title": "Réponse rapide aux nouveaux virus",
  "why": "Un virus sorti ce matin n’est pas encore dans la liste. L’antivirus peut alors demander en ligne si quelqu’un l’a déjà vu.",
  "say": "Je ne reconnais pas les virus sortis ce matin. En ligne, on les connaît déjà",
  "pirate": "Il change un peu son virus chaque jour. La liste de ton PC a toujours quelques heures de retard sur lui.",
  "steps": [
   "Clique sur « Gérer les paramètres »",
   "Allume « Protection dans le cloud »"
  ],
  "change": "Quand un fichier est inconnu, son empreinte est envoyée à Microsoft pour être comparée",
  "minutes": 1,
  "restart": false
 },
 {
  "id": "av-indesirables",
  "ring": 1,
  "title": "Blocage des programmes indésirables",
  "why": "Ce ne sont pas des virus, mais ils ajoutent des publicités, changent ta page d’accueil ou fouillent tes habitudes.",
  "say": "Des petits programmes collants peuvent encore s’installer",
  "pirate": "Il cache une barre de publicité dans l’installateur d’un logiciel gratuit, avec une case déjà cochée.",
  "steps": [
   "Sous « Blocage des applications potentiellement indésirables », allume l’interrupteur",
   "Coche « Bloquer les applications »",
   "Coche « Bloquer les téléchargements »"
  ],
  "change": "Certains installateurs gratuits seront refusés. Tu pourras toujours les autoriser un par un",
  "minutes": 1,
  "restart": false
 },
 {
  "id": "av-rancon",
  "ring": 1,
  "title": "Dossiers protégés contre le chantage",
  "why": "Un rançongiciel chiffre tes photos et demande de l’argent. Cette option l’empêche d’y toucher. Elle peut aussi gêner certains jeux : à toi de voir.",
  "say": "Tes photos n’ont pas de coffre. Un rançongiciel pourrait les enfermer",
  "pirate": "Il chiffre tes documents en quelques minutes, puis affiche un message : tant d’argent, ou tu perds tout.",
  "steps": [
   "Allume « Dispositif d’accès contrôlé aux dossiers »",
   "Clique sur « Dossiers protégés » et vérifie que tes documents importants y sont",
   "Si un programme de confiance est bloqué, ajoute-le dans « Autoriser une application »"
  ],
  "change": "Un jeu ou un vieux logiciel peut ne plus réussir à enregistrer. Il suffit de l’autoriser une fois",
  "minutes": 3,
  "restart": false
 },
 {
  "id": "av-exclusions",
  "ring": 1,
  "title": "Endroits que l’antivirus ne regarde pas",
  "why": "Un virus installé dans un dossier exclu est invisible. Certains tutoriels de jeux piratés demandent justement d’ajouter une exclusion.",
  "say": "Il y a des coins où je n’ai pas le droit de regarder",
  "pirate": "Son tutoriel de jeu gratuit te demande d’ajouter une exclusion « pour que ça marche ». Le virus s’installe exactement là.",
  "steps": [
   "Clique sur « Gérer les paramètres »",
   "Descends jusqu’à « Exclusions », puis « Ajouter ou supprimer des exclusions »",
   "Clique sur chaque ligne que tu ne reconnais pas, puis sur « Supprimer »"
  ],
  "change": "L’antivirus regarde de nouveau ces endroits. S’il y trouve quelque chose, c’est une bonne nouvelle",
  "minutes": 2,
  "restart": false
 },
 {
  "id": "filtre",
  "ring": 1,
  "title": "Filtre des téléchargements inconnus",
  "why": "C’est l’écran bleu « Windows a protégé votre ordinateur ». Il s’affiche quand un programme n’a presque jamais été vu.",
  "say": "Plus personne ne te prévient quand un programme est inconnu",
  "pirate": "Il fabrique un faux installateur, avec le bon logo. Sans le filtre, un double clic suffit.",
  "steps": [
   "Allume « Vérifier les applications et les fichiers »",
   "Allume aussi « SmartScreen pour Microsoft Edge »"
  ],
  "change": "Un écran bleu apparaît quand un programme est très rare. Tu peux passer outre si tu es sûr de toi",
  "minutes": 1,
  "restart": false
 },
 {
  "id": "demarrage",
  "ring": 1,
  "title": "Programmes lancés avec Windows",
  "why": "Un virus veut revenir après chaque redémarrage, alors il s’inscrit ici. Une signature prouve qui a fait le programme.",
  "say": "Quelqu’un se réveille avec Windows et je ne sais pas qui c’est",
  "pirate": "Son virus s’inscrit ici pour revenir à chaque démarrage, avec un nom banal comme « updater ».",
  "steps": [
   "Lis la liste et cherche les noms que tu ne connais pas",
   "Éteins l’interrupteur à côté",
   "Redémarre quand tu veux : si quelque chose te manque, rallume-le"
  ],
  "change": "Le PC démarre souvent plus vite. Aucun programme n’est effacé",
  "minutes": 3,
  "restart": false
 },
 {
  "id": "usb",
  "ring": 1,
  "title": "Ouverture automatique des clés USB",
  "why": "Une clé trouvée par terre est un piège classique. Mieux vaut décider toi-même quand l’ouvrir.",
  "say": "Quand on branche une clé, Windows se jette dessus. Moi, je renifle d’abord",
  "pirate": "Il laisse tomber une clé sur un parking, avec « Photos » écrit dessus, et compte sur la curiosité.",
  "steps": [
   "Éteins « Utiliser l’exécution automatique pour tous les médias et périphériques »"
  ],
  "change": "Tu ouvriras tes clés toi-même, depuis l’Explorateur",
  "minutes": 1,
  "restart": false
 },
 {
  "id": "extensions",
  "ring": 1,
  "title": "Vrai nom des fichiers",
  "why": "« facture.pdf.exe » s’affiche « facture.pdf » : tu crois ouvrir un document, et tu lances un programme.",
  "say": "On me cache la fin des noms. C’est là que les pièges se cachent aussi",
  "pirate": "Il t’envoie « facture.pdf.exe ». Windows n’affiche que « facture.pdf », avec un faux dessin de document.",
  "steps": [
   "Ouvre l’Explorateur de fichiers",
   "En haut, clique sur « Afficher », puis encore « Afficher »",
   "Coche « Extensions de noms de fichiers »"
  ],
  "change": "Tu verras .pdf, .jpg ou .exe après chaque nom. Un document ne finit jamais par .exe",
  "minutes": 1,
  "restart": false
 },
 {
  "id": "av-liste",
  "ring": 2,
  "title": "Liste des virus connus",
  "why": "Des milliers de nouveaux virus sortent chaque jour. Une vieille liste ne les connaît pas.",
  "say": "Ma liste de méchants est vieille. Je risque d’en laisser passer un",
  "pirate": "Il utilise un virus de la semaine dernière. Tous les PC à jour le connaissent, sauf le tien.",
  "steps": [
   "Ouvre « Protection contre les virus et menaces »",
   "Descends jusqu’à « Mises à jour de la protection », puis clique sur ce lien",
   "Clique sur « Rechercher les mises à jour »"
  ],
  "change": "Rien : la liste se met à jour toute seule ensuite",
  "minutes": 2,
  "restart": false
 },
 {
  "id": "av-analyse",
  "ring": 2,
  "title": "Dernière analyse du PC",
  "why": "Un virus peut dormir dans un fichier arrivé avant que l’antivirus sache le reconnaître.",
  "say": "Ça fait longtemps que je n’ai pas fait le tour de la maison",
  "pirate": "Son virus est arrivé il y a deux mois, quand personne ne le connaissait. Depuis, il attend.",
  "steps": [
   "Ouvre « Protection contre les virus et menaces »",
   "Clique sur « Analyse rapide »",
   "Continue ce que tu faisais : elle travaille toute seule"
  ],
  "change": "Le PC peut être un peu plus lent pendant quelques minutes",
  "minutes": 5,
  "restart": false
 },
 {
  "id": "maj-date",
  "ring": 3,
  "title": "Dernière grosse mise à jour",
  "why": "Chaque mois, Microsoft publie la liste des trous qu’il a bouchés. Les pirates la lisent aussi, et cherchent les PC en retard.",
  "say": "Ma dernière grosse mise à jour commence à dater. Les pirates, eux, sont à jour",
  "pirate": "Il compare la correction de Microsoft avec l’ancienne version, trouve le trou, et cherche les PC qui ne l’ont pas encore bouché.",
  "steps": [
   "Clique sur « Rechercher des mises à jour »",
   "Clique sur « Tout télécharger et installer »",
   "Redémarre quand Windows te le propose"
  ],
  "change": "Un redémarrage de quelques minutes. Tes fichiers ne bougent pas",
  "minutes": 20,
  "restart": true
 },
 {
  "id": "maj-relance",
  "ring": 3,
  "title": "Redémarrage en attente",
  "why": "Tant que le PC n’a pas redémarré, le trou est toujours ouvert, même si la mise à jour est téléchargée.",
  "say": "J’ai reçu mon remède, mais il ne marche qu’après une petite sieste",
  "pirate": "Le trou est public et la correction dort sur ton disque. Tant que tu ne redémarres pas, il peut encore passer.",
  "steps": [
   "Enregistre ton travail",
   "Clique sur « Redémarrer maintenant »",
   "Si le bouton n’y est pas : menu Démarrer, « Marche/Arrêt », puis « Mettre à jour et redémarrer »"
  ],
  "change": "Quelques minutes d’attente, puis la réparation est vraiment en place",
  "minutes": 5,
  "restart": true
 },
 {
  "id": "maj-pause",
  "ring": 3,
  "title": "Mises à jour en pause",
  "why": "Pendant la pause, les nouveaux trous restent ouverts.",
  "say": "On a mis mes remèdes en pause. Je peux les reprendre ?",
  "pirate": "Il sait que chaque deuxième mardi du mois, de nouveaux trous sont publiés. Il essaie dès le lendemain.",
  "steps": [
   "Clique sur « Reprendre les mises à jour »",
   "Laisse Windows installer ce qui attend"
  ],
  "change": "Les mises à jour reviennent. Tu peux choisir tes heures d’activité pour ne pas être dérangé",
  "minutes": 1,
  "restart": false
 },
 {
  "id": "maj-service",
  "ring": 3,
  "title": "Windows Update peut travailler",
  "why": "Certains « optimiseurs » le désactivent pour gagner un peu de vitesse. Le PC ne reçoit alors plus aucune correction.",
  "say": "Je n’arrive plus à recevoir de remèdes. Quelqu’un a coupé la livraison",
  "pirate": "Il n’a qu’à attendre : chaque mois, ton PC a quelques trous de plus que les autres.",
  "steps": [
   "Dans la liste, trouve « Windows Update »",
   "Fais un double clic dessus",
   "Mets « Type de démarrage » sur « Manuel »",
   "Clique sur « Démarrer », puis sur « OK »"
  ],
  "change": "Les mises à jour marchent de nouveau. La première peut être longue",
  "minutes": 3,
  "restart": false
 },
 {
  "id": "version",
  "ring": 4,
  "title": "Version de Windows",
  "why": "Après cette date, Microsoft ne bouche plus les trous. Le PC marche toujours, mais il devient plus fragile chaque mois.",
  "say": "Mon Windows ne recevra bientôt plus de remèdes, ou n’en reçoit déjà plus",
  "pirate": "Quand une version est abandonnée, il garde ses trous précieusement : plus personne ne les bouchera.",
  "steps": [
   "Cherche la ligne de la nouvelle version, comme « Windows 11, version 25H2 »",
   "Clique sur « Télécharger et installer »",
   "Si elle n’est pas proposée, clique d’abord sur « Rechercher des mises à jour »"
  ],
  "change": "Le PC redémarre plusieurs fois. Tes fichiers et tes programmes restent là",
  "minutes": 45,
  "restart": true
 },
 {
  "id": "logiciels",
  "ring": 4,
  "title": "Logiciels dépassés",
  "why": "Un vieux lecteur vidéo ou un vieux logiciel d’archives suffit : on t’envoie un fichier piégé, tu l’ouvres, et c’est fini.",
  "say": "Un de tes logiciels est trop vieux, et ses trous sont connus",
  "pirate": "Il fabrique une vidéo ou une archive piégée pour cette vieille version. Tu l’ouvres, et son programme démarre.",
  "steps": [
   "Dans la liste, trouve le logiciel que je nomme",
   "S’il ne te sert plus : clique sur les trois points, puis « Désinstaller »",
   "Sinon, va sur le site officiel et installe la dernière version"
  ],
  "change": "Le même logiciel, sans les trous. Tes documents restent lisibles",
  "minutes": 5,
  "restart": false
 },
 {
  "id": "disque",
  "ring": 5,
  "title": "Disque de Windows",
  "why": "Si on te vole ton PC, il suffit de brancher le disque ailleurs pour tout lire, sans ton mot de passe. Chiffré, il est illisible.",
  "say": "Si on me vole, on peut lire tout mon carnet intime. Et le tien",
  "pirate": "Il dévisse ton PC, branche le disque sur le sien, et ouvre tes dossiers sans jamais voir ton mot de passe.",
  "steps": [
   "Allume « Chiffrement de l’appareil »",
   "Si la page n’existe pas, cherche « Gérer BitLocker » dans le menu Démarrer",
   "Garde la clé de secours ailleurs que sur ce PC : compte Microsoft, papier ou clé USB"
  ],
  "change": "On ne sent rien à l’usage. Par contre, sans la clé de secours, un gros problème rend les fichiers illisibles",
  "minutes": 5,
  "restart": false
 },
 {
  "id": "disques",
  "ring": 5,
  "title": "Autres disques",
  "why": "Un deuxième disque garde souvent les photos et les sauvegardes, et on oublie de le protéger.",
  "say": "Ton autre disque n’a pas de cadenas",
  "pirate": "Il prend seulement le disque des sauvegardes : il contient souvent tout, et personne ne l’a protégé.",
  "steps": [
   "Ouvre l’Explorateur, puis « Ce PC »",
   "Fais un clic droit sur le disque, puis « Activer BitLocker »",
   "Choisis un mot de passe, et garde la clé de secours à part"
  ],
  "change": "Windows demandera le mot de passe quand tu ouvriras ce disque. Sur Windows Famille, cette option peut manquer",
  "minutes": 10,
  "restart": false
 },
 {
  "id": "secure-boot",
  "ring": 6,
  "title": "Démarrage sécurisé",
  "why": "Il empêche un virus de se charger avant Windows. À cet endroit, aucun antivirus ne le verrait.",
  "say": "Au réveil, personne ne vérifie que je suis bien moi",
  "pirate": "Il remplace le tout premier programme du PC. Il démarre avant Windows, et l’antivirus ne le voit jamais.",
  "steps": [
   "D’abord, note ta clé de secours BitLocker : elle est sur ton compte Microsoft, à la page aka.ms/myrecoverykey",
   "Redémarre, et appuie sur la touche du BIOS : souvent F2, F10 ou Suppr",
   "Cherche « Secure Boot » dans l’onglet Boot ou Security",
   "Mets-le sur « Enabled », puis enregistre et quitte"
  ],
  "change": "Rien pour Windows. Un vieux système installé à côté peut refuser de démarrer",
  "minutes": 10,
  "restart": true
 },
 {
  "id": "puce",
  "ring": 6,
  "title": "Puce de sécurité",
  "why": "Elle garde les clés du disque et de Windows Hello dans une boîte à part, impossible à copier.",
  "say": "Je n’ai pas de coffre pour ranger mes clés",
  "pirate": "Sans la puce, la clé du disque dépend d’un simple mot de passe, qu’il peut essayer aussi souvent qu’il veut.",
  "steps": [
   "D’abord, note ta clé de secours BitLocker : elle est sur ton compte Microsoft, à la page aka.ms/myrecoverykey",
   "Redémarre, et appuie sur la touche du BIOS : souvent F2, F10 ou Suppr",
   "Cherche « TPM », « PTT » (Intel) ou « fTPM » (AMD)",
   "Allume-le, puis enregistre et quitte"
  ],
  "change": "Windows peut enfin y ranger les clés du disque et de Windows Hello",
  "minutes": 10,
  "restart": true
 },
 {
  "id": "pilotes-test",
  "ring": 6,
  "title": "Pilotes signés seulement",
  "why": "Un pilote a tous les droits. En mode test, un virus peut en installer un sans qu’on lui demande qui l’a fait.",
  "say": "N’importe qui peut me brancher un pilote. Ça chatouille, et c’est dangereux",
  "pirate": "Il installe son propre pilote, sans signature. Un pilote a plus de droits que l’antivirus.",
  "steps": [
   "Clic droit sur le menu Démarrer, puis « Terminal (administrateur) »",
   "Tape : bcdedit /set testsigning off",
   "Redémarre"
  ],
  "change": "Les pilotes faits maison ne marcheront plus. Les pilotes normaux ne changent pas",
  "minutes": 3,
  "restart": true
 },
 {
  "id": "debogage",
  "ring": 6,
  "title": "Windows n’est pas ouvert aux développeurs du noyau",
  "why": "Ce mode sert à ceux qui fabriquent des pilotes. Il désactive plusieurs protections.",
  "say": "Une trappe pour développeurs est restée ouverte sous mes pattes",
  "pirate": "Il se sert de ce mode pour entrer dans le cœur de Windows par la porte des techniciens.",
  "steps": [
   "Clic droit sur le menu Démarrer, puis « Terminal (administrateur) »",
   "Tape : bcdedit /debug off",
   "Redémarre"
  ],
  "change": "Rien, sauf si tu fabriques des pilotes",
  "minutes": 3,
  "restart": true
 },
 {
  "id": "uac",
  "ring": 7,
  "title": "Windows demande avant un gros changement",
  "why": "Sans lui, tout programme que tu lances a aussitôt tous les droits sur le PC.",
  "say": "Plus personne ne te demande ton avis avant de tout changer",
  "pirate": "Le moindre programme qu’il te fait lancer devient aussitôt administrateur, sans une seule question.",
  "steps": [
   "Remonte le curseur sur le deuxième cran en partant du haut",
   "Clique sur « OK », puis redémarre"
  ],
  "change": "Windows te demandera « Oui » ou « Non » quand tu installes quelque chose",
  "minutes": 2,
  "restart": true
 },
 {
  "id": "uac-question",
  "ring": 7,
  "title": "La question est vraiment posée",
  "why": "Le contrôle peut être allumé, mais réglé pour tout accepter en silence.",
  "say": "Windows répond oui à ta place. Je préfère quand c’est toi",
  "pirate": "Son programme demande tous les droits, et Windows accepte en silence.",
  "steps": [
   "Remonte le curseur sur le deuxième cran en partant du haut",
   "Clique sur « OK »"
  ],
  "change": "Tu verras une question quand tu installes un logiciel",
  "minutes": 1,
  "restart": false
 },
 {
  "id": "uac-ecran",
  "ring": 7,
  "title": "La question s’affiche à l’abri",
  "why": "Quand l’écran s’assombrit, aucun autre programme ne peut cliquer sur « Oui » à ta place.",
  "say": "La question s’affiche au milieu des autres fenêtres. On pourrait cliquer pour toi",
  "pirate": "Son programme déjà lancé clique tout seul sur « Oui », plus vite que toi.",
  "steps": [
   "Remonte le curseur d’un cran",
   "Clique sur « OK »"
  ],
  "change": "L’écran s’assombrit une seconde pendant la question",
  "minutes": 1,
  "restart": false
 },
 {
  "id": "installateurs",
  "ring": 7,
  "title": "Les installateurs n’ont pas tous les droits",
  "why": "Avec ce réglage, un simple fichier d’installation prend le contrôle du PC sans poser de question.",
  "say": "Ici, un simple fichier d’installation devient le chef du PC",
  "pirate": "Il t’envoie un fichier .msi. Pas de question, pas de mot de passe : il a tous les droits.",
  "steps": [
   "Ce réglage vient d’une entreprise ou d’un tutoriel : si quelqu’un gère ce PC, parle-lui d’abord",
   "Sinon, ouvre « gpedit.msc », puis Modèles d’administration, Composants Windows, Windows Installer",
   "Mets « Toujours installer avec des droits élevés » sur « Non configuré », côté ordinateur et côté utilisateur"
  ],
  "change": "Les installateurs redemandent ton accord",
  "minutes": 5,
  "restart": false
 },
 {
  "id": "bureau-distance",
  "ring": 8,
  "title": "Bureau à distance",
  "why": "C’est la porte préférée des rançongiciels : des robots essaient des mots de passe jour et nuit.",
  "say": "On peut venir s’asseoir à ta place depuis un autre PC",
  "pirate": "Des robots essaient des milliers de mots de passe par jour. S’ils trouvent le tien, ils ont ton écran et ta souris.",
  "steps": [
   "Éteins « Bureau à distance »",
   "Clique sur « Confirmer »",
   "Si tu en as vraiment besoin, garde-le pour la maison, avec un long mot de passe"
  ],
  "change": "Tu ne pourras plus prendre ce PC en main depuis un autre. Si tu ne le faisais pas, rien ne change",
  "minutes": 1,
  "restart": false
 },
 {
  "id": "assistance",
  "ring": 8,
  "title": "Assistance à distance",
  "why": "Les faux techniciens au téléphone s’en servent. Il faut ton accord, mais ils savent le demander.",
  "say": "Un faux technicien pourrait te demander de lui montrer ton écran",
  "pirate": "Il t’appelle, se dit de Microsoft, et te guide pas à pas jusqu’à ce qu’il voie ton écran.",
  "steps": [
   "Dans l’onglet « Utilisation à distance », décoche « Autoriser les connexions d’assistance à distance »",
   "Clique sur « OK »"
  ],
  "change": "Rien, sauf si un proche te dépanne avec cet outil. Tu pourras le recocher ce jour-là",
  "minutes": 1,
  "restart": false
 },
 {
  "id": "ssh",
  "ring": 8,
  "title": "Commandes à distance",
  "why": "Ces services laissent taper des commandes depuis un autre PC. Très utile pour un technicien, inutile à la maison.",
  "say": "On peut me donner des ordres depuis un autre PC",
  "pirate": "Avec un seul mot de passe volé, il tape ses commandes sur ton PC, sans fenêtre et sans bruit.",
  "steps": [
   "Dans la liste, trouve le service dont je te parle",
   "Fais un double clic dessus",
   "Mets « Type de démarrage » sur « Désactivé »",
   "Clique sur « Arrêter », puis sur « OK »"
  ],
  "change": "Tu ne pourras plus envoyer de commandes à ce PC depuis un autre",
  "minutes": 3,
  "restart": false
 },
 {
  "id": "registre-distance",
  "ring": 8,
  "title": "Réglages lisibles à distance",
  "why": "Il permet de modifier Windows depuis le réseau.",
  "say": "On peut changer mes réglages depuis le réseau",
  "pirate": "Il éteint tes protections une par une sans jamais toucher ton clavier.",
  "steps": [
   "Dans la liste, trouve le service dont je te parle",
   "Fais un double clic dessus",
   "Mets « Type de démarrage » sur « Désactivé »",
   "Clique sur « Arrêter », puis sur « OK »"
  ],
  "change": "Rien à la maison. Dans une entreprise, demande d’abord au service informatique",
  "minutes": 3,
  "restart": false
 },
 {
  "id": "partage-ancien",
  "ring": 8,
  "title": "Vieux partage de fichiers",
  "why": "En 2017, le virus WannaCry a bloqué des hôpitaux entiers en passant par lui.",
  "say": "J’ai encore une vieille porte de 1983. Un ver est déjà passé par là",
  "pirate": "Son ver saute tout seul d’un PC à l’autre par ce vieux partage. En 2017, il a fait le tour du monde en un jour.",
  "steps": [
   "Dans la liste, trouve « Support de partage de fichiers SMB 1.0/CIFS »",
   "Décoche la case, puis clique sur « OK »",
   "Redémarre"
  ],
  "change": "Un très vieux disque réseau ou une vieille imprimante peut ne plus être vu",
  "minutes": 5,
  "restart": true
 },
 {
  "id": "partage-invite",
  "ring": 8,
  "title": "Partages sans mot de passe",
  "why": "Un faux dossier partagé peut alors te donner des fichiers piégés sans que rien ne le signale.",
  "say": "J’accepte des dossiers partagés sans demander qui les partage",
  "pirate": "Sur le Wi-Fi, il crée un faux dossier « Documents ». Ton PC s’y connecte, et tu ouvres ses fichiers.",
  "steps": [
   "Mets d’abord un mot de passe sur ton disque réseau, si tu en as un",
   "Ouvre un « Terminal (administrateur) »",
   "Tape : Set-SmbClientConfiguration -EnableInsecureGuestLogons $false"
  ],
  "change": "Ton disque réseau demandera un nom et un mot de passe",
  "minutes": 5,
  "restart": false
 },
 {
  "id": "ouverture-auto",
  "ring": 8,
  "title": "Mot de passe demandé à l’allumage",
  "why": "Celui qui allume le PC a tout de suite tes fichiers, tes mails et tes mots de passe enregistrés. Le chiffrement du disque ne sert alors plus à rien.",
  "say": "Celui qui m’allume est tout de suite chez toi",
  "pirate": "Il allume le PC, et voit tes mails, tes photos et tes mots de passe enregistrés. Même le disque chiffré s’ouvre pour lui.",
  "steps": [
   "Coche « Les utilisateurs doivent entrer un nom d’utilisateur et un mot de passe »",
   "Clique sur « OK »",
   "Pour aller vite, choisis un code ou l’empreinte dans Paramètres, Comptes, Options de connexion"
  ],
  "change": "Tu tapes un code à l’allumage. Avec Windows Hello, ça prend une seconde",
  "minutes": 2,
  "restart": false
 },
 {
  "id": "portes",
  "ring": 8,
  "title": "Programmes qui attendent un appel",
  "why": "Ces programmes écoutent le réseau. Le pare-feu décide encore qui peut leur parler, mais une porte de moins est une porte de moins.",
  "say": "Quelques programmes attendent qu’on les appelle. Tu les connais tous ?",
  "pirate": "Il cherche celui qui a un trou connu, et lui parle à travers le réseau.",
  "steps": [
   "Clique sur « Autoriser une application via le pare-feu »",
   "Cherche les programmes que je nomme",
   "Décoche ceux qui n’ont pas besoin du réseau, ou désinstalle-les"
  ],
  "change": "Un jeu ou un outil décoché ne pourra plus être joint par un autre appareil",
  "minutes": 5,
  "restart": false
 },
 {
  "id": "noyau",
  "ring": 9,
  "title": "Intégrité de la mémoire",
  "why": "Même avec tous les droits, un virus ne peut plus glisser son code dans le cœur de Windows.",
  "say": "Mon cœur n’est pas dans sa boîte. Un virus très malin pourrait y toucher",
  "pirate": "Une fois administrateur, il glisse son code dans le cœur de Windows. De là, il peut tout cacher.",
  "steps": [
   "Allume « Intégrité de la mémoire »",
   "Si Windows montre un vieux pilote incompatible, mets-le à jour ou enlève-le",
   "Redémarre"
  ],
  "change": "Quelques jeux très exigeants peuvent perdre un peu de vitesse",
  "minutes": 3,
  "restart": true
 },
 {
  "id": "secrets",
  "ring": 9,
  "title": "Mots de passe gardés à part",
  "why": "Un outil très connu, Mimikatz, vole les mots de passe à cet endroit. Le pirate s’en sert ensuite pour passer d’un PC à l’autre.",
  "say": "Tes mots de passe traînent un peu dans ma mémoire",
  "pirate": "Il lance Mimikatz, un outil que tout le monde peut télécharger, et lit les mots de passe des personnes connectées.",
  "steps": [
   "Allume « Protection de l’autorité de sécurité locale »",
   "Redémarre"
  ],
  "change": "Rien, sauf de très vieux lecteurs de carte ou modules de connexion",
  "minutes": 2,
  "restart": true
 },
 {
  "id": "secrets-clairs",
  "ring": 9,
  "title": "Mots de passe jamais écrits en clair",
  "why": "Personne n’allume ça par hasard : c’est souvent la trace d’une attaque.",
  "say": "Ton mot de passe est écrit en toutes lettres dans ma mémoire. Quelqu’un l’a voulu",
  "pirate": "Il allume ce réglage, attend que tu te reconnectes, et lit ton mot de passe comme dans un livre.",
  "steps": [
   "Fais une « Analyse complète » dans Protection contre les virus et menaces",
   "Change ton mot de passe depuis un autre appareil",
   "Demande de l’aide pour remettre à 0 la valeur « UseLogonCredential » de WDigest dans le registre"
  ],
  "change": "Rien d’autre qu’un nouveau mot de passe à retenir",
  "minutes": 30,
  "restart": true
 },
 {
  "id": "pilotes-interdits",
  "ring": 9,
  "title": "Pilotes dangereux refusés",
  "why": "Les pirates installent un vieux pilote troué, mais signé, pour éteindre l’antivirus.",
  "say": "J’ai une liste noire de pilotes, mais personne ne la lit",
  "pirate": "Il installe un vieux pilote d’une vraie marque, mais troué, et s’en sert pour éteindre l’antivirus.",
  "steps": [
   "Allume « Liste de blocage des pilotes vulnérables de Microsoft »",
   "Redémarre"
  ],
  "change": "Un très vieil outil de réglage du PC peut être refusé",
  "minutes": 2,
  "restart": true
 },
 {
  "id": "comptes-vides",
  "ring": 9,
  "title": "Comptes sans mot de passe limités",
  "why": "Sinon, un compte oublié sans mot de passe ouvre le PC à tout le réseau.",
  "say": "Un compte sans mot de passe s’ouvre depuis tout le réseau",
  "pirate": "Il essaie les noms habituels, « admin » ou « invité », sans rien taper d’autre. Parfois, ça suffit.",
  "steps": [
   "Dans « Mot de passe », donne-en un à ton compte",
   "Regarde aussi les autres comptes, dans Comptes, Autres utilisateurs"
  ],
  "change": "Chaque personne a son mot de passe",
  "minutes": 3,
  "restart": false
 },
 {
  "id": "vieux-secrets",
  "ring": 9,
  "title": "Anciens mots de passe faibles",
  "why": "L’ancienne façon de ranger les mots de passe se casse en quelques minutes.",
  "say": "Je garde une copie de ton mot de passe avec un très vieux cadenas",
  "pirate": "Il copie cette version affaiblie et la devine en quelques minutes sur son PC.",
  "steps": [
   "Demande à la personne qui gère le PC d’enlever ce réglage, « NoLMHash »",
   "Ensuite, change ton mot de passe : l’ancienne copie disparaît"
  ],
  "change": "Un appareil d’avant l’an 2000 pourrait ne plus se connecter",
  "minutes": 5,
  "restart": false
 }
];
export const ATTACKS = [
 {
  "id": "facture",
  "title": "La fausse facture",
  "start": "Tu reçois un mail pressé : « facture impayée », avec un fichier joint",
  "goal": "Il se sert de ta session comme si c’était la sienne",
  "walls": [
   {
    "act": "Le fichier s’appelle facture.pdf.exe, mais Windows cache la fin",
    "holds": "Tu vois « .exe » : ce n’est pas une facture",
    "needs": [
     "extensions"
    ]
   },
   {
    "act": "Tu l’ouvres, et le programme inconnu démarre",
    "holds": "SmartScreen t’arrête avec son écran bleu",
    "needs": [
     "filtre"
    ]
   },
   {
    "act": "Il s’installe avant que l’antivirus réagisse",
    "holds": "L’antivirus le reconnaît et le met en quarantaine",
    "needs": [
     "av-actif",
     "av-direct",
     "av-liste",
     "av-nuage"
    ]
   }
  ]
 },
 {
  "id": "rancon",
  "title": "Le rançongiciel",
  "start": "Tu télécharges un jeu gratuit sur un site douteux",
  "goal": "Tes photos sont chiffrées, et il demande de l’argent",
  "walls": [
   {
    "act": "Le virus est caché dans l’installateur",
    "holds": "L’antivirus le voit dans le fichier",
    "needs": [
     "av-actif",
     "av-direct",
     "av-liste",
     "av-exclusions"
    ]
   },
   {
    "act": "Il essaie d’éteindre l’antivirus",
    "holds": "Le verrou et la liste noire des pilotes l’en empêchent",
    "needs": [
     "av-verrou",
     "pilotes-interdits"
    ]
   },
   {
    "act": "Il réécrit tes documents un par un",
    "holds": "Seuls les programmes connus peuvent toucher à ces dossiers",
    "needs": [
     "av-rancon"
    ]
   }
  ]
 },
 {
  "id": "ver",
  "title": "Le ver qui voyage seul",
  "start": "Un PC déjà infecté rejoint ton réseau. Personne ne clique sur rien",
  "goal": "Ton PC est infecté à son tour, et cherche le suivant",
  "walls": [
   {
    "act": "Il frappe aux portes de tous les PC",
    "holds": "Le pare-feu ne répond même pas",
    "needs": [
     "feu-public",
     "feu-prive",
     "feu-domaine",
     "feu-entrees"
    ]
   },
   {
    "act": "Il parle au vieux partage de fichiers",
    "holds": "SMB 1 n’existe plus ici",
    "needs": [
     "partage-ancien"
    ]
   },
   {
    "act": "Il passe par un trou publié le mois dernier",
    "holds": "La mise à jour l’a déjà bouché",
    "needs": [
     "maj-date",
     "maj-relance",
     "maj-pause",
     "maj-service",
     "version"
    ]
   }
  ]
 },
 {
  "id": "cafe",
  "title": "Le voisin du café",
  "start": "Il est sur le même Wi-Fi que toi, avec un café et un scanner de réseau",
  "goal": "Il lit et remplace des fichiers sur ton PC",
  "walls": [
   {
    "act": "Il fait la liste des appareils, et de leurs portes",
    "holds": "Ton PC reste muet sur un réseau public",
    "needs": [
     "feu-public",
     "feu-entrees"
    ]
   },
   {
    "act": "Il cherche un programme qui attend un appel",
    "holds": "Aucun programme n’écoute, à part Windows",
    "needs": [
     "portes"
    ]
   },
   {
    "act": "Il propose un faux dossier partagé",
    "holds": "Ton PC refuse les partages sans mot de passe",
    "needs": [
     "partage-invite",
     "partage-ancien"
    ]
   }
  ]
 },
 {
  "id": "robot",
  "title": "Le robot qui devine",
  "start": "Un robot essaie des adresses au hasard, jour et nuit",
  "goal": "Il a ton écran, ton clavier et ta souris, depuis l’autre bout du monde",
  "walls": [
   {
    "act": "Il cherche une porte faite pour travailler de loin",
    "holds": "Aucune n’est ouverte",
    "needs": [
     "bureau-distance",
     "ssh",
     "registre-distance"
    ]
   },
   {
    "act": "Le pare-feu le laisse frapper",
    "holds": "Le pare-feu bloque ce qui arrive sans invitation",
    "needs": [
     "feu-public",
     "feu-prive",
     "feu-entrees"
    ]
   },
   {
    "act": "Il essaie les comptes sans mot de passe",
    "holds": "Ces comptes ne marchent que devant le PC",
    "needs": [
     "comptes-vides"
    ]
   }
  ]
 },
 {
  "id": "technicien",
  "title": "Le faux technicien",
  "start": "Le téléphone sonne : « Bonjour, ici Microsoft, votre PC a un virus »",
  "goal": "Il installe son outil, et revient quand il veut",
  "walls": [
   {
    "act": "Il te demande de lui montrer ton écran",
    "holds": "L’assistance à distance est fermée",
    "needs": [
     "assistance"
    ]
   },
   {
    "act": "Il lance son programme, qui réclame tous les droits",
    "holds": "Windows te pose la question, et tu peux dire non",
    "needs": [
     "uac",
     "uac-question"
    ]
   },
   {
    "act": "Il clique sur « Oui » à ta place",
    "holds": "L’écran assombri ne lui obéit pas",
    "needs": [
     "uac-ecran"
    ]
   }
  ]
 },
 {
  "id": "secrets",
  "title": "Le voleur de mots de passe",
  "start": "Un petit programme est déjà entré, avec peu de droits",
  "goal": "Il a tes mots de passe, et peut passer aux autres PC",
  "walls": [
   {
    "act": "Il demande tous les droits",
    "holds": "Windows ne les donne pas sans toi",
    "needs": [
     "uac",
     "uac-question",
     "installateurs"
    ]
   },
   {
    "act": "Il lance Mimikatz, un outil très connu",
    "holds": "L’antivirus l’arrête : il le connaît par cœur",
    "needs": [
     "av-actif",
     "av-direct",
     "av-liste"
    ]
   },
   {
    "act": "Il lit les mots de passe dans la mémoire",
    "holds": "Ils sont gardés à part, même pour un administrateur",
    "needs": [
     "secrets",
     "secrets-clairs",
     "vieux-secrets"
    ]
   }
  ]
 },
 {
  "id": "video",
  "title": "La vidéo piégée",
  "start": "Un ami partage une vidéo ou une archive, sans savoir qu’elle est piégée",
  "goal": "Un programme caché tourne avec tous les droits",
  "walls": [
   {
    "act": "Ton vieux lecteur l’ouvre et se fait avoir",
    "holds": "Le logiciel est à jour, le piège ne marche pas",
    "needs": [
     "logiciels"
    ]
   },
   {
    "act": "Le code caché télécharge la suite",
    "holds": "L’antivirus demande en ligne, et la bloque",
    "needs": [
     "av-actif",
     "av-direct",
     "av-nuage"
    ]
   },
   {
    "act": "Il monte en grade grâce à un trou de Windows",
    "holds": "Ce trou est déjà bouché",
    "needs": [
     "maj-date",
     "maj-relance",
     "version"
    ]
   }
  ]
 },
 {
  "id": "fantome",
  "title": "Le fantôme sous Windows",
  "start": "Un virus a déjà des droits, et veut devenir invisible",
  "goal": "Il vit sous Windows, où l’antivirus ne regarde pas",
  "walls": [
   {
    "act": "Il installe un pilote piégé",
    "holds": "Windows refuse les pilotes sans signature ou interdits",
    "needs": [
     "pilotes-test",
     "pilotes-interdits",
     "debogage"
    ]
   },
   {
    "act": "Il glisse son code dans le cœur de Windows",
    "holds": "Le cœur est isolé, même pour lui",
    "needs": [
     "noyau"
    ]
   },
   {
    "act": "Il remplace le premier programme du démarrage",
    "holds": "Le démarrage sécurisé ne le reconnaît pas, et s’arrête",
    "needs": [
     "secure-boot"
    ]
   }
  ]
 },
 {
  "id": "vol",
  "title": "Le PC volé",
  "start": "Tu oublies ton sac dans le train",
  "goal": "Il lit tes photos, tes mails et tes papiers",
  "walls": [
   {
    "act": "Il allume le PC, tout simplement",
    "holds": "Il faut ton code",
    "needs": [
     "ouverture-auto"
    ]
   },
   {
    "act": "Il branche le disque sur un autre PC",
    "holds": "Le disque est illisible sans sa clé",
    "needs": [
     "disque",
     "disques",
     "puce"
    ]
   }
  ]
 },
 {
  "id": "cle",
  "title": "La clé USB trouvée",
  "start": "Une clé traîne par terre, avec « Photos » écrit dessus",
  "goal": "Un programme inconnu tourne sur ton PC",
  "walls": [
   {
    "act": "Tu la branches, et Windows l’ouvre tout seul",
    "holds": "Windows attend que tu décides",
    "needs": [
     "usb"
    ]
   },
   {
    "act": "« vacances.jpg.exe » ressemble à une photo",
    "holds": "Tu vois « .exe » à la fin",
    "needs": [
     "extensions"
    ]
   },
   {
    "act": "Le programme démarre",
    "holds": "L’antivirus le regarde avant",
    "needs": [
     "av-actif",
     "av-direct",
     "av-liste"
    ]
   }
  ]
 },
 {
  "id": "dormeur",
  "title": "L’invité qui reste",
  "start": "Un logiciel gratuit en installe un autre, sans le dire",
  "goal": "Il te suit pendant des mois, et ouvre la porte à d’autres",
  "walls": [
   {
    "act": "Il se cache dans l’installateur",
    "holds": "Les programmes indésirables sont bloqués",
    "needs": [
     "av-indesirables"
    ]
   },
   {
    "act": "Il s’inscrit pour revenir à chaque démarrage",
    "holds": "Je connais tous ceux qui démarrent avec Windows",
    "needs": [
     "demarrage"
    ]
   },
   {
    "act": "Il attend dans un coin que personne ne regarde",
    "holds": "Une analyse récente a fait le tour du PC",
    "needs": [
     "av-analyse",
     "av-exclusions"
    ]
   }
  ]
 }
];
