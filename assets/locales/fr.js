// French.
var LOCALES = window.LOCALES || {};
LOCALES.fr = {
  name: "Français",
  notation: "fr",
  messages: {
    "app.name": "Variomètre vocal",
    "language.label": "Langue",
    "theme.light": "☀ Mode clair",
    "theme.dark": "☾ Mode sombre",

    "mic.start": "Activer le micro",
    "mic.stop": "Arrêter le micro",
    "mic.off": "Micro arrêté",
    "mic.listening": "Écoute en cours",
    "mic.unplugged": "Micro déconnecté.",
    "mic.fallback": "Micro choisi introuvable : écoute du micro par défaut",
    "mic.none": "Aucun micro détecté.",
    "mic.busy": "Micro utilisé par une autre application.",
    "mic.gone": "Ce micro n’est plus disponible.",
    "mic.denied": "Micro refusé ({error}). Autorisez-le pour ce site.",
    "mic.deniedWindows":
      "Micro refusé ({error}). Vérifiez Paramètres Windows > Confidentialité > Microphone.",
    "mic.unavailable": "Micro indisponible.",
    "mic.unavailableBrowser": "Micro indisponible ici : ouvrez le fichier dans Brave ou Chrome.",
    "mic.label": "Entrée micro",
    "mic.default": "Micro par défaut",
    "mic.saved": "Micro enregistré",
    "mic.numbered": "Micro {number}",

    "threshold.label": "Seuil de détection",
    "threshold.help":
      "La barre montre le volume capté. La note s’affiche quand elle dépasse le trait vertical.",
    "tuning.label": "Diapason (La4, en Hz)",
    "notation.label": "Notation",

    "tone.label": "Note de référence",
    "tone.note": "Note à jouer",
    "tone.duration": "Durée (s)",
    "tone.interval": "Toutes les (s)",
    "tone.volume": "Volume",
    "tone.listen": "Détecter ma voix pendant la note",
    "tone.start": "Lancer la note",
    "tone.stop": "Arrêter la note",
    "tone.playing": "Note en cours : {note} ({hz} Hz)",
    "tone.next": "Prochaine note dans {seconds} s",
    "tone.help":
      "Avec des haut-parleurs, décochez la détection : le micro entendrait la note jouée. Un casque évite le problème.",

    "gauge.label": "Justesse",
    "graph.label": "Historique de la hauteur",

    "pip.open": "Mode PiP",
    "pip.close": "Fermer le PiP",
    "pip.expand": "Agrandir",
    "pip.help":
      "Le mode PiP ouvre une petite fenêtre flottante qui reste au premier plan pendant que vous travaillez ailleurs.",
    "pip.unsupported": "Le mode PiP n’est pas pris en charge par ce navigateur.",
    "pip.failed": "Impossible d’ouvrir le PiP.",

    "overlay.label": "Overlay",
    "overlay.open": "Overlay",
    "overlay.close": "Fermer l’overlay",
    "overlay.locked": "Verrouillé : les clics passent à travers",
    "overlay.opacity": "Opacité du fond",
    "overlay.helpToggle": "Alt+Maj+O : afficher ou masquer.",
    "overlay.helpLock": "Alt+Maj+L : verrouiller ou déverrouiller.",
    "overlay.helpGame": "Pour un jeu, choisissez le mode « plein écran fenêtré ».",
    "overlay.noHotkeys": "Raccourcis indisponibles : ils sont déjà pris par un autre programme.",
    "overlay.waiting": "En attente",
    "overlay.drag": "Glissez pour placer",
    "overlay.lock": "Verrouiller",
    "overlay.lockShortcut": "Alt+Maj+L",

    "update.available": "La version {version} est disponible (vous avez la {current}).",
    "update.installing": "Installation de la version {version}… L’application va redémarrer.",
    "update.failed": "La mise à jour a échoué.",
    "update.install": "Mettre à jour",
    "update.retry": "Réessayer",
    "update.notes": "Voir les nouveautés",
    "update.manual": "Télécharger à la main",
    "update.later": "Plus tard",

    "about.label": "Licences",
    "about.text":
      "Variomètre vocal, © 2026 HermesRhoDev, est un logiciel libre sous licence GNU GPL version 3, fourni sans aucune garantie. Son code source est public. Il contient les éléments suivants :",
    "about.source": "Voir le code source",
    "about.close": "Fermer",
  },
};
