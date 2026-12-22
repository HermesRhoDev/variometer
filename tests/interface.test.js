// Teste les pages générées dans Chromium, avec un faux micro et la vraie politique de sécurité.
const { test, before, after, beforeEach, afterEach } = require("node:test");
const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const { chromium } = require("playwright");

const ROOT = path.join(__dirname, "..");
const read = (name) => fs.readFileSync(path.join(ROOT, name), "utf8");
const CSP = read("src/webview.rs")
  .match(/const CSP: &str = "([^"]+)"/)[1]
  .replace(/\\\s+/g, "");

let browser, context, page, errors;

before(async () => {
  browser = await chromium.launch({
    args: [
      "--use-fake-ui-for-media-stream",
      "--use-fake-device-for-media-stream",
      "--autoplay-policy=no-user-gesture-required",
    ],
  });
});
after(() => browser.close());

async function open(file) {
  const p = await context.newPage();
  p.on("pageerror", (e) => errors.push(e.message));
  p.on("console", (m) => m.type() === "error" && errors.push(m.text()));
  await p.route("**/*", (route) =>
    route.request().url() === "https://app.localhost/"
      ? route.fulfill({
          contentType: "text/html; charset=utf-8",
          headers: { "content-security-policy": CSP },
          body: read(file),
        })
      : route.abort(),
  );
  await p.goto("https://app.localhost/");
  return p;
}

beforeEach(async () => {
  errors = [];
  context = await browser.newContext();
  await context.addInitScript(() => {
    window.sent = [];
    window.streams = [];
    window.oscillators = [];
    window.ipc = { postMessage: (m) => window.sent.push(m) };

    // Le vrai micro factice, avec un signal choisi par le test (window.pitch, en Hz).
    window.pitch = 440;
    const media = navigator.mediaDevices;
    const open = media.getUserMedia.bind(media);
    media.getUserMedia = async (constraints) => {
      const s = await open(constraints);
      window.streams.push(s);
      return s;
    };
    AnalyserNode.prototype.getFloatTimeDomainData = function (buffer) {
      const step = (2 * Math.PI * window.pitch) / this.context.sampleRate;
      for (let i = 0; i < buffer.length; i++)
        buffer[i] = window.pitch ? 0.3 * Math.sin(step * i) : 0;
    };
    const start = OscillatorNode.prototype.start;
    OscillatorNode.prototype.start = function (when) {
      const record = { ended: false };
      window.oscillators.push(record);
      this.addEventListener("ended", () => (record.ended = true));
      return start.call(this, when);
    };
  });
  page = await open("assets/index.html");
});
afterEach(async () => {
  await context.close();
  assert.deepEqual(errors, [], "aucune erreur dans la page");
});

const text = (selector) => page.textContent(selector);
const listening = () =>
  page.waitForFunction(() => document.querySelector("#msg").textContent === "Écoute en cours");
const trackStates = () => page.evaluate(() => streams.map((s) => s.getTracks()[0].readyState));

test("affiche la note chantée", async () => {
  await page.click("#toggle");
  await page.waitForFunction(() => document.querySelector("#hz").textContent === "440.0");
  assert.equal(await text("#note"), "La");
  assert.equal(await text("#oct"), "4");
  assert.equal(await text("#cents"), "0 cents");
});

test("détecte juste sur toute la plage annoncée", async () => {
  await page.click("#toggle");
  await listening();
  for (const hz of [62, 82.4, 110, 261.6, 659.3, 1046.5]) {
    await page.evaluate((f) => (window.pitch = f), hz);
    await page.waitForFunction(
      (f) => Math.abs(1200 * Math.log2(+document.querySelector("#hz").textContent / f)) < 5,
      hz,
      { timeout: 3000 },
    );
  }
});

test("un double-clic n'ouvre qu'une écoute et l'arrêt libère le micro", async () => {
  await page.evaluate(() => {
    const b = document.querySelector("#toggle");
    b.click();
    b.click();
  });
  await listening();
  await page.click("#toggle");
  assert.equal(await text("#msg"), "Micro arrêté");
  assert.deepEqual(await trackStates(), ["ended"]);
});

test("changer de micro pendant le démarrage ne laisse aucun flux ouvert", async () => {
  await page.evaluate(() => {
    document.querySelector("#toggle").click();
    document.querySelector("#dev").dispatchEvent(new Event("change"));
  });
  await listening();
  await page.waitForFunction(() => streams.length === 2);
  const states = await trackStates();
  assert.equal(states.filter((s) => s === "live").length, 1);
  await page.click("#toggle");
  assert.deepEqual(await trackStates(), ["ended", "ended"]);
});

