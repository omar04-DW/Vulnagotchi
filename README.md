# Vulnagotchi

**Un bébé panda roux vit sur ton bureau Windows. Quand ton PC est mal protégé, il le sent, t'explique pourquoi et te montre comment réparer.**

Gratuit, sans compte, sans serveur, sans droit d'administrateur. Un seul fichier de moins de 2 Mo.

**[Essayer la démonstration](https://omar04-dw.github.io/Vulnagotchi/demo/)** · **[Feuilleter le guide](https://omar04-dw.github.io/Vulnagotchi/)** · *English: [below](#in-english)*

![Le panda se fait caresser, une attaque se brise sur ses murs de lumière, puis il devient adulte](docs/images/film.webp)

## Le problème

Un PC mal protégé ne fait pas de bruit. Un pare-feu éteint, une mise à jour en attente, un logiciel abandonné : rien ne se voit. Et quand Windows prévient, c'est avec des mots que personne n'a envie de lire.

## L'idée

Tu te souviens du Tamagotchi ? Ici, ce n'est pas la nourriture qui le garde en forme, c'est la sécurité de ton PC.

1. **Il regarde** 47 réglages de Windows, rangés dans les 10 anneaux de sa queue.
2. **Il ressent.** Une protection tombe, un anneau s'éteint, et il prend peur.
3. **Il explique** à quoi sert ce réglage, ce qu'un pirate ferait sans lui, et comment le réparer.
4. **Il grandit** avec les jours passés sans danger, de bébé à adulte.

Il ne change jamais un réglage de sécurité à ta place : il ouvre la bonne page de Windows, et c'est toi qui cliques.

## Ce que fait le programme

| Fonction | En simple |
| --- | --- |
| **Vivre sur le bureau** | Il se promène, grimpe sur tes fenêtres, saute sur tes dossiers, mange du bambou et dort quand tu pars. Tu peux le caresser et le porter. |
| **Réagir tout de suite** | Windows le réveille quand un réglage change. Il refait aussi un tour toutes les deux minutes, pour les rares réglages qui ne préviennent pas. |
| **Expliquer** | Chaque réglage a sa fiche : le rôle, le risque, les étapes, le temps à prévoir. |
| **Penser comme un pirate** | 12 attaques connues, rejouées mur par mur avec tes réglages. Il te dit quelle réparation en bloque le plus. |
| **Jouer à « Et si ? »** | Éteins une protection pour de faux, et regarde quelles attaques passent. Ton PC ne bouge pas. |
| **Se souvenir de tes tâches** | Écris « appeler l'école demain à 14h30 ». Il comprend, et vient te le rappeler à la minute exacte. |
| **Grandir et raconter** | Il garde un journal de tout ce qui change : utile pour savoir quel logiciel a touché à ta sécurité. |

![Le panda est assis sur une fenêtre et demande quoi retenir](docs/images/bureau.webp)

![La forêt : les dix anneaux, le panda et ce qui l'inquiète](docs/images/foret.webp)

![Une vidéo piégée : le premier mur est tombé, le deuxième tient](docs/images/attaque.webp)

<details>
<summary>Autres captures : une réparation, « Et si ? » et le cerveau</summary>

![La fiche du disque de Windows, avec les étapes](docs/images/reparer.webp)

![Sans antivirus, trois attaques arrivent](docs/images/et-si.webp)

![Chaque tâche est une cellule qui brille quand son heure approche](docs/images/cerveau.webp)

</details>

Les captures viennent de la démonstration : l'ordinateur et les tâches y sont inventés. Sur la première, le bureau est dessiné, mais le panda et sa bulle sont ceux du vrai programme.

## Guide d'utilisation

Un livre de 12 pages : comment vivre avec lui, lire son humeur, réparer, lui confier tes tâches, et en profiter au maximum.

<p align="center">
  <a href="https://omar04-dw.github.io/Vulnagotchi/"><img src="docs/images/livre.webp" width="760" alt="Le guide s'ouvre comme un livre et ses pages se tournent"></a>
</p>

- **[Feuilleter le livre](https://omar04-dw.github.io/Vulnagotchi/)** avec la souris, le doigt ou les flèches du clavier.
- **[Ouvrir le PDF](docs/guide-utilisation.pdf)** pour le lire hors ligne ou l'imprimer.

## Installation

Il faut Windows 10 ou 11, en 64 bits.

1. Télécharge `vulnagotchi.exe` dans les [Releases](https://github.com/omar04-DW/Vulnagotchi/releases).
2. Range-le dans un dossier où il restera, puis lance-le.
3. Windows affiche sans doute « Windows a protégé votre ordinateur » : le programme n'a pas de signature payante. Si le fichier vient bien de cette page, clique sur **Informations complémentaires**, puis **Exécuter quand même**.
4. Fais un clic droit sur le panda. « Ma forêt » ouvre la grande fenêtre, « Réglages » change sa taille et le fait venir avec Windows.

La grande fenêtre s'ouvre dans Microsoft Edge, déjà présent dans Windows.

Tu peux aussi le construire toi-même avec [Rust](https://rustup.rs) : `cargo build --release`.

**Pour le supprimer :** dans « Réglages », coupe « Venir avec Windows ». Choisis « Partir », puis efface le programme et le dossier `%LOCALAPPDATA%\Vulnagotchi`.

## Vie privée et sécurité

- **Rien ne sort de ton ordinateur.** Aucune connexion à Internet.
- **Il regarde, il ne touche pas.** La seule chose qu'il écrit dans Windows est son propre démarrage automatique, si tu le demandes.
- **Aucune attaque n'est lancée.** Les 12 attaques sont un raisonnement sur tes réglages, pas un test réel.
- **Tes tâches et son journal restent chez toi**, dans deux petits fichiers lisibles.

## Limites à connaître

- **Ce n'est pas un antivirus.** Un panda content n'est pas une garantie : il vérifie 47 réglages, pas tes mots de passe ni les sites que tu visites.
- **Certains réglages sont cachés** sans droits d'administrateur. Il le dit, au lieu de deviner.
- **Un virus qui contrôle déjà Windows peut lui mentir**, comme à tous les programmes.
- **Pour tes rappels, le PC doit être allumé et le panda lancé.** S'il était absent, il te le dit à son retour.
- Il faut une carte graphique avec OpenGL 3.3 pour le voir sur le bureau.
- L'interface est en français.

## Comment ça marche

```text
Un réglage de Windows change
   ▼
win.rs        Windows réveille le panda
   ▼
checks.rs     relit les 47 réglages
   ├── advice.rs    à quoi ça sert, comment réparer
   ▼
attacks.rs    quelles attaques passent, quelle réparation aide le plus
   ▼
health.rs     humeur, « Et si ? », croissance et journal
   ├── pet/         le panda 3D sur le bureau
   ├── brain.rs     comprend tes phrases et retient tes tâches
   └── server.rs    la forêt, visible seulement sur cet ordinateur
```

Quelques choix techniques, expliqués simplement :

- **Comment réagir sans tout vérifier en boucle ?** Windows sait prévenir un programme quand une partie du registre change. Le panda attend, et c'est Windows qui le réveille. Un petit tour toutes les deux minutes attrape le reste.
- **Comment classer les réparations ?** Une attaque doit passer plusieurs murs. Le programme cherche la réparation qui remet debout le plus de murs utiles, au lieu de donner une simple note.
- **Comment comprendre « le 5 » ou « dans 20 minutes » ?** Un petit lecteur de phrases reconnaît les jours, les heures et les répétitions. Ce qui reste est la tâche.
- **Des poils sans modèle 3D ni bibliothèque.** Le corps est calculé par le code. La fourrure est faite de couches transparentes empilées, comme des calques.
- **Un vrai habitant du bureau.** Il connaît la place de tes fenêtres et de tes icônes. Si tu fermes la fenêtre sous ses pieds, il tombe.
- **Léger.** Sur le PC de développement : environ 90 Mo de mémoire et 3 % d'un cœur. La forêt en 3D demande plus à la carte graphique.

## Développement et tests

```sh
cargo build --release
cargo test --release              # réglages, attaques, phrases, mouvements

pip install -r tests/requirements.txt
playwright install chromium
python tests/window.py            # la forêt, avec le vrai programme
python tests/demo.py              # la démonstration pense comme le vrai programme
python tests/book.py              # le livre
python tests/desktop.py           # le panda, sur ton vrai bureau (2 minutes, sans toucher la souris)

python tools/icons.py             # les icônes, dessinées par la scène 3D
python tools/demo.py              # la démonstration en ligne
python tools/pictures.py          # les images et le film
python tools/guide.py             # le PDF, le livre et son animation
```

Les tests utilisent une mémoire jetable et ne changent aucun réglage. `desktop.py` a besoin d'un écran et d'une carte graphique : il ne tourne pas sur GitHub.

---

## In English

Vulnagotchi is a desktop pet for Windows whose health is the security posture of the machine. A furry baby red panda walks on your windows, reads 47 hardening settings, reacts when one of them changes, and explains each fix in plain words. It is strictly read-only: it opens the right Settings page and lets the user act. The UI is in French, and so is the illustrated guide ([flip book](https://omar04-dw.github.io/Vulnagotchi/), [PDF](docs/guide-utilisation.pdf)). A [simulated demo](https://omar04-dw.github.io/Vulnagotchi/demo/) runs in the browser.

### Technical highlights

- **Rust, zero dependency.** Win32, WGL and OpenGL bindings are written by hand. The build script produces the resource section and embeds the UI.
- **Event-driven posture monitoring.** `RegNotifyChangeKeyValue` on the relevant registry trees and `WscRegisterForChanges` wake the program, which then re-evaluates its checks. A pass every two minutes covers settings that raise no event. No administrator rights. A setting that cannot be read is reported as hidden, never guessed.
- **Attack-path reasoning.** Twelve scenarios are modelled as ordered walls, each depending on several checks. An attack arrives when every wall is down. Fixes are ranked by the paths they cut on their own, then by how much they contribute to walls on the weakest paths.
- **What-if mode.** The same engine runs on an imagined posture, side by side with the real one, and touches nothing.
- **Natural-language reminders.** A deterministic French parser handles relative delays, weekdays, calendar dates, parts of the day and recurrences, without any network call.
- **Shell-rendered fur on the desktop.** Procedural mesh, skeletal animation and layered fur in an off-screen OpenGL 3.3 context, composited with per-pixel alpha in a layered window. The pet uses the live geometry of windows and desktop icons as platforms.
- **Hand-written WebGL 2 forest.** Same fur, plus shadow mapping, HDR with bloom, hexagonal shields computed in the shader, adaptive resolution, `prefers-reduced-motion`, and a still picture on software renderers.
- **Hardened local UI.** Loopback only, random key passed in the URL fragment, `Host` and `Origin` checks against DNS rebinding, strict CSP, text nodes only. The window can only open pages that the program already knows.
- **The demo cannot drift.** Its JavaScript port of the parser and of the attack engine is compared with the real binary in CI, sentence by sentence and path by path.

### Threat model, in short

| Threat | Outcome |
| --- | --- |
| A program weakens a monitored setting | Noticed at once, or within two minutes if the setting raises no event. Shown on the pet and dated in its diary |
| A web page calling the local UI | Rejected without the key |
| Malware running as the user | May stop the pet or edit its files. Out of scope |
| Kernel malware that lies about settings | Out of scope |
| Weak passwords, phishing, missing backups | Not visible to it. The guide says so |

## Licence

[MIT](LICENSE)
