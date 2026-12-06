"use strict";
const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;
const dialog = window.__TAURI__.dialog;
const $ = (s, r = document) => r.querySelector(s);
const el = (tag, attrs = {}, ...kids) => {
  const e = document.createElement(tag);
  for (const [k, v] of Object.entries(attrs)) {
    if (k === "class") e.className = v;
    else if (k.startsWith("on")) e.addEventListener(k.slice(2), v);
    else if (v !== false && v != null) e.setAttribute(k, v === true ? "" : v);
  }
  for (const k of kids.flat()) e.append(k?.nodeType ? k : document.createTextNode(k ?? ""));
  return e;
};

const PRESETS = [
  { name: "Safe copy", note: "never deletes", opts: { archive: true, partial: true, stats: true } },
  { name: "Mirror", note: "destination = source", opts: { archive: true, delete: true, "delete-when": "--delete-after", "max-delete": "1000", stats: true } },
  { name: "Snapshots", note: "hard-linked history", opts: { archive: true, "hard-links": true, stats: true } },
  { name: "Over the internet", note: "compressed, resumable", opts: { archive: true, compress: true, partial: true, "protect-args": true, stats: true } },
  { name: "Fast local drive", note: "no delta", opts: { archive: true, "whole-file": true, stats: true } },
  { name: "USB stick (FAT/exFAT)", note: "no permissions", opts: { recursive: true, times: true, "modify-window": "2", "omit-dir-times": true, stats: true } },
];

let catalog = [];
let profile = blank();
let known = [];            // saved profile names
let running = false;

function blank() {
  return { name: "", sources: [], dest: "", ssh: { port: null, identity_file: "", extra: "" },
           schedule: { kind: "none", time: "02:00", weekday: "Sun", calendar: "" },
           options: { archive: true, stats: true } };
}

/* ------------------------------------------------------------- helpers */
function toast(msg, bad = false) {
  const t = $("#toast");
  t.textContent = msg; t.className = bad ? "bad" : ""; t.hidden = false;
  clearTimeout(toast.t); toast.t = setTimeout(() => (t.hidden = true), bad ? 6000 : 2800);
}
const isActive = (o) => {
  const v = profile.options[o.id];
  if (o.type === "list") return Array.isArray(v) && v.some((x) => x.trim());
  return v === true || (typeof v === "string" && v.trim() !== "");
};
const setOpt = (id, v) => {
  if (v === false || v === "" || v == null || (Array.isArray(v) && !v.length)) delete profile.options[id];
  else profile.options[id] = v;
};

let previewTimer;
function changed() {
  clearTimeout(previewTimer);
  previewTimer = setTimeout(refreshCommand, 120);
  const n = catalog.filter(isActive).length;
  $("#activecount").textContent = n ? `${n} option${n > 1 ? "s" : ""} switched on` : "";
}
async function refreshCommand() {
  try { $("#cmd").textContent = await invoke("command_preview", { profile: collect(), dryRun: false }); }
  catch (e) { $("#cmd").textContent = String(e); }
}
function collect() {
  profile.name = $("#name").value.trim();
  profile.dest = $("#dest").value.trim();
  const port = parseInt($("#ssh-port").value, 10);
  profile.ssh = { port: Number.isFinite(port) ? port : null, identity_file: $("#ssh-key").value.trim(), extra: $("#ssh-extra").value.trim() };
  profile.schedule = { kind: $("#sch-kind").value, time: $("#sch-time").value, weekday: $("#sch-day").value, calendar: $("#sch-cal").value };
  profile.sources = profile.sources.filter((s) => s.trim());
  return profile;
}
const isRemote = (s) => /^rsync:\/\//.test(s) || /^[^/\\:]{2,}:/.test(s.trim());

/* ----------------------------------------------------------- tabs */
function showTab(name) {
  document.querySelectorAll(".tab").forEach((t) => t.classList.toggle("on", t.id === "tab-" + name));
  document.querySelectorAll("#tabs button").forEach((b) => b.classList.toggle("on", b.dataset.tab === name));
}
$("#tabs").addEventListener("click", (e) => { const b = e.target.closest("button"); if (b) showTab(b.dataset.tab); });

