// The overview, progress tables and checkpoint links work without JavaScript.
const form = document.querySelector("form[data-index]");
if (form) loadIndex(form).catch(() => {
  document.querySelector("#status").textContent = "Search unavailable. Use the index or JSON download.";
});

async function loadIndex(form) {
  const response = await fetch("../" + form.dataset.index);
  if (!response.ok) throw new Error(response.statusText);
  const entries = await response.json();
  const query = form.elements.q;
  const moduleFilter = form.elements.module;
  const body = document.querySelector("#results tbody");
  const status = document.querySelector("#status");
  const pager = document.querySelector("#pager");
  const prev = document.querySelector("#prev");
  const next = document.querySelector("#next");
  const size = 25;
  const params = new URLSearchParams(location.search);
  query.value = params.get("q") || "";
  if (moduleFilter) {
    moduleFilter.value = params.get("module") || "";
    if (moduleFilter.selectedIndex < 0) moduleFilter.selectedIndex = 0;
  }
  let page = Math.max(1, parseInt(params.get("page"), 10) || 1);
  const index = entries.map(entry => Object.values(entry).join(" ").toLowerCase());

  function link(cell, text, url) {
    const anchor = document.createElement("a");
    anchor.textContent = text;
    anchor.href = url;
    cell.append(anchor);
  }

  function render() {
    const terms = query.value.trim().toLowerCase().split(/\s+/);
    const selected = moduleFilter?.value;
    const matches = entries.filter((row, i) =>
      (!selected || row.module === selected) && terms.every(term => index[i].includes(term))
    );
    const pages = Math.ceil(matches.length / size);
    page = Math.min(page, pages || 1);
    const start = (page - 1) * size;
    const visible = matches.slice(start, start + size);
    body.replaceChildren();
    for (const item of visible) {
      const row = body.insertRow();
      if (moduleFilter) {
        row.insertCell().textContent = item.address;
        const name = row.insertCell();
        name.textContent = item.rust;
        if (item.candidate) {
          const detail = document.createElement("small");
          detail.textContent = item.candidate;
          name.append(detail);
        }
        row.insertCell().textContent = item.module;
        const path = item.file.split("/").map(encodeURIComponent).join("/");
        link(row.insertCell(), item.file, "https://github.com/the-mario-bros-team/NSMBWDecompilation/blob/main/" + path);
      } else {
        link(row.insertCell(), item.title, item.url);
        row.insertCell().textContent = item.file;
      }
    }
    const noun = moduleFilter ? "function" : "document";
    const total = matches.length.toLocaleString("en-US") + " " + noun + (matches.length === 1 ? "" : "s");
    const range = (start + 1).toLocaleString("en-US") + "–" + (start + visible.length).toLocaleString("en-US");
    status.textContent = pages > 1 ? range + " of " + total : total;
    if (!matches.length) status.textContent = "No matches. Try a different search or reset the filters.";
    document.querySelector("#results").hidden = !matches.length;
    pager.hidden = pages < 2;
    prev.disabled = page <= 1;
    next.disabled = page >= pages;
    document.querySelector("#number").textContent = "Page " + page + " of " + pages;
    const state = new URLSearchParams();
    if (query.value) state.set("q", query.value);
    if (selected) state.set("module", selected);
    if (page > 1) state.set("page", page);
    history.replaceState(null, "", location.pathname + (state.size ? "?" + state : ""));
  }

  function filter() {
    page = 1;
    render();
  }
  form.addEventListener("input", filter);
  form.addEventListener("submit", event => event.preventDefault());
  form.addEventListener("reset", () => {
    query.focus();
    requestAnimationFrame(filter);
  });
  for (const [button, delta] of [[prev, -1], [next, 1]]) {
    button.addEventListener("click", () => {
      page += delta;
      render();
      form.scrollIntoView({ block: "start" });
      query.focus({ preventScroll: true });
    });
  }
  render();
  form.hidden = false;
  document.querySelector("#fallback").hidden = true;
}
