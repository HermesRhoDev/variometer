// Overlay (Windows app only).
// make.py inserts this file into the script of source.html, whose variables it uses.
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

    // Sends the current reading to the overlay, at most every 25 ms unless force is true.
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
    I18N.set(toggleBtn, "overlay.open");
    pipBtn.parentNode.insertBefore(toggleBtn, pipBtn);

    var box = document.createElement("div");
    box.className = "fld";
    box.innerHTML =
      '<span class="l" data-i18n="overlay.label"></span>' +
      '<label class="chk"><input id="ovlock" type="checkbox"><span data-i18n="overlay.locked"></span></label>' +
      '<label class="fld"><span data-i18n="overlay.opacity"></span><input id="ovalpha" type="range" min="20" max="100"></label>' +
      '<div class="help"><div data-i18n="overlay.helpToggle"></div><div data-i18n="overlay.helpLock"></div>' +
      '<div data-i18n="overlay.helpGame"></div></div>' +
      '<div id="ovwarn" class="help" data-i18n="overlay.noHotkeys" hidden></div>';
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

    // Called by the app whenever the state of the overlay changes.
    window.vvOverlayState = function (shown, isLocked, hotkeysOk) {
      var wasShown = overlay.active;
      overlay.active = shown;
      lockBox.checked = isLocked;
      $("ovwarn").hidden = hotkeysOk;
      save("vv-ov-lock", isLocked ? "1" : "0");
      I18N.set(toggleBtn, shown ? "overlay.close" : "overlay.open");
      if (shown === wasShown) return;
      if (running) next();
      else if (shown && !starting) start();
      overlay.send(true);
    };

    setInterval(function () {
      if (!running) overlay.send(true);
    }, 250);
    I18N.translateAll();
    window.ipc.postMessage("ov:ready:" + (locked ? 1 : 0));
  })();
}