/* ----------------------------------------------------------- sources */
function renderSources() {
  const ul = $("#sources"); ul.replaceChildren();
  if (!profile.sources.length) ul.append(el("li", { class: "none" }, "Nothing added yet"));
  profile.sources.forEach((s, i) => {
    const input = el("input", { value: s, spellcheck: "false", oninput: (e) => { profile.sources[i] = e.target.value; changed(); updateSsh(); } });
    const slash = el("button", { class: "slash" + (s.endsWith("/") ? " on" : ""), title: "Copy only the contents of this folder (trailing /)",
      onclick: () => { const v = profile.sources[i]; profile.sources[i] = v.endsWith("/") ? v.replace(/\/+$/, "") : v + "/"; renderSources(); changed(); } }, "/");
    ul.append(el("li", {}, input, slash, el("button", { title: "Remove", onclick: () => { profile.sources.splice(i, 1); renderSources(); changed(); updateSsh(); } }, "✕")));
  });
}
async function pick(directory, multiple) {
  const r = await dialog.open({ directory, multiple });
  return r == null ? [] : Array.isArray(r) ? r : [r];
}
$("#addfolder").onclick = async () => { for (const p of await pick(true, true)) profile.sources.push(p); renderSources(); changed(); };
$("#addfile").onclick = async () => { for (const p of await pick(false, true)) profile.sources.push(p); renderSources(); changed(); };
$("#addtext").onclick = () => { profile.sources.push(""); renderSources(); $("#sources li:last-child input")?.focus(); };
$("#pickdest").onclick = async () => { const [p] = await pick(true, false); if (p) { $("#dest").value = p; changed(); updateSsh(); } };
$("#pickkey").onclick = async () => { const [p] = await pick(false, false); if (p) { $("#ssh-key").value = p; changed(); } };
for (const id of ["#name", "#dest", "#ssh-port", "#ssh-key", "#ssh-extra"]) $(id).addEventListener("input", () => { changed(); updateSsh(); });
function updateSsh() {
  const remote = isRemote($("#dest").value) || profile.sources.some(isRemote);
  $("#sshstate").textContent = remote ? "● in use" : "";
  if (remote) $("#sshbox").open = true;
}

/* ----------------------------------------------------------- presets */
function renderPresets() {
  const box = $("#presets"); box.replaceChildren();
  for (const p of PRESETS) box.append(el("button", { class: "chip", onclick: () => {
    profile.options = { ...p.opts }; renderOptions(); changed(); toast(`Preset “${p.name}” applied. Fine-tune it under Options.`);
  } }, p.name, el("small", {}, p.note)));
}

