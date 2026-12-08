# clipslot

Un gestionnaire de presse-papier léger pour Linux (X11), écrit en Rust avec une interface GTK4.

Il garde l'historique de ce que vous copiez, comme GPaste, et ajoute **cinq emplacements fixes** pour vos textes récurrents (adresse, signature, commandes, etc.), accessibles en un raccourci clavier sans fouiller dans l'historique.

## Fonctionnalités

- Historique du presse-papier (50 entrées), avec recherche et suppression d'entrées
- 5 emplacements fixes et persistants : capture du presse-papier, saisie manuelle, ou promotion d'une entrée de l'historique
- Collage direct d'un emplacement par raccourci clavier (`clipslot paste N`)
- Icône de barre d'état (StatusNotifier) pour ouvrir la fenêtre
- Démon unique, léger, qui communique avec l'interface et la CLI par un socket Unix

## Limites

- **X11 uniquement** : sous Wayland, la surveillance du presse-papier en arrière-plan n'est pas possible sans protocole spécifique.
- **Texte uniquement** (pas d'images ni de fichiers).
- Testé sur Linux Mint 22 / Cinnamon.

## Installation

Dépendances (Debian, Ubuntu, Mint) :

```bash
sudo apt install build-essential pkg-config libgtk-4-dev libdbus-1-dev xdotool
```

Compilation et installation :

```bash
git clone https://github.com/VOTRE_NOM/clipslot.git
cd clipslot
cargo build --release
mkdir -p ~/.local/bin
cp target/release/clipslot ~/.local/bin/
```

## Utilisation

Le démon doit tourner en permanence. Ajoutez `clipslot daemon` aux applications au démarrage de votre bureau, ou lancez-le à la main :

```bash
clipslot daemon
```

| Commande | Rôle |
|---|---|
| `clipslot ui` | ouvre la fenêtre (historique, emplacements, recherche) |
| `clipslot paste N` | charge l'emplacement N (1 à 5) et colle dans la fenêtre active |
| `clipslot set N` | capture le contenu actuel du presse-papier dans l'emplacement N |
| `clipslot pin N I` | place l'entrée n° I de l'historique dans l'emplacement N |
| `clipslot list` | affiche emplacements et historique |
| `clipslot clear` | vide l'historique (les emplacements sont conservés) |

### Raccourcis clavier suggérés

À créer dans les paramètres de votre bureau (sous Cinnamon : Clavier → Raccourcis → Raccourcis personnalisés) :

| Raccourci | Commande |
|---|---|
| `Super+V` | `clipslot ui` |
| `Ctrl+Alt+1` … `Ctrl+Alt+5` | `clipslot paste 1` … `clipslot paste 5` |
| `Ctrl+Alt+Maj+1` … `5` | `clipslot set 1` … `clipslot set 5` |

Le collage automatique envoie `Ctrl+V`, ou `Ctrl+Maj+V` si la fenêtre active est un terminal reconnu.

## Données et confidentialité

L'historique et les emplacements sont stockés **en clair** dans `~/.local/share/clipslot/` (`history.json` et `slots.json`, droits `0600`). Si vous copiez des mots de passe, ils peuvent s'y retrouver : utilisez le bouton ✕ ou `clipslot clear` pour les effacer.

## Développement

Ce projet a été réalisé avec l'aide de **Claude** (Anthropic), un assistant d'IA. Claude a conçu l'architecture et écrit l'essentiel du code Rust. L'auteur a défini le besoin, testé l'application au quotidien sous Linux Mint / Cinnamon et orienté chaque évolution (emplacements fixes, recherche, comportement des boutons, icône de barre d'état).

Le code n'a pas fait l'objet d'un audit de sécurité ni de tests automatisés : des défauts sont possibles. Les rapports de bugs et les contributions sont les bienvenus.

## Licence

[MIT](LICENSE)
