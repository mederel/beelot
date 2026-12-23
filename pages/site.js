// The language switch and the copy buttons; the page reads fine without them.
(function () {
  var root = document.documentElement;
  var choices = ["en", "fr", "nl"];
  function show(lang) {
    root.dataset.lang = lang;
    root.lang = lang;
    document.querySelectorAll(".langs button").forEach(function (button) {
      button.setAttribute("aria-pressed", String(button.dataset.lang === lang));
    });
  }
  if (document.querySelector(".langs")) {
    var stored = null;
    try { stored = localStorage.getItem("beelot.site.language"); } catch (error) { /* storage is blocked */ }
    var preferred = stored || (navigator.language || "en").slice(0, 2).toLowerCase();
    show(choices.indexOf(preferred) >= 0 ? preferred : "en");
    document.querySelectorAll(".langs button").forEach(function (button) {
      button.addEventListener("click", function () {
        show(button.dataset.lang);
        try { localStorage.setItem("beelot.site.language", button.dataset.lang); } catch (error) { /* storage is blocked */ }
      });
    });
  }
  if (navigator.clipboard) {
    document.querySelectorAll("button[data-copy]").forEach(function (button) {
      button.hidden = false;
      button.addEventListener("click", function () {
        navigator.clipboard.writeText(document.getElementById(button.dataset.copy).textContent.trim());
      });
    });
  }
})();

// The docs search: the index is fetched on the first query, and the page keeps its links without it.
(function () {
  var box = document.querySelector(".doc-search");
  if (!box) return;
  var input = document.getElementById("doc-search");
  var list = document.getElementById("doc-search-results");
  var index = null;
  var loading = null;
  box.hidden = false;
  function load() {
    if (!loading) {
      loading = fetch(new URL("search-index.json", document.baseURI))
        .then(function (response) { return response.json(); })
        .then(function (data) { index = data; return data; });
    }
    return loading;
  }
  function snippet(text, term) {
    var at = text.toLowerCase().indexOf(term);
    var start = Math.max(0, at - 50);
    return (start > 0 ? "…" : "") + text.slice(start, at + term.length + 90).trim() + "…";
  }
  function search(query) {
    var terms = query.toLowerCase().split(/\s+/).filter(Boolean);
    list.textContent = "";
    if (!terms.length || !index) return;
    var hits = index.filter(function (page) {
      var all = (page.title + " " + page.headings.join(" ") + " " + page.text).toLowerCase();
      return terms.every(function (term) { return all.indexOf(term) >= 0; });
    });
    if (!hits.length) {
      var none = document.createElement("li");
      none.className = "doc-search-empty";
      none.textContent = "No page matches.";
      list.appendChild(none);
      return;
    }
    hits.slice(0, 12).forEach(function (page) {
      var item = document.createElement("li");
      var link = document.createElement("a");
      link.href = page.url;
      var title = document.createElement("strong");
      title.textContent = page.title;
      var where = document.createElement("span");
      where.textContent = page.group + " · " + snippet(page.text, terms[0]);
      link.appendChild(title);
      link.appendChild(where);
      item.appendChild(link);
      list.appendChild(item);
    });
  }
  input.addEventListener("input", function () {
    var query = input.value;
    load().then(function () { search(query); });
  });
})();
