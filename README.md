# Variomètre vocal

Application Windows qui écoute votre micro et affiche en direct la note que vous chantez, sa fréquence et sa justesse. Un overlay peut rester affiché par-dessus un jeu ou une autre application.

![Fenêtre principale](docs/images/fenetre.png)

## Démarrage rapide

1. Téléchargez `variometre.exe` depuis la [dernière version](https://github.com/HermesRhoDev/variometer/releases/latest) et lancez-le.
2. Cliquez sur **Activer le micro**, puis chantez.
3. Si rien ne s'affiche, baissez le **seuil de détection**.
4. Appuyez sur **Alt + Maj + O** pour afficher l'overlay.

L'application a besoin de *Microsoft Edge WebView2 Runtime*. S'il manque, un message le signale au démarrage.

## Raccourcis

| Raccourci | Action | Où |
|---|---|---|
| **Alt + Maj + O** | Afficher ou masquer l'overlay | Partout, même dans un jeu |
| **Alt + Maj + L** | Verrouiller ou déverrouiller l'overlay | Partout, même dans un jeu |
| **Échap** | Quitter la mini-fenêtre (mode PiP) | Quand la mini-fenêtre est active |

## Documentation

- [Guide d'utilisation](docs/utilisation.md) : lecture de l'écran, raccourcis, toutes les options, dépannage
- [Développement](docs/developpement.md) : compilation, organisation du code et publication d'une version
- [Historique des versions](CHANGELOG.md)

## Vie privée

Le son est analysé sur votre ordinateur. L'application ne l'enregistre pas et ne l'envoie nulle part.

Au lancement, elle demande seulement à GitHub le numéro de la dernière version. Aucune donnée sur vous ou votre voix n'est jointe, mais GitHub voit votre adresse IP, comme pour toute visite.

## Licence

Copyright © 2026 HermesRhoDev

Variomètre vocal est un logiciel libre, distribué sous la [licence publique générale GNU, version 3](LICENSE) (GPL-3.0). Vous pouvez l'utiliser, le modifier et le redistribuer. Si vous en redistribuez une version, modifiée ou non, vous devez la garder sous la même licence et en fournir le code source.

Il est fourni sans aucune garantie.

Les polices et les bibliothèques incluses gardent leur propre licence. L'application les affiche avec le bouton **Licences**, et elles sont réunies dans [`assets/licenses.txt`](assets/licenses.txt).