/* ----------------------------------------------------------- options */
function renderOptions() {
  const q = $("#search").value.trim().toLowerCase();
  const root = $("#groups"); root.replaceChildren();
  const groups = new Map();
  for (const o of catalog) {
    if (q && !(o.label + " " + o.flag + " " + o.help + " " + o.group).toLowerCase().includes(q)) continue;
    if (!groups.has(o.group)) groups.set(o.group, []);
    groups.get(o.group).push(o);
  }
  if (!groups.size) root.append(el("p", { class: "hint" }, "No option matches your search."));
  for (const [g, list] of groups) {
    const on = list.filter(isActive).length;
    const grid = el("div", { class: "opts" });
    for (const o of list) grid.append(optCard(o));
    root.append(el("div", { class: "group" }, el("h4", {}, g, on ? el("b", {}, on) : ""), grid));
  }
  changed();
}
function optCard(o) {
  const active = isActive(o);
  const card = el("div", { class: "opt" + (active ? " active" : "") + (o.danger ? " danger" : "") });
  const refresh = () => { renderOptionsKeepScroll(); };
  const name = el("div", { class: "name" }, o.label, " ", el("span", { class: "flag" }, o.flag));
  let control;
  switch (o.type) {
    case "flag": {
      const sw = el("button", { class: "sw" + (profile.options[o.id] === true ? " on" : ""), role: "switch", "aria-label": o.label,
        onclick: () => { setOpt(o.id, profile.options[o.id] !== true); refresh(); } });
      card.append(el("div", { class: "top" }, name, sw), el("p", {}, o.help));
      return card;
    }
    case "radio": {
      const cur = profile.options[o.id];
      control = el("div", { class: "radio" }, o.choices.map(([flag, label]) =>
        el("button", { class: cur === flag ? "on" : "", onclick: () => { setOpt(o.id, cur === flag ? "" : flag); refresh(); } }, label)));
      break;
    }
    case "list": {
      const items = Array.isArray(profile.options[o.id]) ? profile.options[o.id] : [];
      control = el("div", { class: "listval" },
        items.map((v, i) => el("div", { class: "item" },
          el("input", { value: v, placeholder: o.placeholder || "pattern", spellcheck: "false", oninput: (e) => { items[i] = e.target.value; setOpt(o.id, items.filter((x) => x.trim())); card.classList.toggle("active", isActive(o)); changed(); } }),
          el("button", { onclick: () => { items.splice(i, 1); setOpt(o.id, items); refresh(); } }, "✕"))),
        el("button", { class: "addlink", onclick: () => { profile.options[o.id] = [...items, ""]; refresh(); setTimeout(() => card.querySelector(".item:last-of-type input")?.focus()); } }, "＋ Add"));
      if (!items.length) profile.options[o.id] && delete profile.options[o.id];
      break;
    }
    default: {
      const input = el("input", { value: profile.options[o.id] ?? "", placeholder: o.placeholder, type: o.type === "number" ? "number" : "text", spellcheck: "false",
        oninput: (e) => { setOpt(o.id, e.target.value); card.classList.toggle("active", isActive(o)); changed(); } });
      control = o.type === "path"
        ? el("div", { class: "row" }, input, el("button", { class: "btn", onclick: async () => {
            const [p] = await pick(o.id.includes("dir"), false); if (p) { input.value = p; input.dispatchEvent(new Event("input")); } } }, "…"))
        : input;
    }
  }
  card.append(el("div", { class: "top" }, name), el("p", {}, o.help), control);
  return card;
}
function renderOptionsKeepScroll() {
  const sc = $("#tab-options"), y = sc.scrollTop; renderOptions(); sc.scrollTop = y;
}
$("#search").addEventListener("input", renderOptions);

/* ----------------------------------------------------------- schedule */
function syncScheduleUi() {
  const k = $("#sch-kind").value;
  $("#sch-time-l").hidden = !["daily", "weekly"].includes(k);
  $("#sch-day-l").hidden = k !== "weekly";
  $("#sch-cal-l").hidden = k !== "custom";
}
$("#sch-kind").addEventListener("change", syncScheduleUi);
$("#sch-apply").onclick = async () => {
  try {
    const msg = await invoke("set_schedule", { profile: collect() });
    $("#sch-msg").textContent = msg; await loadProfiles(profile.name);
  } catch (e) { $("#sch-msg").textContent = String(e); toast(String(e), true); }
};

/* ----------------------------------------------------------- profiles */
async function loadProfiles(select) {
  known = await invoke("list_profiles");
  const nav = $("#profiles"); nav.replaceChildren();
  if (!known.length) nav.append(el("div", { class: "empty" }, "No saved backups yet."));
  for (const p of known) {
    nav.append(el("button", { class: p.name === select ? "on" : "", onclick: () => open(p) },
      el("span", { class: "dot" + (p.schedule.kind !== "none" && p.schedule.kind ? " sch" : "") }), p.name,
      el("em", { title: "Delete", onclick: async (ev) => { ev.stopPropagation(); if (confirm(`Delete “${p.name}”?`)) { await invoke("delete_profile", { name: p.name }); if (profile.name === p.name) open(blank()); loadProfiles(); } } }, "✕")));
  }
}
function open(p) {
  profile = structuredClone(p);
  $("#name").value = p.name; $("#dest").value = p.dest;
  $("#ssh-port").value = p.ssh.port ?? ""; $("#ssh-key").value = p.ssh.identity_file; $("#ssh-extra").value = p.ssh.extra;
  $("#sch-kind").value = p.schedule.kind || "none"; $("#sch-time").value = p.schedule.time || "02:00";
  $("#sch-day").value = p.schedule.weekday || "Sun"; $("#sch-cal").value = p.schedule.calendar || "";
  $("#sch-msg").textContent = "";
  syncScheduleUi(); renderSources(); renderOptions(); updateSsh();
  document.querySelectorAll("#profiles button").forEach((b) => b.classList.toggle("on", b.firstChild.nextSibling?.textContent === p.name));
  showTab("where");
}
$("#new").onclick = () => { open(blank()); $("#name").focus(); loadProfiles(); };
$("#save").onclick = async () => {
  try { await invoke("save_profile", { profile: collect() }); toast("Saved."); await loadProfiles(profile.name); }
  catch (e) { toast(String(e), true); }
};
$("#copycmd").onclick = () => navigator.clipboard.writeText($("#cmd").textContent).then(() => toast("Command copied."));

