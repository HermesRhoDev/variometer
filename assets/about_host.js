// Licenses of the project and of what it contains (Windows app only).
(function () {
  if (!window.ipc) return;
  var dialog = document.getElementById("about"),
    link = document.createElement("button");
  link.className = "sec";
  I18N.set(link, "about.label");
  link.addEventListener("click", function () {
    dialog.showModal();
  });
  document.querySelector(".side").appendChild(link);
  document.getElementById("aboutClose").addEventListener("click", function () {
    dialog.close();
  });
  document.getElementById("aboutSource").addEventListener("click", function () {
    window.ipc.postMessage("source:open");
  });
  I18N.translateAll();
})();