test("signale un micro débranché, puis permet de reprendre", async () => {
  await page.click("#toggle");
  await listening();
  await page.evaluate(() => streams[0].getTracks()[0].dispatchEvent(new Event("ended")));
  assert.equal(await text("#msg"), "Micro déconnecté.");
  assert.equal(await text("#toggle"), "Activer le micro");
  await page.click("#toggle");
  await listening();
});

test("un refus du micro est expliqué et le bouton reste utilisable", async () => {
  await page.evaluate(() => {
    navigator.mediaDevices.getUserMedia = () =>
      Promise.reject(new DOMException("", "NotAllowedError"));
  });
  await page.click("#toggle");
  await page.waitForFunction(() =>
    /^Micro refusé/.test(document.querySelector("#msg").textContent),
  );
  assert.match(await text("#msg"), /Paramètres Windows/);
  assert.equal(await page.isEnabled("#toggle"), true);
});

test("arrêter la note de référence coupe le son aussitôt", async () => {
  await page.fill("#tdur", "30");
  await page.click("#tbtn");
  await page.waitForTimeout(300);
  await page.click("#tbtn");
  await page.waitForFunction(() => oscillators[0].ended, null, { timeout: 1000 });
  assert.equal(await text("#tbtn"), "Lancer la note");
});

test("relancer la note ne superpose pas deux sons", async () => {
  await page.click("#tbtn");
  await page.waitForTimeout(200);
  await page.click("#tbtn");
  await page.click("#tbtn");
  await page.waitForTimeout(500);
  assert.deepEqual(await page.evaluate(() => oscillators.map((o) => o.ended)), [true, false]);
  assert.match(await text("#tinfo"), /^Note en cours/);
});

test("refuse un diapason et des durées hors bornes", async () => {
  await page.fill("#a4", "442");
  for (const value of ["9999", "399", ""]) {
    await page.fill("#a4", value);
    await page.press("#a4", "Tab");
    assert.equal(await page.inputValue("#a4"), "442");
  }
  await page.fill("#tdur", "-5");
  await page.press("#tdur", "Tab");
  assert.equal(await page.inputValue("#tdur"), "1");
});

test("la courbe avance selon le temps, pas selon la fréquence de l'écran", async () => {
  // Position finale du tracé après 1,5 s, avec des images rapprochées puis espacées.
  const reach = async (delay) => {
    const p = await context.newPage();
    await p.route("**/*", (r) =>
      r.fulfill({ contentType: "text/html; charset=utf-8", body: read("assets/index.html") }),
    );
    await p.addInitScript((ms) => {
      window.requestAnimationFrame = (cb) => setTimeout(cb, ms);
      const arc = CanvasRenderingContext2D.prototype.arc;
      CanvasRenderingContext2D.prototype.arc = function (x, ...rest) {
        window.start ??= performance.now();
        window.speed = ((x / this.canvas.width) * 7000) / (performance.now() - window.start);
        return arc.call(this, x, ...rest);
      };
    }, delay);
    await p.goto("https://app.localhost/");
    await p.click("#toggle");
    await p.waitForTimeout(2500);
    const speed = await p.evaluate(() => window.speed);
    await p.close();
    return speed;
  };
  const [fast, slow] = [await reach(7), await reach(40)];
  assert.ok(Math.abs(fast / slow - 1) < 0.15, `${fast} contre ${slow}`);
});

test("l'overlay démarre le micro et reçoit les mesures", async () => {
  assert.deepEqual(await page.evaluate(() => sent), ["ov:ready:0"]);
  await page.evaluate(() => vvOverlayState(true, false, true));
  await listening();
  await page.waitForFunction(() =>
    sent.some((m) => m.startsWith("ov:data:") && m.includes('"n":"La"')),
  );
  const data = await page.evaluate(() => sent.findLast((m) => m.startsWith("ov:data:")).slice(8));

  const overlay = await open("assets/overlay.html");
  await overlay.evaluate((json) => push(JSON.parse(json)), data);
  assert.equal(await overlay.textContent("#note"), "La");
  await overlay.click("#lock");
  assert.deepEqual(await overlay.evaluate(() => sent), ["ov:lock:1"]);
});

test("la mini-fenêtre s'ouvre et se quitte avec Échap", async () => {
  await page.click("#pip");
  assert.equal(await page.isVisible("#mini"), true);
  await page.keyboard.press("Escape");
  assert.equal(await page.isVisible("#mini"), false);
  assert.deepEqual(await page.evaluate(() => sent), ["ov:ready:0", "pip:on", "pip:off"]);
});

