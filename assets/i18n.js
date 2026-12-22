// Translations shared by the main page and the overlay.
//
// Each file in locales/ registers one language in LOCALES. Elements name their text with
// data-i18n="key", and their attributes with data-i18n-attr="attribute:key;…". Text set from
// a script goes through I18N.set, so that it follows a later change of language.
var I18N = (function () {
  var STORAGE_KEY = "vv-language",
    FALLBACK = "en",
    current = FALLBACK,
    listeners = [];

  function has(code) {
    return Object.prototype.hasOwnProperty.call(LOCALES, code);
  }

  // Saved choice first, then the first system language we support.
  function detect() {
    var wanted = [];
    try {
      wanted.push(localStorage.getItem(STORAGE_KEY));
    } catch (e) {}
    wanted = wanted.concat(navigator.languages || [navigator.language]);
    for (var i = 0; i < wanted.length; i++) {
      var code = String(wanted[i]).slice(0, 2).toLowerCase();
      if (has(code)) return code;
    }
    return FALLBACK;
  }

  // Text for a key, with {name} replaced by params.name.
  function t(key, params) {
    var text = LOCALES[current].messages[key] || LOCALES[FALLBACK].messages[key] || key;
    return text.replace(/\{(\w+)\}/g, function (match, name) {
      return params && name in params ? params[name] : match;
    });
  }

  function translate(el) {
    if (el.dataset.i18n)
      el.textContent = t(el.dataset.i18n, JSON.parse(el.dataset.i18nParams || "null"));
    (el.dataset.i18nAttr || "").split(";").forEach(function (pair) {
      var at = pair.indexOf(":");
      if (at > 0) el.setAttribute(pair.slice(0, at).trim(), t(pair.slice(at + 1).trim()));
    });
  }

  function translateAll() {
    document.documentElement.lang = current;
    document.querySelectorAll("[data-i18n],[data-i18n-attr]").forEach(translate);
  }

  // Shows a translated text in an element.
  function set(el, key, params) {
    el.dataset.i18n = key;
    if (params) el.dataset.i18nParams = JSON.stringify(params);
    else delete el.dataset.i18nParams;
    translate(el);
  }

  // Shows a text that does not depend on the language.
  function setRaw(el, text) {
    delete el.dataset.i18n;
    delete el.dataset.i18nParams;
    el.textContent = text;
  }

  function use(code) {
    if (!has(code)) return;
    current = code;
    translateAll();
    listeners.forEach(function (listener) {
      listener(code);
    });
  }

  // Changes the language and remembers it.
  function choose(code) {
    try {
      localStorage.setItem(STORAGE_KEY, code);
    } catch (e) {}
    use(code);
  }

  // Calls the listener now, then after each change of language.
  function onChange(listener) {
    listeners.push(listener);
    listener(current);
  }

  current = detect();
  return {
    t: t,
    set: set,
    setRaw: setRaw,
    use: use,
    choose: choose,
    onChange: onChange,
    translateAll: translateAll,
    locale: function () {
      return LOCALES[current];
    },
  };
})();
