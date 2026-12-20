"use strict";

const $ = (id) => document.getElementById(id);
const $$ = (query) => Array.from(document.querySelectorAll(query));
const bytes = (text) => new TextEncoder().encode(text).length;
const t = (key) =>
  messages[key]?.[$("lang").selectedIndex] ?? messages.invalid_input[$("lang").selectedIndex];

const symbols = {
 diamond:"M12 2 22 12 12 22 2 12Z M12 8 16 12 12 16 8 12Z",
  scan: "M3 8V5a2 2 0 0 1 2-2h3m8 0h3a2 2 0 0 1 2 2v3m0 8v3a2 2 0 0 1-2 2h-3m-8 0H5a2 2 0 0 1-2-2v-3M3 12h18M7 8h10M7 16h10",
  create: "M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8z M14 2v6h6M8.5 14h7M12 10.5v7",
  link: "M10 13a5 5 0 0 0 7 .1l3-3a5 5 0 1 0-7-7l-1.7 1.7M14 11a5 5 0 0 0-7-.1l-3 3a5 5 0 1 0 7 7l1.7-1.7",
  help: "M22 12a10 10 0 1 1-20 0 10 10 0 1 1 20 0M9 9a3 3 0 1 1 4 2.8c-1 .4-1 1-1 2M12 17h.01",
  globe: "M22 12a10 10 0 1 1-20 0 10 10 0 1 1 20 0M2 12h20M12 2c-6 6-6 14 0 20 6-6 6-14 0-20",
  down: "M6 9l6 6 6-6",
  arrow: "M4 12h16m-6-6 6 6-6 6",
  close: "M5 5l14 14M5 19 19 5",
  edit: "M12 4H5a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2h13a2 2 0 0 0 2-2v-7M9 15l1-4 8-8a2 2 0 0 1 3 3l-8 8z",
  trash: "M3 6h18M9 6V3h6v3M6 6l1 15h10l1-15M10 10v7m4-7v7",
  erase: "M20 20H8l-5-5a2 2 0 0 1 0-3l9-9a2 2 0 0 1 3 0l6 6a2 2 0 0 1 0 3l-8 8M7 8l10 9",
  shield: "M12 2c3 2 5 3 9 4v5c0 5-4 9-9 11-5-2-9-6-9-11V6c4-1 6-2 9-4ZM8 12l3 3 5-6",
  spark: "M10 4c1 6 2 7 8 8-6 1-7 2-8 8-1-6-2-7-8-8 6-1 7-2 8-8ZM19 2v6M16 5h6M19 17v4m-2-2h4",
  qr: "M3 3h7v7H3zm11 0h7v7h-7zM3 14h7v7H3zm11 0h3v3h4m-7 1v3h3m4 0h.01M21 14h.01",
  lock: "M6 10h12a2 2 0 0 1 2 2v7a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2v-7a2 2 0 0 1 2-2ZM7 10V7a5 5 0 1 1 10 0v3M12 14v3",
  search: "M18 10a8 8 0 1 1-16 0 8 8 0 1 1 16 0Zm-2 6 6 6",
  details: "M8 5h13M8 12h13M8 19h13M3 5h.01M3 12h.01M3 19h.01",
  reset: "M3 4v6h6M3 10a9 9 0 1 1 1 7",
  copy: "M9 9h12v12H9zM5 15H3V3h12v2",
};
function el(tag, className = "", text = "") {
  const node = document.createElement(tag);
  node.className = className;
  node.textContent = text;
  return node;
}
function icon(name) {
  const node = el("i");
  node.setAttribute("aria-hidden", "true");
  // Only fixed, internal vector paths ever use HTML. All memo and URL data uses text nodes.
  node.innerHTML =
    '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"><path d="' +
    symbols[name] +
    '"/></svg>';
  return node;
}
$$("i[data-icon]").forEach((i) => i.replaceWith(icon(i.dataset.icon)));
function button(key, cls, action, glyph) {
  const b = el("button", cls, t(key));
  b.addEventListener("click", action);
  if (glyph) b.prepend(icon(glyph));
  return b;
}
function empty(glyph, title, description) {
  const box = el("div", "empty");
  box.append(
    icon(glyph),
    el("h3", "", t(title)),
    el("p", "", t(description)),
  );
  return box;
}

// Responses carry no authority after their input changes.
let page = "memo",
  scanID = 0,
  buildID = 0,
  readID = 0,
  addrID = 0,
  validateTimer;
let report = null,
  built = null,
  payments = null,
  addressState = null;
let busy = false,
  wasRedacted = false;
const exampleAddress =
  "ztestsapling1quyqjzstpsxsurcszyfpx9q4zct3sxg6rvwp68slyqsjygeyy5nzw2pf9g4jctfw9ucrzm8sp9w";
