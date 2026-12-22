// Licences du projet et de ce qu’il contient (application Windows uniquement).
(function () {
  if (!window.ipc) return;
  var dialog = document.getElementById("about"),
    link = document.createElement("button");
  link.className = "sec";
  link.textContent = "Licences";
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
})();
