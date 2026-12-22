# Guide d'utilisation

- [Lire l'écran](#lire-lécran)
- [Raccourcis](#raccourcis)
- [Boutons du haut](#boutons-du-haut)
- [Options](#options)
- [Overlay ou mode PiP ?](#overlay-ou-mode-pip-)
- [Ce qui est conservé](#ce-qui-est-conservé)
- [Licences](#licences)
- [Mises à jour](#mises-à-jour)
- [Dépannage](#dépannage)

## Lire l'écran

![Fenêtre principale](images/fenetre.png)

- **Note** : la note la plus proche de votre voix, avec son octave. En dessous, son nom dans l'autre notation (La4 / A4) et la fréquence en hertz.
- **Cadran** : l'écart avec la note exacte, en cents. Un demi-ton vaut 100 cents. À gauche (♭) vous êtes trop bas, à droite (♯) trop haut.
- **Courbe** : les 7 dernières secondes de votre voix. Un trou correspond à un moment sans note détectée.

| Écart | Affichage dans la fenêtre principale |
|---|---|
| 8 cents ou moins | Note et aiguille orange : c'est juste |
| De 9 à 24 cents | Aiguille orange, note en couleur normale |
| 25 cents ou plus | Note et aiguille en couleur normale |

L'application reconnaît les hauteurs d'environ 60 à 1100 Hz, soit à peu près de Si1 à Do6.

## Raccourcis

| Raccourci | Action | Où |
|---|---|---|
| **Alt + Maj + O** | Afficher ou masquer l'overlay | Partout, même dans un jeu |
| **Alt + Maj + L** | Verrouiller ou déverrouiller l'overlay | Partout, même dans un jeu |
| **Échap** | Quitter la mini-fenêtre (mode PiP) | Quand la mini-fenêtre est active |

Les raccourcis ne sont pas modifiables dans l'application. Pour les changer, voir [Développement](developpement.md#changer-les-raccourcis).

## Boutons du haut

| Bouton | Effet |
|---|---|
| **Mode clair / Mode sombre** | Change le thème. Tant que vous n'y touchez pas, l'application suit celui de Windows. |
| **Overlay** | Affiche ou ferme l'overlay, comme Alt + Maj + O. |
| **Mode PiP** | Réduit la fenêtre en une mini-fenêtre toujours au premier plan, en bas à droite de l'écran. **Agrandir** ou Échap pour revenir. |
| **Activer le micro** | Démarre ou arrête l'écoute. |

## Options

### Overlay

![Overlay déverrouillé](images/overlay.png)

L'overlay affiche la note, la justesse et les 6 dernières secondes. L'ouvrir active aussi le micro. Le fermer ne l'arrête pas.

| Option | Effet | Par défaut |
|---|---|---|
| **Verrouillé** | Coché : les clics traversent l'overlay et vont au jeu. Décoché : un cadre en pointillés apparaît et vous pouvez déplacer l'overlay à la souris. | Décoché |
| **Opacité du fond** | De 20 (presque transparent) à 100 (opaque). Le texte et la courbe restent toujours bien visibles. | 82 |

Utilisation type : affichez l'overlay, faites-le glisser à l'endroit voulu, puis verrouillez-le. Une fois verrouillé, il ne réagit plus à la souris : utilisez Alt + Maj + L ou la case à cocher pour le déverrouiller.

Quand vous vous taisez, la dernière note reste affichée en plus pâle.

Dans un jeu, choisissez le mode d'affichage « plein écran fenêtré ». En plein écran exclusif, l'overlay peut rester caché.

### Entrée micro

Choisit le micro à écouter. La liste complète apparaît après la première activation du micro. Changer de micro pendant l'écoute la relance aussitôt. Si le micro choisi est débranché au démarrage de l'écoute, l'application utilise le micro par défaut et le signale.

### Seuil de détection

Volume minimal pour qu'un son soit analysé, de -60 à -15 dB (**-38 dB** par défaut). La barre montre le volume capté et le trait vertical montre le seuil.

- Votre voix n'est pas détectée : déplacez le curseur **vers la gauche**.
- Des notes apparaissent à cause du bruit ambiant : déplacez-le **vers la droite**.

Bon réglage : la barre reste sous le trait quand vous vous taisez et le dépasse dès que vous chantez.

### Diapason

Fréquence du La4, de 400 à 480 Hz (**440** par défaut). Une valeur hors de ces bornes est refusée. Changez-la pour vous accorder à un enregistrement ou à un instrument réglé autrement, par exemple 442 ou 415. Ce réglage modifie aussi la note de référence et efface la courbe.

### Notation

**Do Ré Mi** (par défaut) ou **C D E**. S'applique partout, y compris dans l'overlay.

### Note de référence

Joue une note à intervalles réguliers pour vous aider à vous caler dessus. Pendant ce temps, une ligne en pointillés indique sa hauteur sur la courbe et dans l'overlay.

| Option | Effet | Par défaut |
|---|---|---|
| **Note** | La note à jouer, de Do2 à Do6. | Do4 |
| **Durée (s)** | Durée de chaque note. | 3 |
| **Toutes les (s)** | Temps entre le **début** d'une note et le début de la suivante. S'il est plus court que la durée, les notes s'enchaînent presque sans pause. | 10 |
| **Volume** | Volume de la note. | 40 |
| **Détecter ma voix pendant la note** | Décoché : la détection se met en pause pendant que la note joue. | Coché |
| **Lancer la note** | Démarre la répétition, ou l'arrête en coupant aussitôt le son. | |

Avec des **haut-parleurs**, décochez la détection, sinon le micro capte la note jouée. Avec un **casque**, laissez-la cochée pour vous comparer en direct.

Un changement de note, de durée ou de volume s'entend à partir de la note suivante.

## Overlay ou mode PiP ?

| | Overlay | Mode PiP |
|---|---|---|
| Fenêtre principale | Reste disponible | Remplacée par la mini-fenêtre |
| Laisse passer les clics | Oui, s'il est verrouillé | Non |
| Courbe | Oui | Non |
| Raccourci pour l'ouvrir | Alt + Maj + O | Aucun |
| Idéal pour | Un jeu, un logiciel plein écran | Un coup d'œil pendant une autre tâche |

## Ce qui est conservé

D'un lancement à l'autre, l'application retient tous vos réglages dans `%LOCALAPPDATA%\Variometre` : le thème, les options du panneau de gauche et la position de l'overlay.

L'écoute et la note de référence ne redémarrent pas toutes seules au lancement.

Pour tout réinitialiser, fermez l'application et supprimez ce dossier.

## Licences

Le bouton **Licences**, en bas du panneau de gauche, affiche la licence de l'application et celles des polices et des bibliothèques qu'elle contient.

## Mises à jour

Au lancement, l'application cherche une version stable plus récente. S'il y en a une, un encadré s'affiche en bas à droite :

- **Mettre à jour** : télécharge la nouvelle version, vérifie le fichier, l'installe à la place de l'ancienne et redémarre l'application. Vos réglages enregistrés sont conservés.
- **Voir les nouveautés** : ouvre la page de la version dans votre navigateur.
- **Plus tard** : masque l'encadré jusqu'au prochain lancement.

Rien n'est installé sans votre accord. Sans Internet, l'application fonctionne normalement. Votre version est indiquée dans le titre de la fenêtre.

## Dépannage

| Problème | Solution |
|---|---|
| « Micro refusé » | Paramètres Windows > Confidentialité > Microphone : autorisez l'accès, y compris pour les applications de bureau. |
| « Aucun micro détecté » | Branchez un micro et réessayez. |
| « Micro déconnecté » ou « Ce micro n'est plus disponible » | Rebranchez-le ou choisissez une autre entrée, puis cliquez sur **Activer le micro**. |
| « Micro utilisé par une autre application » | Fermez l'application qui l'utilise. |
| Rien ne s'affiche quand vous chantez | Vérifiez l'entrée micro, puis baissez le seuil de détection. |
| « Raccourcis indisponibles » | Un autre programme utilise au moins l'un des deux raccourcis. Ce peut être un second Variomètre déjà ouvert. Fermez-le et relancez l'application. Le bouton **Overlay** et la case **Verrouillé** fonctionnent toujours. |
| L'overlay est invisible en jeu | Passez le jeu en « plein écran fenêtré ». |
| L'overlay ne réagit pas à la souris | Il est verrouillé : Alt + Maj + L. |
| « La mise à jour a échoué » | Réessayez. Si l'exe est dans un dossier protégé, comme `Program Files`, déplacez-le ou cliquez sur **Télécharger à la main**. |
| « Impossible de démarrer » | Installez *Microsoft Edge WebView2 Runtime*, disponible sur le site de Microsoft. |