const exampleURI = "zcash:" + exampleAddress + "?amount=0.001&memo=Q2FsbCBtZSBvbiArNyA3MDEgMTIzIDQ1IDY3";
const showError = (id, key = "") => {
  const node = $(id);
  node.hidden = !key;
  node.dataset.key = key;
  node.textContent = key ? t(key) : "";
};
async function post(path, body) {
  let response, data;
  try {
    response = await fetch("/api/" + path, {
      method: "POST",
      cache: "no-store",
      credentials: "omit",
      redirect: "error",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify(body),
      signal: AbortSignal.timeout(10000),
    });
    data = await response.json();
  } catch {
    throw new Error("offline");
  }
  if (!response.ok || data.ok !== true) throw new Error(data.error || "invalid_input");
  return data;
}
function heading() {
 $("number").textContent="/ 0"+({memo:1,build:2,read:3})[page];
  $("headline").textContent = t(page + "H") + " ";
  $("accent").textContent = t(page + "A");
  $("lead").textContent = t(page + "L");
}
function navigate(to) {
  page = to;
  $$("[data-page]").forEach((b) => {
    $(b.dataset.page).hidden = b.dataset.page !== page;
    if (b.dataset.page === page) b.setAttribute("aria-current", "page");
    else b.removeAttribute("aria-current");
  });
  heading();
  window.scrollTo(0, 0);
}
$$("[data-page]").forEach((b) => (b.onclick = () => navigate(b.dataset.page)));
function updateCounters() {
  const n = bytes($("text").value);
  for (const id of ["count", "draftCount"]) {
    $(id).textContent = n + " / 512 " + t("bytes");
    $(id).classList.toggle("over", n > 512);
  }
  $("clear").disabled = !n;
}
function updateMemo(value) {
  ++scanID;
  ++buildID;
  busy = false;
  report = null;
  built = null;
  wasRedacted = false;
  // The two editor views always refer to the same draft.
  for (const id of ["text", "draft"]) if ($(id).value !== value) $(id).value = value;
  showError("memoError", bytes(value) > 512 ? "memo_too_long" : "");
  showError("buildError", bytes(value) > 512 ? "memo_too_long" : "");
  updateCounters();
  renderScan();
  renderBuild();
}
for (const id of ["text", "draft"]) $(id).oninput = () => updateMemo($(id).value);
$("clear").onclick = () => {
  updateMemo("");
  $("text").focus();
};
$("example").onclick = () => {
  updateMemo(t("demo"));
  runScan();
};
$("mask").onmousedown = (e) => e.preventDefault();
$("mask").onclick = () => {
  const { value, selectionStart: a, selectionEnd: b } = $("text");
  if (a === b) {
    showError("memoError", "selectFirst");
    $("text").focus();
    return;
  }
  updateMemo(value.slice(0, a) + "[…]" + value.slice(b));
  runScan(true);
};
function highlighted(text, findings) {
  const div = el("div", "snippet"),
    chars = Array.from(text);
  let i = 0;
  for (const f of findings) {
    div.append(
      chars.slice(i, f.start).join(""),
      el("mark", "", f.kind === "INVISIBLE" ? "[!]" : chars.slice(f.start, f.end).join("")),
    );
    i = f.end;
  }
  div.append(chars.slice(i).join(""));
  return div;
}
function renderScan() {
  const out = $("findings"),
    status = $("status"),
    hits = report?.findings;
  const state = busy ? "scanning" : !hits ? "idle" : hits.length ? "flagged" : "checked";
  status.textContent = t(state);
  status.dataset.state = state;
  $("scan").disabled = busy;
  out.replaceChildren();
  if (!hits) {
    out.append(empty("scan", busy ? "scanning" : "ready", "readyBody"));
    return;
  }
  const value = $("text").value;
  if (!hits.length) {
    out.append(empty("diamond", wasRedacted ? "cleaned" : "none", "manual"));
    if (bytes(value) <= 512)
      out.append(button("proceed", "secondary", () => navigate("build"), "create"));
    return;
  }
  out.append(el("strong", "resultTitle", t("count") + " · " + hits.length));
  const stack = el("div", "stack");
  hits.forEach((f, index) => {
    const row = el("div", "finding");
    const remove = button(
      "hide",
      "plain",
      () => {
        const chars = Array.from(value);
        chars.splice(f.start, f.end - f.start, f.kind === "INVISIBLE" ? "" : "[…]");
        updateMemo(chars.join(""));
        runScan(true);
      },
      "erase",
    );
    remove.setAttribute("aria-label", t("hide") + " " + t(f.kind) + " " + (index + 1));
    row.append(el("span", "", t(f.kind)), remove);
    stack.append(row);
  });
  out.append(
    highlighted(value, hits),
    stack,
    button(
      "all",
      "secondary",
      () => {
        updateMemo(report.redacted);
        runScan(true);
      },
      "erase",
    ),
    el("p", "small", t("manual")),
  );
}
async function runScan(redacted = false) {
  const value = $("text").value,
    id = ++scanID;
  busy = false;
  report = null;
  if (!value) {
    renderScan();
    showError("memoError", "emptyMemo");
    return;
  }
  busy = true;
  renderScan();
  showError("memoError", bytes(value) > 512 ? "memo_too_long" : "");
  try {
    const data = await post("scan", { memo: value });
    if (id !== scanID) return;
    report = data;
    wasRedacted = redacted;
  } catch (e) {
    if (id === scanID) showError("memoError", e.message);
  } finally {
    if (id === scanID) {
      busy = false;
      renderScan();
    }
  }
}
$("scan").onclick = () => runScan();
$("text").onkeydown = (e) => {
  if ((e.ctrlKey || e.metaKey) && e.key === "Enter") {
    e.preventDefault();
    runScan();
  }
};
$("rescan").onclick = () => {
  navigate("memo");
  runScan();
};

