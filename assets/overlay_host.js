// Overlay (application Windows uniquement).
// make.py insère ce fichier dans le script de source.html, dont il utilise les variables.
if (window.ipc) {
  (function () {
    var locked = false,
      alpha = 82,
      last = 0;
    try {
      locked = localStorage.getItem("vv-ov-lock") === "1";
      alpha = +localStorage.getItem("vv-ov-alpha") || alpha;
    } catch (e) {}

    function save(key, value) {
      try {
        localStorage.setItem(key, value);
      } catch (e) {}
    }

    // Envoie la mesure en cours à l’overlay, au plus toutes les 25 ms sauf si force est vrai.
    overlay.send = function (force) {
      var now = performance.now();
      if (!overlay.active || (!force && now - last < 25)) return;
      last = now;
      var f = running && hist.length ? hist[hist.length - 1].f : 0,
        data = {
          a: alpha / 100,
          run: running,
          f: f,
          names: NAMES[sel.value],
          t: tTimer ? +tsel.value : null,
        };
      if (f) {
        var i = info(f);
        data.m = toMidi(f);
        data.n = NAMES[sel.value][i.idx];
        data.o = i.oct;
        data.c = i.c;
      }
      window.ipc.postMessage("ov:data:" + JSON.stringify(data));
    };

    var toggleBtn = document.createElement("button");
    toggleBtn.className = "sec";
    toggleBtn.textContent = "Overlay";
    pipBtn.parentNode.insertBefore(toggleBtn, pipBtn);

    var box = document.createElement("div");
    box.className = "fld";
    box.innerHTML =
      '<span class="l">Overlay</span>' +
      '<label class="chk"><input id="ovlock" type="checkbox">Verrouillé : les clics passent à travers</label>' +
      '<label class="fld">Opacité du fond<input id="ovalpha" type="range" min="20" max="100"></label>' +
      '<p class="help">Alt+Maj+O : afficher ou masquer.<br>Alt+Maj+L : verrouiller ou déverrouiller.<br>' +
      "Pour un jeu, choisissez le mode « plein écran fenêtré ».</p>" +
      '<div id="ovwarn" class="help" hidden>Raccourcis indisponibles : ils sont déjà pris par un autre programme.</div>';
    var side = document.querySelector(".side");
    side.insertBefore(box, side.firstChild);

    var lockBox = $("ovlock"),
      alphaRange = $("ovalpha");
    lockBox.checked = locked;
    alphaRange.value = alpha;

    toggleBtn.addEventListener("click", function () {
      window.ipc.postMessage("ov:toggle");
    });
    lockBox.addEventListener("change", function () {
      window.ipc.postMessage("ov:lock:" + (lockBox.checked ? 1 : 0));
    });
    alphaRange.addEventListener("input", function () {
      alpha = +alphaRange.value;
      save("vv-ov-alpha", alpha);
      overlay.send(true);
    });

    // Appelée par l’application à chaque changement d’état de l’overlay.
    window.vvOverlayState = function (shown, isLocked, hotkeysOk) {
      var wasShown = overlay.active;
      overlay.active = shown;
      lockBox.checked = isLocked;
      $("ovwarn").hidden = hotkeysOk;
      save("vv-ov-lock", isLocked ? "1" : "0");
      toggleBtn.textContent = shown ? "Fermer l’overlay" : "Overlay";
      if (shown === wasShown) return;
      if (running) next();
      else if (shown && !starting) start();
      overlay.send(true);
    };

    setInterval(function () {
      if (!running) overlay.send(true);
    }, 250);
    window.ipc.postMessage("ov:ready:" + (locked ? 1 : 0));
  })();
}
