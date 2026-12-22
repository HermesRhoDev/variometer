  /* --- Overlay (application Windows uniquement) --- */
  if(window.ipc){(function(){
    try{ovLocked=localStorage.getItem("vv-ov-lock")==="1";ovAlpha=+localStorage.getItem("vv-ov-alpha")||82}catch(e){}
    var ob=document.createElement("button");ob.className="sec";ob.textContent="Overlay";
    pipBtn.parentNode.insertBefore(ob,pipBtn);
    var box=document.createElement("div");box.className="fld";
    box.innerHTML='<span class="l">Overlay</span><label class="chk"><input id="ovlock" type="checkbox">Verrouillé : les clics passent à travers</label><label class="fld">Opacité du fond<input id="ovalpha" type="range" min="20" max="100"></label><p class="help">Alt+Maj+O : afficher ou masquer.<br>Alt+Maj+L : verrouiller ou déverrouiller.<br>Pour un jeu, choisissez le mode « plein écran fenêtré ».</p><div id="ovwarn" class="help" hidden>Raccourcis indisponibles : ils sont déjà pris par un autre programme.</div>';
    var side=document.querySelector(".side");side.insertBefore(box,side.firstChild);
    var lock=$("ovlock"),alpha=$("ovalpha");lock.checked=ovLocked;alpha.value=ovAlpha;
    ob.addEventListener("click",function(){window.ipc.postMessage("ov:toggle")});
    lock.addEventListener("change",function(){window.ipc.postMessage("ov:lock:"+(lock.checked?1:0))});
    alpha.addEventListener("input",function(){ovAlpha=+alpha.value;try{localStorage.setItem("vv-ov-alpha",ovAlpha)}catch(e){}ovSend(true)});
    window.vvOverlayState=function(on,locked,hotkeys){
      var was=ovOn;ovOn=on;ovLocked=locked;lock.checked=locked;$("ovwarn").hidden=hotkeys;
      try{localStorage.setItem("vv-ov-lock",locked?"1":"0")}catch(e){}
      ob.textContent=on?"Fermer l’overlay":"Overlay";
      if(on&&!was){
        if(running)next();else if(!ovStarting){ovStarting=true;start().finally(function(){ovStarting=false;ovSend(true)})}
        ovSend(true);
      }else if(!on&&was&&running)next();
    };
    setInterval(function(){if(!running)ovSend(true)},250);
    window.ipc.postMessage("ov:ready:"+(ovLocked?1:0));
  })()}
