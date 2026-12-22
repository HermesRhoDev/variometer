// Update prompt (Windows app only).
(function () {
  if (!window.ipc) return;
  var box = document.createElement("div"),
    label = document.createElement("span");
  box.className = "update";
  box.setAttribute("role", "status");
  box.hidden = true;
  box.appendChild(label);

  function addButton(key, className, action) {
    var b = document.createElement("button");
    I18N.set(b, key);
    b.className = className;
    b.addEventListener("click", action);
    box.appendChild(b);
    return b;
  }
  var install = addButton("update.install", "", function () {
      window.ipc.postMessage("update:install");
    }),
    open = addButton("update.notes", "sec", function () {
      window.ipc.postMessage("update:open");
    }),
    later = addButton("update.later", "sec", function () {
      box.hidden = true;
    });
  document.querySelector(".app").appendChild(box);

  // Called by the app: step is "available", "installing" or "failed".
  window.vvUpdate = function (step, version, current) {
    var installing = step === "installing",
      failed = step === "failed";
    I18N.set(label, "update." + step, { version: version, current: current });
    I18N.set(install, failed ? "update.retry" : "update.install");
    I18N.set(open, failed ? "update.manual" : "update.notes");
    install.hidden = open.hidden = later.hidden = installing;
    box.hidden = false;
  };
})();