/* ----------------------------------------------------------- run */
const log = $("#log");
function addLog(text, err) {
  const cls = err ? "e" : /^\*deleting/.test(text) ? "del" : /^>f\+{5,}|^cd\+{5,}/.test(text) ? "new" : /^[>c<][fdL]/.test(text) ? "upd" : "";
  const line = el("div", cls ? { class: cls } : {}, text);
  const stick = log.scrollTop + log.clientHeight >= log.scrollHeight - 40;
  log.append(line); if (stick) log.scrollTop = log.scrollHeight;
}
function setRunning(on) {
  running = on;
  $("#go").hidden = on; $("#preview").hidden = on; $("#cancel").hidden = !on;
  const b = $("#runbadge"); b.hidden = false; b.className = on ? "" : b.className;
}
async function start(dryRun) {
  const p = collect();
  try { await invoke("command_preview", { profile: p, dryRun }); } catch (e) { toast(String(e), true); showTab("where"); return; }
  log.replaceChildren(); $("#bar").style.width = "0"; $("#pct").textContent = "0%";
  for (const id of ["#rate", "#eta", "#files"]) $(id).textContent = "";
  $("#result").hidden = true;
  showTab("run"); setRunning(true);
  addLog(dryRun ? "Preview: nothing will be changed." : "Starting backup…");
  try { await invoke("start_run", { profile: p, dryRun }); } catch (e) { setRunning(false); toast(String(e), true); }
}
$("#go").onclick = () => start(false);
$("#preview").onclick = () => start(true);
$("#cancel").onclick = () => invoke("cancel_run");

listen("run-event", ({ payload: ev }) => {
  if (ev.kind === "log") addLog(ev.text, ev.err);
  else if (ev.kind === "progress") {
    $("#bar").style.width = ev.percent + "%"; $("#pct").textContent = ev.percent + "%";
    $("#rate").textContent = ev.rate; $("#eta").textContent = "ETA " + ev.eta;
    $("#files").textContent = ev.files_total ? `${ev.files_done} / ${ev.files_total} items` : "";
  } else if (ev.kind === "done") {
    setRunning(false);
    const r = $("#result"), b = $("#runbadge");
    r.hidden = false;
    if (ev.cancelled) { r.className = "info"; r.textContent = "Stopped."; b.className = "bad"; }
    else if (ev.code === 0) { r.className = "ok"; r.textContent = ev.dry_run ? "Preview finished. Nothing was changed. Review the list below, then press Back up now." : "Backup finished successfully."; b.className = "ok"; $("#bar").style.width = "100%"; $("#pct").textContent = "100%"; }
    else { r.className = "bad"; r.textContent = `rsync stopped with code ${ev.code}. See the log for details.`; b.className = "bad"; }
  }
});

/* ----------------------------------------------------------- start */
(async function init() {
  catalog = (await invoke("catalog")).map((o) => ({ ...o, type: o.kind.type, choices: o.kind.choices }));
  renderPresets();
  try {
    const i = await invoke("rsync_info");
    $("#rsyncinfo").replaceChildren(el("b", {}, i.bundled ? "Bundled rsync" : "System rsync"), el("br"), i.version.replace(/^rsync\s+/, ""),
      i.bundled ? "" : el("div", { class: "warn" }, "Development build: not bundled"));
  } catch (e) { $("#rsyncinfo").textContent = String(e); }
  await loadProfiles();
  open(known[0] ?? blank());
  syncScheduleUi();
})();
