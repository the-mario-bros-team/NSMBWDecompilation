// The overview, progress tables and checkpoint links work without JavaScript.
const form = document.querySelector("form[data-index]");
if (form) loadIndex(form).catch(() => {
  document.querySelector("#status").textContent = "Search unavailable. Use the index or JSON download.";
});

async function loadIndex(form) {
  const response = await fetch("../" + form.dataset.index);
  if (!response.ok) throw new Error(response.statusText);
  const entries = await response.json();
  const findings = form.dataset.index === "findings.json";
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

  function detail(cell, text) {
    const note = document.createElement("small");
    note.textContent = text;
    cell.append(note);
    return note;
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
        const address = row.insertCell();
        address.textContent = item.address;
        const name = row.insertCell();
        const module = row.insertCell();
        module.textContent = item.module;
        const source = row.insertCell();
        if (item.file) {
          const path = item.file.split("/").map(encodeURIComponent).join("/");
          link(source, item.file, "https://github.com/the-mario-bros-team/NSMBWDecompilation/blob/main/" + path);
        }
        if (findings) {
          detail(address, "P1 " + item.p1_address);
          name.textContent = item.name;
          detail(name, item.description);
          detail(module, item.confidence + " confidence");
          if (item.rust) detail(source, item.rust);
          if (!item.in_ledger) detail(source, item.file ? "Outside the ledger" : "No source identified");
        } else {
          name.textContent = item.rust;
          if (item.candidate) detail(name, item.candidate);
          if (item.mod_name) {
            link(detail(name, ""), item.mod_name + " · " + item.mod_confidence + " confidence",
              "../findings/?q=" + encodeURIComponent(item.address));
          }
        }
      } else {
        link(row.insertCell(), item.title, item.url);
        row.insertCell().textContent = item.file;
      }
    }
    const noun = findings ? "finding" : moduleFilter ? "function" : "document";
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
