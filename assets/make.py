# Prépare assets/index.html à partir de la page web (polices intégrées + mode mini-fenêtre).
import base64, pathlib, re, sys
here = pathlib.Path(__file__).parent
s = (here / "source.html").read_text(encoding="utf-8")
fonts = pathlib.Path(sys.argv[1])
def face(family, pkg, file, weights):
    b = base64.b64encode((fonts / pkg / "files" / file).read_bytes()).decode()
    return "@font-face{font-family:'%s';font-weight:%s;font-display:swap;src:url(data:font/woff2;base64,%s) format('woff2')}" % (family, weights, b)
css = (face("Bricolage Grotesque", "bricolage-grotesque", "bricolage-grotesque-latin-opsz-normal.woff2", "200 800")
     + face("Instrument Sans", "instrument-sans", "instrument-sans-latin-wght-normal.woff2", "400 700")
     + face("JetBrains Mono", "jetbrains-mono", "jetbrains-mono-latin-wght-normal.woff2", "100 800")
     + ".mini.floating{position:fixed;inset:0;height:auto;z-index:10}.mini button{padding:6px 16px;font-size:.78rem;margin-top:4px}")
s = re.sub(r'<link rel="preconnect"[^\n]*display=swap">', "", s, count=1)
s = s.replace("</style>", css + "</style>", 1)
def rep(old, new):
    global s
    assert old in s, old
    s = s.replace(old, new)
rep("Micro indisponible ici : ouvrez le fichier dans Brave ou Chrome.", "Micro indisponible.")
rep('". Autorisez-le pour ce site."', '"). Vérifiez Paramètres Windows > Confidentialité > Microphone."') if '". Autorisez-le pour ce site."' in s else rep("). Autorisez-le pour ce site.", "). Vérifiez Paramètres Windows > Confidentialité > Microphone.")
# Overlay : script hôte injecté dans la page principale.
rep("var A4=440,", "var ovOn=false,ovLast=0,ovLocked=false,ovAlpha=82,ovStarting=false;\n  var A4=440,")
rep("if(pipWin)pipWin.requestAnimationFrame(cb);", "if(ovOn)setTimeout(cb,33);else if(pipWin)pipWin.requestAnimationFrame(cb);")
rep("draw();next();", "draw();ovSend(false);next();")
rep('msg.textContent="Micro arrêté";\n  }', 'msg.textContent="Micro arrêté";ovSend(true);\n  }')
rep("  function drawMini(){", """  function ovSend(force){
    if(!ovOn)return;var now=performance.now();if(!force&&now-ovLast<25)return;ovLast=now;
    var f=running&&hist.length?hist[hist.length-1]:0,d={a:ovAlpha/100,run:running,f:f,names:NAMES[sel.value],t:tTimer?+tsel.value:null};
    if(f){var i=info(f);d.m=69+12*Math.log2(f/A4);d.n=NAMES[sel.value][i.idx];d.o=i.oct;d.c=i.c}
    window.ipc.postMessage("ov:data:"+JSON.stringify(d));
  }

  function drawMini(){""")
rep("setSens();idle();applyTheme();", "setSens();idle();applyTheme();\n" + (here / "overlay_host.js").read_text(encoding="utf-8"))
rep("</style>", ".top{flex-wrap:wrap}</style>")
o = (here / "overlay_template.html").read_text(encoding="utf-8")
assert "/*FONTS*/" in o
(here / "overlay.html").write_text(o.replace("/*FONTS*/", css), encoding="utf-8")
mini_js = """<script>
(function(){
  if(!window.ipc)return;
  var mini=document.getElementById('mini'),home=document.getElementById('miniHome'),app=document.querySelector('.app');
  var back=document.createElement('button'),on=false;back.textContent='Agrandir';mini.appendChild(back);
  function set(v){
    if(v===on)return;on=v;
    if(v){document.body.appendChild(mini);mini.classList.add('floating');app.style.visibility='hidden'}
    else{mini.classList.remove('floating');home.appendChild(mini);app.style.visibility=''}
    window.ipc.postMessage(v?'pip:on':'pip:off');
  }
  document.addEventListener('click',function(e){if(e.target.closest('#pip')){e.stopImmediatePropagation();set(true)}},true);
  back.addEventListener('click',function(){set(false)});
  document.addEventListener('keydown',function(e){if(e.key==='Escape')set(false)});
})();
</script>
</body>"""
rep("</body>", mini_js)
(here / "index.html").write_text(s, encoding="utf-8")
print("index.html", len(s))
