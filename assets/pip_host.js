// Mini-fenêtre (application Windows uniquement) : remplace le PiP du navigateur.
(function () {
  if (!window.ipc) return;
  var mini = document.getElementById("mini"),
    home = document.getElementById("miniHome"),
    app = document.querySelector(".app"),
    back = document.createElement("button"),
    on = false;
  back.textContent = "Agrandir";
  mini.appendChild(back);

  function set(v) {
    if (v === on) return;
    on = v;
    if (v) document.body.appendChild(mini);
    else home.appendChild(mini);
    mini.classList.toggle("floating", v);
    app.style.visibility = v ? "hidden" : "";
    window.ipc.postMessage(v ? "pip:on" : "pip:off");
  }

  // En phase de capture, pour passer avant le PiP du navigateur.
  document.addEventListener(
    "click",
    function (e) {
      if (!e.target.closest("#pip")) return;
      e.stopImmediatePropagation();
      set(true);
    },
    true,
  );
  back.addEventListener("click", function () {
    set(false);
  });
  document.addEventListener("keydown", function (e) {
    if (e.key === "Escape") set(false);
  });
})();
