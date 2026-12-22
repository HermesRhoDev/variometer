// Proposition de mise à jour (application Windows uniquement).
(function () {
  if (!window.ipc) return;
  var box = document.createElement("div"),
    label = document.createElement("span");
  box.className = "update";
  box.setAttribute("role", "status");
  box.hidden = true;
  box.appendChild(label);

  function addButton(text, className, action) {
    var b = document.createElement("button");
    b.textContent = text;
    b.className = className;
    b.addEventListener("click", action);
    box.appendChild(b);
    return b;
  }
  var install = addButton("Mettre à jour", "", function () {
      window.ipc.postMessage("update:install");
    }),
    open = addButton("Voir les nouveautés", "sec", function () {
      window.ipc.postMessage("update:open");
    }),
    later = addButton("Plus tard", "sec", function () {
      box.hidden = true;
    });
  document.querySelector(".app").appendChild(box);

  // Appelée par l’application : step vaut "available", "installing" ou "failed".
  window.vvUpdate = function (step, version, current) {
    var installing = step === "installing",
      failed = step === "failed";
    label.textContent = installing
      ? "Installation de la version " + version + "… L’application va redémarrer."
      : failed
        ? "La mise à jour a échoué."
        : "La version " + version + " est disponible (vous avez la " + current + ").";
    install.textContent = failed ? "Réessayer" : "Mettre à jour";
    open.textContent = failed ? "Télécharger à la main" : "Voir les nouveautés";
    install.hidden = open.hidden = later.hidden = installing;
    box.hidden = false;
  };
})();