test("retrouve les réglages au lancement suivant", async () => {
  await page.selectOption("#notation", "en");
  await page.selectOption("#tsel", "69");
  await page.fill("#a4", "442");
  await page.press("#a4", "Tab");
  await page.fill("#sens", "-50");
  await page.uncheck("#tlisten");
  await page.reload();
  assert.equal(await page.inputValue("#notation"), "en");
  assert.equal(await page.inputValue("#tsel"), "69");
  assert.equal(await page.inputValue("#a4"), "442");
  assert.equal(await text("#sensVal"), "-50 dB");
  assert.equal(await page.isChecked("#tlisten"), false);
  // Le diapason retrouvé s'applique bien à la mesure : 442 Hz est un La juste.
  await page.evaluate(() => (window.pitch = 442));
  await page.click("#toggle");
  await page.waitForFunction(() => document.querySelector("#cents").textContent === "0 cents");
  assert.equal(await text("#note"), "A");
});

test("ignore des réglages enregistrés invalides", async () => {
  for (const saved of [
    "{",
    "null",
    "3",
    JSON.stringify({ a4: "9999", notation: "xx", tdur: null, tsel: "2", tlisten: "non", mic: 5 }),
  ]) {
    await page.evaluate((s) => localStorage.setItem("vv-settings", s), saved);
    await page.reload();
    assert.equal(await page.inputValue("#a4"), "440");
    assert.equal(await page.inputValue("#notation"), "fr");
    assert.equal(await page.inputValue("#tdur"), "3");
    assert.equal(await page.inputValue("#tsel"), "60");
    assert.equal(await page.isChecked("#tlisten"), true);
  }
});

test("retrouve le micro choisi, même si son identifiant a changé", async () => {
  await page.click("#toggle");
  await listening();
  await page.waitForFunction(() => document.querySelector("#dev").options.length > 2);
  await page.selectOption("#dev", { index: 2 });
  await listening();
  const label = await text("#dev option:checked");
  await page.evaluate(() => {
    const saved = JSON.parse(localStorage.getItem("vv-settings"));
    saved.mic.id = "ancien";
    localStorage.setItem("vv-settings", JSON.stringify(saved));
  });
  await page.reload();
  assert.equal(await text("#dev option:checked"), label);

  await page.click("#toggle");
  await listening();
  const live = await page.evaluate(() =>
    streams.map((s) => s.getTracks()[0]).filter((t) => t.readyState === "live"),
  );
  assert.equal(live.length, 1);
  assert.equal(await page.evaluate(() => streams.at(-1).getTracks()[0].label), label);
  await page.waitForFunction(() => document.querySelector("#dev").options.length > 2);
  assert.equal(await text("#dev option:checked"), label);
  assert.notEqual(await page.inputValue("#dev"), "ancien");
});

test("un micro choisi puis débranché est remplacé, sans être oublié", async () => {
  await page.evaluate(() =>
    localStorage.setItem("vv-settings", '{"mic":{"id":"absent","label":"Mon micro"}}'),
  );
  await page.reload();
  assert.equal(await page.textContent("#dev option:checked"), "Mon micro");
  await page.click("#toggle");
  await page.waitForFunction(() => /introuvable/.test(document.querySelector("#msg").textContent));
  assert.equal(await page.inputValue("#dev"), "");
  await page.selectOption("#notation", "en");
  const saved = await page.evaluate(() => JSON.parse(localStorage.getItem("vv-settings")));
  assert.equal(saved.mic.id, "absent");
});

test("affiche les licences", async () => {
  await page.click("text=Licences");
  const licenses = await text("#about pre");
  for (const name of ["GNU GENERAL PUBLIC LICENSE", "JetBrains Mono", "WebView2 SDK", "wry "])
    assert.ok(licenses.includes(name), name);
  await page.click("text=Voir le code source");
  await page.click("text=Fermer");
  assert.equal(await page.isVisible("#about"), false);
  assert.ok(await page.evaluate(() => sent.includes("source:open")));
});

test("propose la mise à jour, l'installe et signale un échec", async () => {
  assert.equal(await page.isVisible(".update"), false);
  await page.evaluate(() => vvUpdate("available", "2.0.0", "1.2.0"));
  assert.match(await text(".update span"), /2\.0\.0 est disponible \(vous avez la 1\.2\.0\)/);
  await page.click("text=Voir les nouveautés");
  await page.click("text=Mettre à jour");
  assert.deepEqual(await page.evaluate(() => sent.slice(1)), ["update:open", "update:install"]);

  await page.evaluate(() => vvUpdate("installing", "2.0.0", "1.2.0"));
  assert.equal(await page.locator(".update button:visible").count(), 0);

  await page.evaluate(() => vvUpdate("failed", "2.0.0", "1.2.0"));
  assert.equal(await page.isVisible("text=Réessayer"), true);
  await page.click("text=Plus tard");
  assert.equal(await page.isVisible(".update"), false);
});

test("la politique de sécurité bloque tout accès réseau", async () => {
  const blocked = await page.evaluate(() =>
    fetch("https://app.localhost/x").then(
      () => false,
      () => true,
    ),
  );
  assert.equal(blocked, true);
  assert.ok(errors.some((e) => /Content Security Policy/.test(e)));
  errors = [];
});