const unit = (net) => (net === "testnet" ? "TAZ" : "ZEC");
function details(p) {
  const out = el(
    "div",
    "address",
    t(p.network) +
      " · " +
      t(p.kind) +
      (p.kind === "unified" ? " (" + p.receivers.map(t).join(", ") + ")" : ""),
  );
  if (p.network === "mainnet") out.append(el("p", "warn", t("mainWarning")));
  for (const key of p.warnings) out.append(el("p", "warn", t(key)));
  return out;
}
function renderAddress() {
  const network = $("network").value;
  $("amountLabel").textContent = t("amount") + " (" + unit(network) + ") · " + t("optional");
  $("addr").placeholder = network === "testnet" ? "utest1…" : "u1…";
  const out = $("addressInfo");
  out.replaceChildren();
  if (!addressState) return;
  if (addressState.error) {
    out.append(el("p", "warn", t(addressState.error)));
    return;
  }
  out.append(el("div", "address", t("verified")), details(addressState));
  if (addressState.network !== network) out.append(el("p", "warn", t("wrong_network")));
}
function invalidateBuild() {
  ++buildID;
  built = null;
  showError("buildError");
  renderBuild();
}
function checkAddress() {
  invalidateBuild();
  const address = $("addr").value.trim(),
    id = ++addrID;
  addressState = null;
  renderAddress();
  clearTimeout(validateTimer);
  if (!address) return;
  validateTimer = setTimeout(async () => {
    let result;
    try {
      result = await post("validate", { address });
    } catch (e) {
      result = { error: e.message };
    }
    if (id === addrID) {
      addressState = result;
      renderAddress();
    }
  }, 280);
}
$("addr").oninput = checkAddress;
$("network").onchange = checkAddress;
$("amount").oninput = invalidateBuild;
function drawQR(bits) {
  const canvas = el("canvas"),
    size = Math.sqrt(bits.length);
  const cell = 6;
  canvas.width = canvas.height = (size + 8) * cell;
  canvas.setAttribute("aria-label", t("linkTitle") + " QR");
  const ctx = canvas.getContext("2d");
  ctx.fillStyle = "#fff";
  ctx.fillRect(0, 0, canvas.width, canvas.height);
  ctx.fillStyle = "#110b0d";
  for (let i = 0; i < bits.length; i++) {
    if (bits[i] === "1")
      ctx.fillRect(((i % size) + 4) * cell, (Math.floor(i / size) + 4) * cell, cell, cell);
  }
  return canvas;
}
function renderBuild() {
  const out = $("output");
  $("generate").disabled = false;
  out.replaceChildren();
  if (!built) {
    out.append(empty("qr", "waitQR", "waitQRBody"));
    return;
  }
  const { payment: p, qr, uri } = built;
  const copy = button(
    "copy",
    "primary",
    async () => {
      try {
        await navigator.clipboard.writeText(uri);
        copy.textContent = t("copied");
      } catch {
        copy.textContent = t("copyFail");
      }
    },
    "copy",
  );
  const inspect = button(
    "recheck",
    "plain",
    () => {
      setURI(uri);
      navigate("read");
      inspectLink();
    },
    "search",
  );
  out.append(
    el("strong", "resultTitle", t("validLink")),
    details(p),
    el(
      "p",
      "subtle",
      t("amount") + " · " + (p.amount_zec ? p.amount_zec + " " + unit(p.network) : t("missing")),
    ),
    drawQR(qr),
    el("code", "", uri),
    el("p", "small", t("visible")),
    copy,
    inspect,
  );
}
$("generate").onclick = async () => {
  invalidateBuild();
  const id = buildID;
  const input = {
    address: $("addr").value.trim(),
    amount: $("amount").value.trim(),
    network: $("network").value,
    memo: $("draft").value,
  };
  $("generate").disabled = true;
  try {
    const data = await post("request", input);
    if (id !== buildID) return;
    built = data;
    renderBuild();
    if (page === "build" && innerWidth <= 850) $("output").scrollIntoView({ block: "start" });
  } catch (e) {
    if (id === buildID) showError("buildError", e.message);
  } finally {
    if (id === buildID) $("generate").disabled = false;
  }
};
function setURI(uri) {
  ++readID;
  payments = null;
  if ($("uri").value !== uri) $("uri").value = uri;
  showError("readError");
  renderRead();
}
function renderRead() {
  const out = $("payments");
  out.replaceChildren();
  $("inspect").disabled = false;
  if (!payments) {
    out.append(empty("link", "waitLink", "waitLinkBody"));
    return;
  }
  if ($("uri").value.trim() === exampleURI) out.append(el("p", "warn", t("sample")));
  out.append(el("strong", "resultTitle", t("recipients") + " · " + payments.length));
  if (payments.length > 1) out.append(el("p", "warn", t("many")));
  for (const [idx, p] of payments.entries()) {
    const block = el("section", "payment");
    block.append(
      el(
        "h3",
        "",
        "#" +
          (idx + 1) +
          " · " +
          (p.amount_zec === null ? t("missing") : p.amount_zec + " " + unit(p.network)),
      ),
      details(p),
    );
    const dl = el("dl");
    function pair(key, value, cls = "") {
      dl.append(el("dt", "", t(key)), el("dd", cls, value));
    }
    pair("recipient", p.address, "mono");
    if (p.label !== null) pair("label", p.label);
    if (p.message !== null) pair("message", p.message);
    if (p.memo !== null) {
      dl.append(el("dt", "", t("memoTitle")));
      const dd = el("dd");
      dd.append(highlighted(p.memo, p.memo_findings));
      dl.append(dd);
      if (p.memo_findings.length)
        dl.append(el("dd", "small", p.memo_findings.map((f) => t(f.kind)).join(" · ")));
    } else if (!p.warnings.includes("opaque_memo")) pair("memoTitle", t("missing"));
    block.append(dl);
    out.append(block);
  }
}
async function inspectLink() {
  const uri = $("uri").value.trim();
  setURI($("uri").value);
  const id = readID;
  $("inspect").disabled = true;
  try {
    const result = await post("inspect", { uri });
    if (id !== readID) return;
    payments = result.payments;
    renderRead();
    if (page === "read" && innerWidth <= 850) $("payments").scrollIntoView({ block: "start" });
  } catch (e) {
    if (id === readID) showError("readError", e.message);
  } finally {
    if (id === readID) $("inspect").disabled = false;
  }
}
$("uri").oninput = () => setURI($("uri").value);
$("clearLink").onclick = () => setURI("");
$("exampleLink").onclick = () => {
  setURI(exampleURI);
  inspectLink();
};
$("inspect").onclick = inspectLink;
function translate() {
  document.documentElement.lang = $("lang").value;
  $$("[data-t]").forEach((n) => (n.textContent = t(n.dataset.t)));
  $$("[data-ph]").forEach((n) => (n.placeholder = t(n.dataset.ph)));
  $$("[data-key]").forEach((n) => showError(n.id, n.dataset.key));
  $("network").setAttribute("aria-label", t("network"));
  $("help").setAttribute("aria-label", t("how"));
  $("close").setAttribute("aria-label", t("close"));
  $("explanation").replaceChildren(
    ...["about1", "about2", "about3", "about4"].map((key) => el("p", "", t(key))),
  );
  heading();
  updateCounters();
  renderScan();
  renderAddress();
  renderBuild();
  renderRead();
}
$("how").onclick = $("help").onclick = () => $("dialog").showModal();
$("close").onclick = () => $("dialog").close();
$("lang").onchange = translate;
function reset() {
  $("addr").value = $("amount").value = "";
  $("network").value = "testnet";
  checkAddress();
  updateMemo("");
  setURI("");
  navigate("memo");
}
$("reset").onclick = reset;
window.addEventListener("pagehide", reset);
const language = navigator.language.split("-")[0];
$("lang").value = ["en", "ru", "kk"].includes(language) ? language : "en";
reset();
translate();
fetch("/api/health", { cache: "no-store", credentials: "omit" })
  .then((r) => r.json())
  .then((data) => {
    if (!data.ok) showError("offline", "offline");
  })
  .catch(() => showError("offline", "offline"));

$("guide").onclick=()=> $("dialog").showModal();
