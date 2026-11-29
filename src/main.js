import "@fontsource-variable/figtree";
import "@fontsource/reem-kufi/600.css";
import "@fontsource/reem-kufi/700.css";
import "@fontsource/amiri/700.css";
import "./styles.css";
import logoUrl from "./assets/logo.png";
import { call, errText, isDesktop, openPath, openUrl } from "./api.js";

const FEEDBACK_EMAIL = "areedzgonzales@gmail.com";
const WEB3FORMS_KEY = import.meta.env.VITE_WEB3FORMS_KEY || "";

/* ================= small helpers ================= */
const $ = (id) => document.getElementById(id);
const esc = (s) => String(s ?? "").replace(/[&<>"']/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" })[c]);
const peso = (n) => "₱" + Number(n || 0).toLocaleString("en-PH", { minimumFractionDigits: 2, maximumFractionDigits: 2 });
const pesoShort = (n) => (n >= 1e6 ? "₱" + (n / 1e6).toFixed(2) + "M" : "₱" + Math.round(n).toLocaleString("en-PH"));
const units = (n) => (Number.isInteger(+n) ? String(+n) : (+n).toFixed(1));
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

function tile(c, o) {
  const W = 120, R = 40, f = (n) => n.toFixed(2);
  const star = (cx, cy, r, ri) => { let d = ""; for (let k = 0; k < 16; k++) { const a = (k * 22.5 * Math.PI) / 180, rr = k % 2 ? ri : r; d += (k ? "L" : "M") + f(cx + rr * Math.sin(a)) + " " + f(cy - rr * Math.cos(a)); } return d + "Z"; };
  const oct = (cx, cy, r) => { let d = ""; for (let k = 0; k < 8; k++) { const a = ((k * 45 + 22.5) * Math.PI) / 180; d += (k ? "L" : "M") + f(cx + r * Math.sin(a)) + " " + f(cy - r * Math.cos(a)); } return d + "Z"; };
  const pts = [[60, 60], [0, 0], [120, 0], [0, 120], [120, 120]], mids = [[60, 0], [0, 60], [120, 60], [60, 120]];
  let big = "", ring = "", small = "", dia = "";
  for (const [x, y] of pts) { big += star(x, y, R, R * 0.54); ring += oct(x, y, R * 1.18); small += star(x, y, R * 0.42, R * 0.3); }
  for (const [x, y] of mids) dia += star(x, y, 13, 6.5);
  const svg = `<svg xmlns='http://www.w3.org/2000/svg' width='${W}' height='${W}' viewBox='0 0 ${W} ${W}'><g fill='none' stroke='${c}' stroke-linejoin='round'><path d='${ring}' stroke-width='.8' opacity='${o * 0.6}'/><path d='${big}' stroke-width='1.3' opacity='${o}'/><path d='${small}' stroke-width='.9' opacity='${o * 0.8}'/><path d='${dia}' stroke-width='1' opacity='${o * 0.9}'/></g><g fill='${c}' opacity='${o}'>${pts.map(([x, y]) => `<circle cx='${x}' cy='${y}' r='2.2'/>`).join("")}${mids.map(([x, y]) => `<circle cx='${x}' cy='${y}' r='1.6'/>`).join("")}</g></svg>`;
  return `url("data:image/svg+xml,${encodeURIComponent(svg)}")`;
}
document.documentElement.style.setProperty("--pat", tile("#d6bd5c", 0.42));
const ORN = `<svg class="orn" viewBox="0 0 40 40" aria-hidden="true"><g fill="none" stroke="#bea741" stroke-width="2.6" stroke-linejoin="round"><rect x="9" y="9" width="22" height="22" rx="1.5"/><rect x="9" y="9" width="22" height="22" rx="1.5" transform="rotate(45 20 20)"/></g><circle cx="20" cy="20" r="4" fill="#bea741"/></svg>`;

const I = {
  dash: '<path d="M3 13h8V3H3zM13 21h8V11h-8zM3 21h8v-6H3zM13 3v6h8V3z"/>',
  stu: '<circle cx="9" cy="8" r="4"/><path d="M2 21c0-4 3-6 7-6s7 2 7 6M17 11a3 3 0 1 0 0-6M22 21c0-3-2-5-4-5.5"/>',
  enr: '<path d="M4 4h12l4 4v12H4z"/><path d="M8 12h8M8 16h5M12 8v8"/>',
  sec: '<rect x="3" y="4" width="18" height="17" rx="2"/><path d="M3 9h18M8 2v4M16 2v4M7 13h4M7 17h7"/>',
  cash: '<rect x="2" y="6" width="20" height="13" rx="2"/><circle cx="12" cy="12.5" r="3"/><path d="M6 10v5M18 10v5"/>',
  grd: '<path d="M12 3 2 8l10 5 10-5z"/><path d="M6 10.5V16c3 2.5 9 2.5 12 0v-5.5"/>',
  set: '<circle cx="12" cy="12" r="3"/><path d="M12 2v3M12 19v3M4.2 4.2l2.1 2.1M17.7 17.7l2.1 2.1M2 12h3M19 12h3M4.2 19.8l2.1-2.1M17.7 6.3l2.1-2.1"/>',
  sun: '<circle cx="12" cy="12" r="4"/><path d="M12 2v2M12 20v2M4.9 4.9l1.4 1.4M17.7 17.7l1.4 1.4M2 12h2M20 12h2M4.9 19.1l1.4-1.4M17.7 6.3l1.4-1.4"/>',
  moon: '<path d="M21 12.8A9 9 0 1 1 11.2 3a7 7 0 0 0 9.8 9.8z"/>',
  list: '<path d="M8 6h13M8 12h13M8 18h13M3 6h.01M3 12h.01M3 18h.01"/>',
  search: '<circle cx="11" cy="11" r="7"/><path d="m20 20-3.5-3.5"/>',
  out: '<path d="M15 4h4v16h-4M10 8l-4 4 4 4M6 12h10"/>',
  key: '<circle cx="8" cy="15" r="4"/><path d="M11 12l9-9M17 6l3 3"/>',
  print: '<path d="M6 9V3h12v6M6 18H4v-7h16v7h-2M8 14h8v7H8z"/>',
  folder: '<path d="M3 6h7l2 2h9v11H3z"/>',
};
const icon = (k) => `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">${I[k]}</svg>`;
const NAV = [["dashboard", "Dashboard", "dash"], ["students", "Students", "stu"], ["enroll", "Enrollment", "enr"], ["classes", "Classes", "sec"], ["cashier", "Cashier", "cash"], ["grades", "Grades", "grd"], ["school", "School setup", "set"]];
const DAYS = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
const DAY1 = { Mon: "M", Tue: "T", Wed: "W", Thu: "Th", Fri: "F", Sat: "S", Sun: "Su" };
const GRADES = ["1.00", "1.25", "1.50", "1.75", "2.00", "2.25", "2.50", "2.75", "3.00", "5.00", "INC", "DRP"];

const mins = (t) => { const [h, m] = t.split(":").map(Number); return h * 60 + m; };
const hm = (t) => { let [h, m] = t.split(":").map(Number); h = h % 12 || 12; return `${h}:${String(m).padStart(2, "0")}`; };
const ap = (t) => (+t.split(":")[0] >= 12 ? "PM" : "AM");
const span = (s, e) => (ap(s) === ap(e) ? `${hm(s)}–${hm(e)} ${ap(e)}` : `${hm(s)} ${ap(s)}–${hm(e)} ${ap(e)}`);
const sched = (times) => { const g = {}; (times || []).forEach((x) => { const k = x.start + x.end; (g[k] = g[k] || { s: x.start, e: x.end, d: "" }).d += DAY1[x.day] || x.day; }); return Object.values(g).map((x) => `${x.d} ${span(x.s, x.e)}`).join(", ") || "No schedule yet"; };
const rooms = (times) => [...new Set((times || []).map((x) => x.room).filter(Boolean))].join(", ");
const ini = (s) => ((s.first || "?")[0] + (s.last || "?")[0]).toUpperCase();
const fullName = (s) => `${s.first} ${s.last}`;
const isNum = (g) => /^\d/.test(g || "");
const remark = (g) => (!g ? ["", "Not yet encoded"] : g === "5.00" ? ["bad", "Failed"] : g === "INC" ? ["warn", "Incomplete"] : g === "DRP" ? ["", "Dropped"] : ["ok", "Passed"]);
const semLabel = (sem) => (sem === "Summer" ? "Summer" : sem + " Sem");

/* ================= feedback: notifications, busy buttons, loading bar ================= */
const NI = { ok: '<path d="M5 12.5l4.5 4.5L19 7.5"/>', err: '<path d="M7 7l10 10M17 7 7 17"/>', info: '<path d="M12 11v6M12 7.5h.01"/>', gold: '<path d="M12 3l2.6 5.6 6 .7-4.5 4.1 1.2 6L12 16.5 6.7 19.4l1.2-6L3.4 9.3l6-.7z"/>' };
function notify(kind, title, msg = "", ms = 4200, action) {
  const box = $("toasts"), n = document.createElement("div");
  n.className = "nt " + kind;
  n.setAttribute("role", kind === "err" ? "alert" : "status");
  n.innerHTML = `<div class="ni"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round">${NI[kind]}</svg></div><div><b>${esc(title)}</b>${msg ? `<p>${esc(msg)}</p>` : ""}${action ? `<button class="linkbtn" style="margin-top:6px">${esc(action.label)}</button>` : ""}</div><button class="nx" aria-label="Dismiss">×</button><i style="animation-duration:${ms}ms"></i>`;
  const kill = () => { n.classList.add("out"); setTimeout(() => n.remove(), 300); };
  n.querySelector(".nx").onclick = kill;
  if (action) n.querySelector(".linkbtn").onclick = () => { action.run(); kill(); };
  box.appendChild(n);
  while (box.children.length > 4) box.firstChild.remove();
  setTimeout(kill, ms);
}
const fail = (e, title = "That didn't work") => notify("err", title, errText(e), 6000);
async function busy(btn, label, fn) {
  if (btn?.classList.contains("busy")) return;
  const html = btn?.innerHTML;
  if (btn) { btn.classList.add("busy"); btn.innerHTML = `<span class="spin"></span>${esc(label)}`; }
  const t0 = performance.now();
  try { return await fn(); }
  finally {
    const left = 350 - (performance.now() - t0);
    if (left > 0) await sleep(left);
    if (btn && document.body.contains(btn)) { btn.classList.remove("busy"); btn.innerHTML = html; }
  }
}
function flagField(id, msg) {
  const el = $(id);
  if (el) { el.classList.add("bad"); el.focus(); el.addEventListener("input", () => el.classList.remove("bad"), { once: true }); }
  notify("err", msg);
  return false;
}
function loading() { const b = $("loadbar"); b.classList.remove("on"); void b.offsetWidth; b.classList.add("on"); setTimeout(() => b.classList.remove("on"), 600); }
const val = (id) => ($(id)?.value ?? "").trim();

/* ================= modal ================= */
function openM(html, narrow) { $("sheet").className = "sheet" + (narrow ? " narrow" : ""); $("sheet").innerHTML = html; $("modal").classList.add("open"); setTimeout(() => $("sheet").querySelector("input:not([type=checkbox]),select,textarea")?.focus(), 60); }
const closeM = () => $("modal").classList.remove("open");
function confirmBox(title, msg, okLabel, run, danger) {
  openM(`<h2>${esc(title)}</h2><p class="mute">${esc(msg)}</p><div class="row"><button class="btn ${danger ? "" : "pri"}" id="cfok" ${danger ? 'style="background:var(--red);border-color:var(--red);color:#fff"' : ""}>${esc(okLabel)}</button><button class="btn" data-act="close">Cancel</button></div>`, true);
  $("cfok").onclick = (e) => busy(e.currentTarget, "Working", async () => { try { await run(); closeM(); } catch (x) { fail(x); } });
}

/* ================= app state ================= */
let BOOT = {}, ME = null;
const REF = { settings: {}, terms: [], programs: [], subjects: [], scholarships: [], fees: [], term: null };
async function loadRef() {
  const [settings, terms, programs, subjects, scholarships, fees] = await Promise.all(["settings", "terms", "programs", "subjects", "scholarships", "fee_items"].map((c) => call(c)));
  Object.assign(REF, { settings, terms, programs, subjects, scholarships, fees, term: terms.find((t) => t.current) || null });
  $("termchip").hidden = !REF.term;
  if (REF.term) $("termchip").textContent = REF.term.name.replace("Semester", "Sem");
  const s = REF.settings;
  $("topschool").textContent = s.schoolName || "Sijil";
  $("topsub").innerHTML = `${esc(s.schoolNameEn || "")}${s.schoolNameAr ? ` · <span style="font-family:Amiri,serif">${esc(s.schoolNameAr)}</span>` : ""}`;
}
const progName = (id) => REF.programs.find((p) => p.id === id)?.name || "No program";

/* ================= student finder (name or school ID) ================= */
const ES = { hi: 0, list: [], recent: [], timer: 0 };
const norm = (t) => String(t).toLowerCase().normalize("NFD").replace(/[̀-ͯ]/g, "");
const hl = (text, q) => { let h = esc(text); for (const t of norm(q).trim().split(/\s+/).filter(Boolean).sort((a, b) => b.length - a.length)) { const i = norm(text).indexOf(t); if (i >= 0) { const raw = text.slice(i, i + t.length); h = h.replace(esc(raw), `<mark>${esc(raw)}</mark>`); } } return h; };
function statusTag(s) {
  if (s.status !== "active") return `<span class="tag">${esc(s.status[0].toUpperCase() + s.status.slice(1))}</span>`;
  return s.enrollment === "enrolled" ? '<span class="tag ok">Enrolled</span>' : s.enrollment === "draft" ? '<span class="tag blue">Draft</span>' : '<span class="tag warn">Not yet</span>';
}
async function drawFinder() {
  const inp = $("esq"), box = $("esres");
  if (!inp || !box) return;
  const q = inp.value;
  const list = q.trim() ? await call("find_students", { q }) : ES.recent;
  if ($("esq")?.value !== q) return;
  ES.list = list;
  ES.hi = Math.min(ES.hi, Math.max(0, list.length - 1));
  const row = (s, i) => `<button class="esr ${i === ES.hi ? "hi" : ""}" role="option" aria-selected="${i === ES.hi}" data-es="${s.id}"><div class="av">${ini(s)}</div><div><b>${hl(s.last + ", " + s.first, q)}</b><small>${hl(s.no, q)} · ${esc(s.program || "No program")}-${s.year}</small></div>${statusTag(s)}</button>`;
  box.innerHTML = list.length
    ? (q.trim() ? `<div class="esh">${list.length} match${list.length > 1 ? "es" : ""}</div>` : '<div class="esh">Recent students</div>') + list.map(row).join("")
    : q.trim() ? `<div class="empty" style="padding:22px">No student matches “${esc(q)}”.<div class="row" style="justify-content:center;margin-top:12px"><button class="btn sm" data-act="newstudent">+ Add new student</button></div></div>` : '<div class="empty" style="padding:18px">Type a name or school ID.</div>';
  box.hidden = false;
}
function pickStudent(id) {
  const s = ES.list.find((x) => x.id == id) || ES.recent.find((x) => x.id == id);
  if ($("esres")) $("esres").hidden = true;
  if ($("esq")) $("esq").value = "";
  if (s && s.status !== "active") return notify("err", `${fullName(s)} is ${s.status}`, "Set the student back to Active in Students before enrolling.");
  if (s) ES.recent = [s, ...ES.recent.filter((x) => x.id !== s.id)].slice(0, 4);
  EN.studentId = +id; EN.tab = "classes";
  if (location.hash !== "#enroll") location.hash = "enroll"; else render();
  if (s) notify(s.enrollment === "enrolled" ? "gold" : "info", s.enrollment === "enrolled" ? `${fullName(s)} is already enrolled` : `Now enrolling ${fullName(s)}`, s.enrollment === "enrolled" ? "Changes you make update the existing enrollment." : `${s.no} · ${s.program || "No program"}, Year ${s.year}`, 3200);
}

/* ================= views ================= */
const V = {};
const head = (t, p, right = "") => `<div class="head"><div><h1>${ORN}${t}</h1>${p ? `<p>${p}</p>` : ""}</div>${right}</div>`;
const sealImg = () => `<div class="seal"><img src="${logoUrl}" alt=""></div>`;
const needTerm = () => `<div class="card empty-state">${sealImg()}<h2>Set up the semester first</h2><p>Add a school year and semester, then programs, subjects and classes. Or load sample data to try Sijil out.</p><div class="row" style="justify-content:center"><a class="btn pri" href="#school" data-act="schooltab" data-tab="years">Add a school year</a><button class="btn line" data-act="sample">Load sample data</button></div></div>`;

V.dashboard = async () => {
  const d = await call("dashboard");
  const now = new Date();
  let hij = ""; try { hij = new Intl.DateTimeFormat("en-u-ca-islamic-umalqura", { day: "numeric", month: "long", year: "numeric" }).format(now).replace(" AH", "") + " AH"; } catch {}
  const greg = now.toLocaleDateString("en-PH", { weekday: "long", month: "long", day: "numeric", year: "numeric" });
  const hero = (h, btn = true) => `<section class="hero">${sealImg()}<div><div class="salam">Assalamu alaikum, ${esc(ME.fullName === "Administrator" ? "Admin" : ME.fullName.split(" ")[0])}</div><h1>${h}</h1><p>${esc(hij)}${hij ? " · " : ""}${esc(greg)}</p></div>${btn ? `<div class="row"><a class="btn gold" href="#enroll" data-act="newenr">${icon("enr")} New enrollment</a></div>` : ""}</section>`;
  if (!d.term) return hero("Welcome to Sijil", false) + needTerm();
  const max = Math.max(1, ...d.byProgram.map((b) => b.n));
  return hero(`${d.enrolled} student${d.enrolled === 1 ? "" : "s"} enrolled this semester`) + `
  <div class="kpis">
   <div class="card kpi"><div class="ic">${icon("stu")}</div><div class="n">${d.enrolled}</div><div class="l">Officially enrolled · ${esc(d.term)}</div></div>
   <div class="card kpi"><div class="ic">${icon("enr")}</div><div class="n">${d.drafts}</div><div class="l">Waiting for confirmation</div></div>
   <div class="card kpi money"><div class="ic">${icon("cash")}</div><div class="n">${pesoShort(d.today)}</div><div class="l">Collected today (${d.receipts} receipt${d.receipts === 1 ? "" : "s"})</div></div>
   <div class="card kpi money"><div class="ic">${icon("list")}</div><div class="n">${pesoShort(d.unpaid)}</div><div class="l">Unpaid balances</div></div>
  </div>
  <div class="g2">
   <div class="card"><h2>Enrolled by program</h2><p>${esc(d.term)}</p><div style="margin-top:14px">
    ${d.byProgram.map((b) => `<div class="bar"><span>${esc(b.name)}</span><span class="t"><i style="width:${(b.n / max) * 100}%"></i></span><b>${b.n}</b></div>`).join("") || '<p class="mute" style="padding:12px 0">No one is enrolled yet this semester.</p>'}</div></div>
   <div class="card"><h2>Classes almost full</h2><p>Open another section soon.</p><div class="list" style="margin-top:10px">
    ${d.full.map((s) => `<div class="row between" style="padding:14px 0"><div><b>${esc(s.subject)}</b> <span class="mute">${esc(s.code)}</span></div><span class="tag ${s.taken >= s.capacity ? "bad" : "warn"}">${s.taken >= s.capacity ? "Full" : s.taken + " of " + s.capacity}</span></div>`).join("") || '<p class="mute" style="padding:12px 0">No class is above 85% yet.</p>'}</div></div>
  </div>`;
};

/* ---------- students ---------- */
const SF = { q: "", p: "all", status: "active" };
V.students = async () => {
  const list = await call("students", { q: SF.q, programId: SF.p === "all" ? null : +SF.p, status: SF.status === "all" ? "" : SF.status });
  return head("Students", "Search, view and update student records.", `<div class="row"><button class="btn" data-act="exportstu">Export to Excel (CSV)</button><button class="btn pri" data-act="newstudent">+ Add student</button></div>`) + `
  <div class="card"><div class="row between" style="margin-bottom:18px"><div style="flex:1 1 280px;max-width:380px"><input id="sq" placeholder="Search name or student number" value="${esc(SF.q)}" autocomplete="off"></div>
   <div class="row"><div class="seg">${[["all", "All"]].concat(REF.programs.filter((p) => p.active).map((p) => [String(p.id), p.code])).map((p) => `<button data-sp="${p[0]}" class="${SF.p === p[0] ? "on" : ""}">${esc(p[1])}</button>`).join("")}</div>
   <select id="sstatus" style="width:auto">${[["active", "Active"], ["inactive", "Inactive"], ["graduated", "Graduated"], ["dropped", "Dropped"], ["all", "All statuses"]].map((o) => `<option value="${o[0]}" ${SF.status === o[0] ? "selected" : ""}>${o[1]}</option>`).join("")}</select></div></div>
  <div class="scroll"><table><tr><th>Student no.</th><th>Name</th><th>Program</th><th class="hide-sm">Year</th><th>This semester</th></tr>
  ${list.map((s) => `<tr class="click" data-stu="${s.id}"><td class="num" style="text-align:left">${esc(s.no)}</td><td><b>${esc(s.last)}, ${esc(s.first)}</b>${s.middle ? ` <span class="mute">${esc(s.middle[0])}.</span>` : ""}</td><td>${esc(s.program || "—")}</td><td class="hide-sm">${s.year}</td><td>${statusTag(s)}</td></tr>`).join("") || `<tr><td colspan="5" class="empty">${SF.q ? "No student matches that search." : "No students yet. Add the first one."}</td></tr>`}
  </table></div><p class="note" style="margin-top:14px">${list.length} student${list.length === 1 ? "" : "s"}</p></div>`;
};
async function showProfile(id) {
  const s = await call("student", { id });
  openM(`<div class="row between"><div class="stu"><div class="av">${ini(s)}</div><div><h2>${esc(s.first)} ${esc(s.middle ? s.middle[0] + ". " : "")}${esc(s.last)} ${esc(s.suffix)}</h2><div class="mute">${esc(s.no)}</div></div></div><button class="btn sm" data-act="close">Close</button></div>
  <div class="facts"><div><span>Program</span><b>${esc(s.programName || "—")}</b></div><div><span>Year level</span><b>${s.year}</b></div><div><span>Status</span><b>${esc(s.status)}</b></div><div><span>Overall GWA</span><b>${s.gwa ? s.gwa.toFixed(2) : "—"}</b></div>
   <div><span>Contact</span><b>${esc(s.contact || "—")}</b></div><div><span>Guardian</span><b>${esc(s.guardian || "—")}</b></div></div>
  ${s.history.length ? `<div><h3>Enrollment history</h3><div class="list" style="margin-top:6px">${s.history.map((h) => `<div class="row between" style="padding:10px 0"><span>${semLabel(h.semester)} · SY ${esc(h.schoolYear)}</span><span class="row"><span class="mute small">${h.subjects} subjects</span><span class="tag ${h.status === "enrolled" ? "ok" : h.status === "draft" ? "blue" : ""}">${esc(h.status)}</span></span></div>`).join("")}</div></div>` : ""}
  <div class="row"><button class="btn pri" data-act="enrollstu" data-id="${s.id}">Enroll</button><button class="btn line" data-act="gradesof" data-no="${esc(s.no)}">View grades</button><button class="btn" data-act="editstudent" data-id="${s.id}">Edit</button><button class="btn" data-act="delstudent" data-id="${s.id}" style="color:var(--red)">Delete</button></div>`, true);
}
async function studentForm(id) {
  const s = id ? await call("student", { id }) : { no: "", last: "", first: "", middle: "", suffix: "", sex: "", birthdate: "", programId: REF.programs[0]?.id ?? null, year: 1, status: "active", contact: "", email: "", address: "", guardian: "", guardianContact: "", notes: "" };
  const next = id ? "" : await call("next_student_no");
  const opt = (list, v) => list.map((o) => `<option value="${esc(o[0])}" ${String(o[0]) === String(v ?? "") ? "selected" : ""}>${esc(o[1])}</option>`).join("");
  openM(`<div class="row between"><h2>${id ? "Edit student" : "Add a student"}</h2><button class="btn sm" data-act="close">Close</button></div>
  <div class="form">
   <label>Student no.<input id="f_no" value="${esc(s.no)}" placeholder="${esc(next)} (automatic)"></label>
   <label>Last name *<input id="f_last" value="${esc(s.last)}"></label><label>First name *<input id="f_first" value="${esc(s.first)}"></label>
   <label>Middle name<input id="f_middle" value="${esc(s.middle)}"></label><label>Suffix<input id="f_suffix" value="${esc(s.suffix)}" placeholder="Jr., III"></label>
   <label>Sex<select id="f_sex">${opt([["", "—"], ["Male", "Male"], ["Female", "Female"]], s.sex)}</select></label>
   <label>Birthdate<input id="f_birth" type="date" value="${esc(s.birthdate || "")}"></label>
   <label>Program<select id="f_prog">${opt([["", "No program"]].concat(REF.programs.filter((p) => p.active || p.id === s.programId).map((p) => [p.id, p.code + " · " + p.name])), s.programId)}</select></label>
   <label>Year level<select id="f_year">${opt([1, 2, 3, 4, 5].map((y) => [y, y + (y === 1 ? "st" : y === 2 ? "nd" : y === 3 ? "rd" : "th") + " year"]), s.year)}</select></label>
   <label>Status<select id="f_status">${opt([["active", "Active"], ["inactive", "Inactive"], ["graduated", "Graduated"], ["dropped", "Dropped"]], s.status)}</select></label>
   <label>Contact no.<input id="f_contact" value="${esc(s.contact)}" inputmode="tel"></label><label>Email<input id="f_email" type="email" value="${esc(s.email)}"></label>
  </div>
  <label>Address<input id="f_address" value="${esc(s.address)}"></label>
  <div class="form"><label>Guardian<input id="f_guardian" value="${esc(s.guardian)}"></label><label>Guardian contact<input id="f_gcontact" value="${esc(s.guardianContact)}"></label></div>
  <label>Notes<textarea id="f_notes" style="min-height:70px">${esc(s.notes)}</textarea></label>
  <div class="row"><button class="btn pri" data-act="savestudent" data-id="${id || ""}">${id ? "Save changes" : "Add student"}</button><button class="btn" data-act="close">Cancel</button></div>`);
}

/* ---------- enrollment ---------- */
const EN = { studentId: null, tab: "classes", all: false };
V.enroll = async () => {
  if (!REF.term) return head("Enrollment", "") + needTerm();
  const finder = `<div class="combo" role="combobox"><svg class="si" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round">${I.search}</svg><input id="esq" placeholder="Search student name or school ID" autocomplete="off" aria-label="Search student name or school ID"><kbd class="hide-sm">/</kbd><div class="esres" id="esres" role="listbox" hidden></div></div>`;
  if (!EN.studentId) return head("Enrollment", esc(REF.term.name), finder) + `<div class="card empty-state">${sealImg()}<h2>Who are you enrolling?</h2><p>Search by name or school ID above, or press <b>/</b> to start typing.${REF.term.open ? "" : " Enrollment for this semester is closed; open it in School setup → School years."}</p><div class="row" style="justify-content:center"><button class="btn line" data-act="newstudent">+ Add a new student</button></div></div>`;
  const [d, offers] = await Promise.all([call("enrollment", { studentId: EN.studentId }), call("offerings", { studentId: EN.studentId })]);
  const s = d.student, a = d.assessment, e = d.enrollment, items = d.items;
  const RANK = { ok: 0, pre: 1, bad: 2, hide: 3 };
  const shown = offers.filter((o) => EN.all || o.status !== "hide").sort((x, y) => RANK[x.status] - RANK[y.status]);
  const blocks = [...new Set(offers.map((o) => o.code))].sort();
  const max = e?.maxUnits ?? +REF.settings.maxUnits;
  const u = a?.units ?? 0;
  const status = !e ? "" : e.status === "enrolled" ? '<span class="tag ok">Officially enrolled</span>' : e.status === "draft" ? '<span class="tag blue">Draft, not yet confirmed</span>' : '<span class="tag">Cancelled</span>';
  return head("Enrollment", esc(d.term), finder) + `
  <div class="g2">
   <div class="card">
    <div class="row between" style="margin-bottom:22px"><div class="stu"><div class="av">${ini(s)}</div><div><h2>${esc(s.first)} ${esc(s.last)}</h2><div class="mute">${esc(s.no)} · ${esc(s.programName || "No program")} · Year ${s.year}</div></div></div>${status}</div>
    <div class="row between"><div class="seg"><button data-tab="classes" class="${EN.tab === "classes" ? "on" : ""}">Available classes</button><button data-tab="week" class="${EN.tab === "week" ? "on" : ""}">Weekly schedule</button></div>
     ${EN.tab === "classes" && blocks.length ? `<button class="btn sm line" data-act="block">Add a block section</button>` : ""}</div>
    ${EN.tab === "classes" ? `<div class="list" style="margin-top:10px">${shown.map((x) => `<div class="offer"><div><div class="t"><span>${esc(x.subject)}</span>${esc(x.title)}</div><div class="s">${sched(x.times)}${rooms(x.times) ? " · " + esc(rooms(x.times)) : ""} · ${esc(x.code)} · ${x.taken}/${x.capacity} seats</div>${x.why ? `<div class="why ${x.status === "pre" ? "w" : ""}">${esc(x.why)}</div>` : ""}</div>
      <div>${x.status === "ok" ? `<button class="btn sm pri" data-add="${x.id}">Add</button>` : x.status === "pre" ? `<button class="btn sm line" data-over="${x.id}" data-label="${esc(x.subject)}" data-why="${esc(x.why)}">Override</button>` : ""}</div></div>`).join("") || `<p class="empty">${offers.length ? "No more classes fit this load." : "No classes are offered this semester yet. Add them in Classes."}</p>`}</div>
     <label class="check" style="margin-top:12px"><input type="checkbox" id="showall" ${EN.all ? "checked" : ""}> Show subjects already passed or taken</label>`
    : `<div style="margin-top:18px">${timetable(items)}</div><p class="note" style="margin-top:12px">The striped band is Jumu'ah prayer, ${span(REF.settings.jumuahStart, REF.settings.jumuahEnd)}. No classes can be scheduled there.</p>`}
   </div>
   <div class="card sticky"><h2>Load &amp; assessment</h2>
    <div class="row between" style="margin-top:16px"><b>${units(u)} of ${units(max)} units</b><span class="mute">${items.length} subject${items.length === 1 ? "" : "s"}</span></div>
    <div class="meter ${u > max ? "over" : u >= max - 3 ? "full" : ""}"><i style="width:${Math.min(100, (u / max) * 100)}%"></i></div>
    <div class="list" style="margin-top:14px">${items.map((x) => `<div class="pick"><div><b>${esc(x.subject)}</b> <span class="mute">${esc(x.title)}</span></div><span class="mute">${units(x.units)} u</span><button class="x" data-drop="${x.id}" data-label="${esc(x.subject)}" aria-label="Remove ${esc(x.subject)}">×</button></div>`).join("") || '<p class="mute" style="padding:12px 0">No subjects yet. Add classes from the list.</p>'}</div>
    ${REF.scholarships.length ? `<label style="margin-top:16px">Scholarship<select id="sch"><option value="">None</option>${REF.scholarships.filter((x) => x.active || x.name === a?.scholarship).map((x) => `<option value="${x.id}" ${a?.scholarship === x.name ? "selected" : ""}>${esc(x.name)} · ${x.pct}%</option>`).join("")}</select></label>` : ""}
    ${a ? `<div class="total"><span>Total due</span><b>${peso(a.total)}</b></div>
    <details><summary>See breakdown</summary><table class="ass"><tr><td>Tuition (${units(a.units)} u × ${peso(a.rate)})</td><td class="num">${peso(a.tuition)}</td></tr>${a.lab ? `<tr><td>Laboratory fees</td><td class="num">${peso(a.lab)}</td></tr>` : ""}${a.fees.map((f) => `<tr><td>${esc(f.name)}</td><td class="num">${peso(f.amount)}</td></tr>`).join("")}${a.discount ? `<tr><td style="color:var(--good)">${esc(a.scholarship)} (${a.pct}%)</td><td class="num" style="color:var(--good)">−${peso(a.discount)}</td></tr>` : ""}${a.paid ? `<tr><td>Paid so far</td><td class="num">${peso(a.paid)}</td></tr><tr><td><b>Balance</b></td><td class="num"><b>${peso(a.balance)}</b></td></tr>` : ""}</table></details>` : ""}
    <div class="row" style="margin-top:20px"><button class="btn pri" data-act="confirm" ${items.length ? "" : "disabled"}>${e?.status === "enrolled" ? "Update enrollment" : "Confirm enrollment"}</button><button class="btn line" data-act="cor" ${items.length ? "" : "disabled"}>${icon("print")} COR</button>${e && e.status !== "cancelled" ? `<button class="btn" data-act="cancelenr" style="color:var(--red)">Cancel</button>` : ""}</div>
   </div>
  </div>`;
};
function timetable(secs) {
  const days = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat"], H0 = 7, H = 12, row = 40, pos = (t) => ((mins(t) - H0 * 60) / 60) * row;
  const js = REF.settings.jumuahStart, je = REF.settings.jumuahEnd;
  return `<div class="scroll"><div class="tt" style="min-width:520px"><div class="dh"></div>${days.map((d) => `<div class="dh">${d}</div>`).join("")}
   <div>${Array.from({ length: H }, (_, i) => `<div class="hr">${(H0 + i) % 12 || 12}${H0 + i < 12 ? "am" : "pm"}</div>`).join("")}</div>
   ${days.map((d) => `<div class="col" style="height:${row * H}px">${Array.from({ length: H }, (_, i) => `<i style="top:${i * row}px"></i>`).join("")}
     ${d === "Fri" && js && je ? `<div class="jum" style="top:${pos(js)}px;height:${pos(je) - pos(js)}px">Jumu'ah</div>` : ""}
     ${secs.flatMap((s) => (s.times || []).filter((x) => x.day === d).map((x) => `<div class="blk" style="top:${Math.max(0, pos(x.start))}px;height:${pos(x.end) - pos(x.start) - 3}px"><b>${esc(s.subject)}</b>${esc(x.room)}</div>`)).join("")}</div>`).join("")}</div></div>`;
}
async function corHtml(done) {
  const d = await call("enrollment", { studentId: EN.studentId });
  const s = d.student, a = d.assessment, st = REF.settings;
  return `<div class="cor"><div class="corh"><img src="${logoUrl}" alt=""><div><b style="font:600 20px 'Reem Kufi',sans-serif">${esc(st.schoolName)}</b><div><span style="font-family:Amiri,serif;color:#8f7414;font-size:17px">${esc(st.schoolNameAr || "")}</span> <span class="mute">${st.schoolNameEn ? "· " + esc(st.schoolNameEn) : ""}</span></div><div class="mute">Office of the Registrar · Certificate of Registration · ${esc(d.term)}</div></div></div>
   <div class="facts"><div><span>Student</span><b>${esc(s.last)}, ${esc(s.first)} ${esc(s.middle)}</b></div><div><span>Student no.</span><b>${esc(s.no)}</b></div><div><span>Program / year</span><b>${esc(s.program || "—")} – ${s.year}</b></div><div><span>Status</span><b>${d.enrollment?.status === "enrolled" || done ? "Officially enrolled" : "Not yet confirmed"}</b></div></div>
   <table><tr><th>Subject</th><th class="num">Units</th><th>Schedule</th><th>Room</th><th>Instructor</th></tr>${d.items.map((x) => `<tr><td><b>${esc(x.subject)}</b> ${esc(x.title)}</td><td class="num">${units(x.units)}</td><td style="white-space:nowrap">${sched(x.times)}</td><td>${esc(rooms(x.times))}</td><td>${esc(x.instructor)}</td></tr>`).join("")}<tr><td><b>Total</b></td><td class="num"><b>${units(a.units)}</b></td><td></td><td></td><td></td></tr></table>
   <div class="row between" style="align-items:flex-end"><table class="ass" style="max-width:340px"><tr><td>Tuition</td><td class="num">${peso(a.tuition)}</td></tr>${a.lab ? `<tr><td>Laboratory</td><td class="num">${peso(a.lab)}</td></tr>` : ""}<tr><td>Miscellaneous</td><td class="num">${peso(a.misc)}</td></tr>${a.discount ? `<tr><td>${esc(a.scholarship)}</td><td class="num">−${peso(a.discount)}</td></tr>` : ""}<tr><td><b>Total due</b></td><td class="num"><b>${peso(a.total)}</b></td></tr>${a.paid ? `<tr><td>Paid</td><td class="num">${peso(a.paid)}</td></tr><tr><td><b>Balance</b></td><td class="num"><b>${peso(a.balance)}</b></td></tr>` : ""}</table>
   <div style="text-align:center;min-width:220px"><div style="border-top:1px solid #0e1a2b;padding-top:6px;font-weight:600">${esc(st.registrarName || "College Registrar")}</div><div class="mute">College Registrar</div></div></div></div>`;
}
async function showCor(done) {
  const body = await corHtml(done);
  openM(`<div class="row between"><h2>${done ? "Enrolled. " : ""}Certificate of Registration</h2><div class="row"><button class="btn sm" data-act="close">Close</button><button class="btn sm gold" data-act="printcor">${icon("print")} Print</button></div></div>${body}`);
}
function printHtml(html) { $("printarea").innerHTML = html; setTimeout(() => window.print(), 50); }

/* ---------- classes ---------- */
const CL = { termId: null };
V.classes = async () => {
  if (!REF.term) return head("Classes", "") + needTerm();
  const termId = CL.termId || REF.term.id;
  const list = await call("sections", { termId });
  return head("Classes", "Class offerings, with schedules, rooms and seats. Rooms and instructors are checked for double-booking.", `<div class="row"><select id="clterm" style="width:auto">${REF.terms.map((t) => `<option value="${t.id}" ${t.id === termId ? "selected" : ""}>${esc(t.name)}${t.current ? " (current)" : ""}</option>`).join("")}</select><button class="btn pri" data-act="newclass">+ New class</button></div>`) + `
  <div class="card"><div class="scroll"><table><tr><th>Subject</th><th>Section</th><th>Schedule</th><th class="hide-sm">Instructor</th><th>Seats</th><th></th></tr>
  ${list.map((s) => `<tr><td><b>${esc(s.subject)}</b><div class="small mute">${esc(s.title)}</div></td><td>${esc(s.code)}</td><td><div style="white-space:nowrap">${sched(s.times)}</div><div class="small mute">${esc(rooms(s.times))}</div></td><td class="hide-sm">${esc(s.instructor || "—")}</td>
   <td style="min-width:120px"><div class="small">${s.taken} of ${s.capacity}</div><div class="meter ${s.taken >= s.capacity ? "over" : s.taken / s.capacity > 0.85 ? "full" : ""}" style="margin-top:6px;height:8px"><i style="width:${Math.min(100, (s.taken / s.capacity) * 100)}%"></i></div></td>
   <td style="text-align:right;white-space:nowrap"><button class="btn sm" data-act="editclass" data-id="${s.id}">Edit</button></td></tr>`).join("") || `<tr><td colspan="6" class="empty">No classes yet for this semester. Add the first one.</td></tr>`}
  </table></div></div>`;
};
let CLASSES_CACHE = [];
async function classForm(id) {
  const termId = CL.termId || REF.term.id;
  CLASSES_CACHE = await call("sections", { termId });
  const x = id ? CLASSES_CACHE.find((s) => s.id == id) : { subjectId: REF.subjects.find((s) => s.active)?.id, code: "", instructor: "", capacity: 40, times: [{ day: "Mon", start: "08:00", end: "09:30", room: "" }] };
  if (!REF.subjects.length) return notify("err", "Add subjects first", "Go to School setup → Subjects.");
  const trow = (t, i) => `<div class="trow" data-trow="${i}"><label>Day<select class="t_day">${DAYS.map((d) => `<option ${d === t.day ? "selected" : ""}>${d}</option>`).join("")}</select></label><label>Starts<input type="time" class="t_start" value="${t.start}"></label><label>Ends<input type="time" class="t_end" value="${t.end}"></label><label>Room<input class="t_room" value="${esc(t.room)}" placeholder="e.g. R-201"></label><button class="iconbtn" data-act="deltrow" aria-label="Remove this time">×</button></div>`;
  openM(`<div class="row between"><h2>${id ? `Edit ${esc(x.subject)} ${esc(x.code)}` : "New class"}</h2><button class="btn sm" data-act="close">Close</button></div>
  <div class="form"><label>Subject<select id="c_sub">${REF.subjects.filter((s) => s.active || s.id === x.subjectId).map((s) => `<option value="${s.id}" ${s.id === x.subjectId ? "selected" : ""}>${esc(s.code)} · ${esc(s.title)}</option>`).join("")}</select></label>
   <label>Section / block<input id="c_code" value="${esc(x.code)}" placeholder="e.g. ABIS-2A"></label><label>Instructor<input id="c_ins" value="${esc(x.instructor)}"></label><label>Seats<input id="c_cap" type="number" min="1" value="${x.capacity}"></label></div>
  <div><div class="row between"><h3>Days and times</h3><button class="btn sm" data-act="addtrow">+ Add a day</button></div><p class="note" style="margin-top:4px">Friday ${span(REF.settings.jumuahStart, REF.settings.jumuahEnd)} is kept free for Jumu'ah.</p><div id="trows" style="display:grid;gap:12px;margin-top:12px">${x.times.map(trow).join("")}</div></div>
  <div class="row"><button class="btn pri" data-act="saveclass" data-id="${id || ""}">${id ? "Save changes" : "Add class"}</button>${id ? `<button class="btn" data-act="delclass" data-id="${id}" style="color:var(--red)">Delete class</button>` : ""}<button class="btn" data-act="close">Cancel</button></div>`);
  window.__trow = trow;
}

/* ---------- cashier ---------- */
const CA = { q: "", sel: null };
V.cashier = async () => {
  if (!REF.term) return head("Cashier", "") + needTerm();
  const [list, today] = await Promise.all([call("accounts", { q: CA.q }), call("payments_today")]);
  if (!list.some((x) => x.id === CA.sel)) CA.sel = list[0]?.id ?? null;
  const e = list.find((x) => x.id === CA.sel);
  const a = e?.assessment;
  return head("Cashier", `${today.length} receipt${today.length === 1 ? "" : "s"} today · ${peso(today.reduce((s, p) => s + p.amount, 0))} collected · ${esc(REF.term.name)}`) + `
  <div class="g2" style="grid-template-columns:minmax(0,1fr) minmax(0,1.05fr)">
   <div class="card"><input id="caq" placeholder="Search name or student number" value="${esc(CA.q)}" autocomplete="off" style="margin-bottom:16px"><div class="scroll"><table><tr><th>Student</th><th class="num">Balance</th></tr>
   ${list.map((x) => `<tr class="click" data-ca="${x.id}" ${x.id === CA.sel ? 'style="background:var(--goldbg)"' : ""}><td><b>${esc(x.last)}, ${esc(x.first)}</b><div class="small mute">${esc(x.no)}${x.status === "draft" ? " · draft" : ""}</div></td><td class="num">${x.assessment.balance > 0.004 ? `<b style="color:var(--gold-d)">${peso(x.assessment.balance)}</b>` : '<span class="tag ok">Paid</span>'}</td></tr>`).join("") || `<tr><td colspan="2" class="empty">${CA.q ? "No match." : "No one has an enrollment this semester yet."}</td></tr>`}
   </table></div></div>
   ${e ? `<div class="card sticky"><div class="stu"><div class="av">${ini(e)}</div><div><h2>${esc(e.first)} ${esc(e.last)}</h2><div class="mute">${esc(e.no)} · ${esc(e.program || "")}-${e.year}</div></div></div>
    <div class="stats" style="grid-template-columns:repeat(3,minmax(0,1fr));margin:22px 0"><div class="stat"><span>Assessed</span><b style="font-size:20px">${peso(a.total)}</b></div><div class="stat"><span>Paid</span><b style="font-size:20px;color:var(--good)">${peso(a.paid)}</b></div><div class="stat gold"><span>Balance</span><b style="font-size:20px">${peso(a.balance)}</b></div></div>
    ${a.balance > 0.004 ? `<div class="form"><label>Amount (₱)<input id="amt" inputmode="decimal" placeholder="${a.balance.toFixed(2)}"></label><label>Method<select id="mth"><option>Cash</option><option>GCash</option><option>Bank deposit</option><option>Check</option></select></label><label>OR number<input id="orn" placeholder="e.g. 104126"></label><label>Reference (optional)<input id="pref"></label></div>
    <div class="row" style="margin-top:18px"><button class="btn pri" data-act="pay" data-id="${e.id}">Record payment</button><button class="btn" data-act="payfull" data-bal="${a.balance.toFixed(2)}">Fill full balance</button></div>` : '<p><span class="tag ok">Fully paid</span></p>'}
    ${e.payments.length ? `<div class="sec"><h3>Payments</h3><div class="list" style="margin-top:8px">${e.payments.map((p) => `<div class="row between" style="padding:12px 0;${p.voided ? "opacity:.55;text-decoration:line-through" : ""}"><span>${esc(p.paidAt.slice(0, 10))} · ${esc(p.or)} · ${esc(p.method)}</span><span class="row"><b class="num">${peso(p.amount)}</b>${p.voided ? '<span class="tag">Void</span>' : `<button class="btn sm" data-act="voidpay" data-id="${p.id}" data-or="${esc(p.or)}">Void</button>`}</span></div>`).join("")}</div></div>` : ""}
   </div>` : `<div class="card empty-state"><p>Choose a student on the left to record a payment.</p></div>`}
  </div>`;
};

/* ---------- grades ---------- */
const G = { tab: "search", q: "", sy: "", sem: "", prog: "", sub: "", res: "", view: "grades", limit: 30, sec: null };
V.grades = async () => {
  const tabs = `<div class="seg"><button data-gtab="search" class="${G.tab === "search" ? "on" : ""}">Search grades</button><button data-gtab="encode" class="${G.tab === "encode" ? "on" : ""}">Encode grades</button></div>`;
  return head("Grades", "Search grades across any school year or semester, or encode grades for a class.", tabs) + (G.tab === "search" ? await gSearch() : await gEncode());
};
const gArgs = () => ({ q: G.q, schoolYear: G.sy, semester: G.sem, programId: G.prog ? +G.prog : null, subjectId: G.sub ? +G.sub : null, result: G.res });
async function gSearch() {
  const r = await call("grade_search", gArgs());
  const rs = r.rows;
  const sel = (id, label, v, opts) => `<label>${label}<select id="${id}">${opts.map((o) => `<option value="${esc(o[0])}" ${String(o[0]) === String(v) ? "selected" : ""}>${esc(o[1])}</option>`).join("")}</select></label>`;
  const scope = `${G.sy ? "SY " + G.sy : "All school years"}${G.sem ? " · " + (G.sem === "Summer" ? "Summer" : G.sem + " Semester") : ""}`;
  let body;
  if (G.view === "gwa") {
    const by = new Map();
    rs.forEach((x) => { if (!by.has(x.studentId)) by.set(x.studentId, []); by.get(x.studentId).push(x); });
    const rows = [...by.values()].map((l) => { const n = l.filter((x) => isNum(x.grade)); const u = n.reduce((s, x) => s + x.units, 0); return { s: l[0], u, g: u ? n.reduce((s, x) => s + +x.grade * x.units, 0) / u : null, bad: l.some((x) => x.grade === "5.00" || x.grade === "INC") }; }).filter((x) => x.g).sort((a, b) => a.g - b.g);
    body = `<table><tr><th>Rank</th><th>Student</th><th class="hide-sm">Program</th><th class="num">Units</th><th class="num">GWA</th><th></th></tr>${rows.map((x, i) => `<tr class="click" data-gq="${esc(x.s.no)}"><td class="mute">${i + 1}</td><td><b>${esc(x.s.last)}, ${esc(x.s.first)}</b><div class="small mute">${esc(x.s.no)}</div></td><td class="hide-sm">${esc(x.s.program || "")}-${x.s.year}</td><td class="num">${units(x.u)}</td><td class="num"><b>${x.g.toFixed(2)}</b></td><td>${x.g <= 1.75 && !x.bad ? `<span class="tag warn">Dean's list</span>` : ""}</td></tr>`).join("") || '<tr><td colspan="6" class="empty">No grades match these filters.</td></tr>'}</table>`;
  } else {
    body = `<table><tr><th>Student</th><th class="hide-sm">Term</th><th>Subject</th><th class="num">Grade</th><th class="hide-sm">Remarks</th></tr>${rs.slice(0, G.limit).map((x) => { const m = remark(x.grade); return `<tr><td><b>${esc(x.last)}, ${esc(x.first)}</b><div class="small mute">${esc(x.no)}</div></td><td class="small hide-sm">${semLabel(x.semester)}<div class="mute">${esc(x.schoolYear)}</div></td><td><b>${esc(x.subject)}</b><div class="small mute">${esc(x.title)}</div><div class="small mute show-sm">${semLabel(x.semester)} ${esc(x.schoolYear)}</div></td><td class="num"><b>${esc(x.grade || "—")}</b></td><td class="hide-sm">${m[1] ? `<span class="tag ${m[0]}">${m[1]}</span>` : ""}</td></tr>`; }).join("") || '<tr><td colspan="5" class="empty">No grades match these filters.</td></tr>'}</table>
     ${rs.length > G.limit ? `<div class="row" style="justify-content:center;margin-top:18px"><button class="btn" data-act="more">Show more (${rs.length - G.limit} left)</button></div>` : ""}`;
  }
  return `<div class="card"><div class="filters">
    <label>Student<input id="gq" placeholder="Name or student number" value="${esc(G.q)}" autocomplete="off"></label>
    ${sel("gsy", "School year", G.sy, [["", "All years"]].concat(r.years.map((y) => [y, y])))}
    ${sel("gsem", "Semester", G.sem, [["", "All semesters"], ["1st", "1st Semester"], ["2nd", "2nd Semester"], ["Summer", "Summer"]])}
    ${sel("gprog", "Program", G.prog, [["", "All programs"]].concat(REF.programs.map((p) => [p.id, p.code])))}
    ${sel("gsub", "Subject", G.sub, [["", "All subjects"]].concat(REF.subjects.map((s) => [s.id, s.code])))}
    ${sel("gres", "Result", G.res, [["", "Any result"], ["pass", "Passed"], ["fail", "Failed (5.00)"], ["inc", "Incomplete"], ["drp", "Dropped"], ["none", "Not yet encoded"]])}
   </div><div class="row between" style="margin-top:18px"><span class="mute">Showing: <b style="color:var(--ink)">${esc(scope)}</b></span><button class="btn sm" data-act="greset">Clear filters</button></div></div>
  <div class="stats"><div class="stat"><span>Grade records</span><b>${rs.length.toLocaleString()}</b></div><div class="stat gold"><span>Average (GWA)</span><b>${r.gwa ? r.gwa.toFixed(2) : "—"}</b></div><div class="stat"><span>Passed</span><b>${r.numeric ? Math.round((r.passed / r.numeric) * 100) + "%" : "—"}</b></div><div class="stat"><span>Failed or INC</span><b>${r.failInc}</b></div></div>
  <div class="card"><div class="row between" style="margin-bottom:16px"><div class="seg"><button data-gview="grades" class="${G.view === "grades" ? "on" : ""}">Every grade</button><button data-gview="gwa" class="${G.view === "gwa" ? "on" : ""}">GWA per student</button></div><button class="btn sm line" data-act="exportgrades">Export to Excel (CSV)</button></div><div class="scroll">${body}</div></div>`;
}
let ROSTER = null;
async function gEncode() {
  if (!REF.term) return needTerm();
  const secs = await call("sections", { termId: REF.term.id });
  if (!secs.length) return `<div class="card empty-state"><p>No classes this semester yet.</p><a class="btn pri" href="#classes">Go to Classes</a></div>`;
  if (!secs.some((s) => s.id === G.sec)) G.sec = secs[0].id;
  ROSTER = await call("roster", { sectionId: G.sec });
  const x = ROSTER.section, list = ROSTER.students, done = list.filter((r) => r.grade).length;
  return `<div class="card"><div class="row between"><div><h2>${esc(x.subject)} · ${esc(x.title)}</h2><p class="mute" style="margin-top:6px">${esc(x.code)}${x.instructor ? " · " + esc(x.instructor) : ""} · ${done} of ${list.length} encoded</p></div><div style="width:min(320px,100%)"><select id="gsec" aria-label="Class">${secs.map((s) => `<option value="${s.id}" ${s.id === G.sec ? "selected" : ""}>${esc(s.subject)} · ${esc(s.code)} (${s.taken})</option>`).join("")}</select></div></div>
  <div class="scroll" style="margin-top:20px"><table><tr><th>#</th><th>Student</th><th>Final grade</th><th class="hide-sm">Remarks</th></tr>
  ${list.map((r, i) => { const m = remark(r.grade); return `<tr><td class="mute">${i + 1}</td><td><b>${esc(r.last)}, ${esc(r.first)}</b><div class="small mute">${esc(r.no)}${r.status === "draft" ? " · not yet confirmed" : ""}</div></td><td style="width:150px"><select data-g="${r.id}" aria-label="Grade for ${esc(r.first)}">${["", ...GRADES].map((g) => `<option ${g === (r.grade || "") ? "selected" : ""} value="${g}">${g || "—"}</option>`).join("")}</select></td><td class="hide-sm" data-rm="${r.id}">${m[1] ? `<span class="tag ${m[0]}">${m[1]}</span>` : ""}</td></tr>`; }).join("") || '<tr><td colspan="4" class="empty">No students in this class yet.</td></tr>'}
  </table></div>${list.length ? `<div class="row" style="margin-top:20px"><button class="btn pri" data-act="savegr">Save grades</button><span class="note">1.00 is highest, 3.00 lowest passing, 5.00 failed.</span></div>` : ""}</div>`;
}

/* ---------- school setup ---------- */
const SC = { tab: "general" };
const SCTABS = [["general", "General"], ["years", "School years"], ["programs", "Programs"], ["subjects", "Subjects"], ["fees", "Fees & scholarships"], ["account", "Admin account"], ["backups", "Backups"]];
V.school = async () => {
  const t = SC.tab;
  let body = "";
  const s = REF.settings;
  if (t === "general") body = `<div class="card"><div class="form"><label>School name<input id="s_name" value="${esc(s.schoolName)}"></label><label>English name<input id="s_en" value="${esc(s.schoolNameEn)}"></label><label>Arabic name<input id="s_ar" value="${esc(s.schoolNameAr)}" dir="rtl" style="font-family:Amiri,serif;font-size:18px"></label><label>Address<input id="s_addr" value="${esc(s.schoolAddress)}"></label><label>Registrar (printed on the COR)<input id="s_reg" value="${esc(s.registrarName)}"></label></div>
    <div class="sec"><h2>Tuition and load</h2><div class="form" style="margin-top:16px"><label>Tuition per unit (₱)<input id="s_rate" inputmode="decimal" value="${esc(s.tuitionPerUnit)}"></label><label>Max units per semester<input id="s_max" inputmode="decimal" value="${esc(s.maxUnits)}"></label></div><p class="note" style="margin-top:8px">New rates apply to enrollments started after you save.</p></div>
    <div class="sec"><h2>Jumu'ah prayer block</h2><p class="mute" style="margin-top:6px">No Friday classes can be scheduled in this window.</p><div class="form" style="margin-top:16px"><label>Starts<input type="time" id="s_js" value="${esc(s.jumuahStart)}"></label><label>Ends<input type="time" id="s_je" value="${esc(s.jumuahEnd)}"></label></div></div>
    <div class="row" style="margin-top:24px"><button class="btn pri" data-act="savesettings">Save changes</button></div></div>`;
  if (t === "years") body = `<div class="card"><div class="row between"><h2>School years and semesters</h2><button class="btn pri" data-act="newterm">+ Add semester</button></div><div class="scroll" style="margin-top:16px"><table><tr><th>Semester</th><th>Enrollment</th><th class="num">Enrolled</th><th></th></tr>
    ${REF.terms.map((x) => `<tr><td><b>${esc(x.name)}</b>${x.current ? ' <span class="tag warn">Current</span>' : ""}</td><td>${x.open ? '<span class="tag ok">Open</span>' : '<span class="tag">Closed</span>'}</td><td class="num">${x.enrolled}</td><td style="text-align:right;white-space:nowrap">${x.current ? "" : `<button class="btn sm line" data-act="curterm" data-id="${x.id}">Make current</button> `}<button class="btn sm" data-act="editterm" data-id="${x.id}">Edit</button></td></tr>`).join("") || '<tr><td colspan="4" class="empty">No semesters yet. Add the current one to start enrolling.</td></tr>'}</table></div></div>`;
  if (t === "programs") body = `<div class="card"><div class="row between"><h2>Programs</h2><button class="btn pri" data-act="newprog">+ Add program</button></div><div class="scroll" style="margin-top:16px"><table><tr><th>Code</th><th>Name</th><th class="num">Students</th><th>Status</th><th></th></tr>
    ${REF.programs.map((p) => `<tr><td><b>${esc(p.code)}</b></td><td>${esc(p.name)}</td><td class="num">${p.students}</td><td>${p.active ? '<span class="tag ok">Active</span>' : '<span class="tag">Inactive</span>'}</td><td style="text-align:right"><button class="btn sm" data-act="editprog" data-id="${p.id}">Edit</button></td></tr>`).join("") || '<tr><td colspan="5" class="empty">No programs yet.</td></tr>'}</table></div></div>`;
  if (t === "subjects") body = `<div class="card"><div class="row between"><h2>Subjects</h2><button class="btn pri" data-act="newsub">+ Add subject</button></div><div class="scroll" style="margin-top:16px"><table><tr><th>Code</th><th>Title</th><th class="num">Units</th><th class="hide-sm">Prerequisites</th><th></th></tr>
    ${REF.subjects.map((x) => `<tr style="${x.active ? "" : "opacity:.55"}"><td><b>${esc(x.code)}</b></td><td>${esc(x.title)}${x.labFee ? ` <span class="tag blue">Lab ${peso(x.labFee)}</span>` : ""}</td><td class="num">${units(x.units)}</td><td class="hide-sm">${x.prereqs.map(esc).join(", ") || '<span class="mute">None</span>'}</td><td style="text-align:right"><button class="btn sm" data-act="editsub" data-id="${x.id}">Edit</button></td></tr>`).join("") || '<tr><td colspan="5" class="empty">No subjects yet.</td></tr>'}</table></div></div>`;
  if (t === "fees") body = `<div class="g2" style="grid-template-columns:minmax(0,1fr) minmax(0,1fr)"><div class="card"><div class="row between"><h2>Miscellaneous fees</h2><button class="btn sm pri" data-act="newfee">+ Add</button></div><p>Charged once per enrollment, on top of tuition.</p><div class="list" style="margin-top:10px">${REF.fees.map((f) => `<div class="row between" style="padding:11px 0;${f.active ? "" : "opacity:.55"}"><span>${esc(f.name)}</span><span class="row"><span class="num">${peso(f.amount)}</span><button class="btn sm" data-act="editfee" data-id="${f.id}">Edit</button></span></div>`).join("") || '<p class="mute" style="padding:12px 0">No fees yet.</p>'}<div class="row between" style="padding:12px 0"><b>Total per student</b><b class="num" style="color:var(--gold-d)">${peso(REF.fees.filter((f) => f.active).reduce((a, f) => a + f.amount, 0))}</b></div></div></div>
    <div class="card"><div class="row between"><h2>Scholarships</h2><button class="btn sm pri" data-act="newsch">+ Add</button></div><p>A discount on tuition, chosen during enrollment.</p><div class="list" style="margin-top:10px">${REF.scholarships.map((x) => `<div class="row between" style="padding:11px 0;${x.active ? "" : "opacity:.55"}"><span>${esc(x.name)}</span><span class="row"><span class="tag warn">${x.pct}% of tuition</span><button class="btn sm" data-act="editsch" data-id="${x.id}">Edit</button></span></div>`).join("") || '<p class="mute" style="padding:12px 0">No scholarships yet.</p>'}</div></div></div>`;
  if (t === "account") body = `<div class="card" style="max-width:640px"><h2>Admin account</h2><p>The username and password used to sign in to Sijil.</p><div class="form" style="margin-top:18px"><label>Username<input id="a_user" value="${esc(ME.username)}" autocapitalize="off" spellcheck="false"></label><label>Display name<input id="a_name" value="${esc(ME.fullName)}"></label></div>
    <div class="sec"><h3>Change password</h3><p class="note" style="margin-top:4px">Leave blank to keep the current password.</p><div class="form" style="margin-top:14px"><label>New password<input id="a_pw" type="password" autocomplete="new-password"></label><label>Repeat new password<input id="a_pw2" type="password" autocomplete="new-password"></label></div></div>
    <div class="sec"><label>Current password (required to save)<input id="a_cur" type="password" autocomplete="current-password"></label><div class="row" style="margin-top:18px"><button class="btn pri" data-act="saveaccount">Save account</button></div></div></div>`;
  if (t === "backups") {
    const list = await call("list_backups");
    body = `<div class="card"><div class="row between"><div><h2>Backups</h2><p class="mute" style="margin-top:6px">A copy is saved automatically on the first start each day (the newest 30 are kept). Everything stays on this computer.</p></div><div class="row"><button class="btn" data-act="openfolder" data-which="backups">${icon("folder")} Open folder</button><button class="btn pri" data-act="backup">Back up now</button></div></div>
    <div class="list" style="margin-top:16px">${list.map((b) => `<div class="row between" style="padding:12px 0"><span>${esc(b.name)} <span class="mute small">${(b.size / 1024).toFixed(0)} KB</span></span><button class="btn sm" data-act="restore" data-name="${esc(b.name)}">Restore</button></div>`).join("") || '<p class="mute" style="padding:12px 0">No backups yet.</p>'}</div></div>
    <div class="card"><h2>Sample data</h2><p class="mute" style="margin-top:6px">Fill an empty database with sample programs, subjects, classes, students and grades, to try Sijil before entering real records.</p><div class="row" style="margin-top:14px"><button class="btn line" data-act="sample">Load sample data</button></div></div>`;
  }
  return head("School setup", "Settings, school years, programs, subjects, fees and the admin account.") + `<div class="tabs">${SCTABS.map((x) => `<button data-sctab="${x[0]}" class="${t === x[0] ? "on" : ""}">${x[1]}</button>`).join("")}</div>` + body;
};
function simpleForm(title, fields, act, id, extra = "") {
  openM(`<div class="row between"><h2>${esc(title)}</h2><button class="btn sm" data-act="close">Close</button></div>${fields}<div class="row"><button class="btn pri" data-act="${act}" data-id="${id || ""}">${id ? "Save changes" : "Add"}</button>${extra}<button class="btn" data-act="close">Cancel</button></div>`, true);
}

/* ---------- about ---------- */
V.about = async () => {
  const F = [["stu", "Student records", "Personal details, program, year level and status for every student."], ["enr", "Enrollment", "Builds each load with checks for prerequisites, seats, schedule conflicts and unit limits."], ["sec", "Classes & schedules", "Sections, rooms and instructors, with the Jumu'ah prayer time kept free."], ["cash", "Cashier", "Assessment, scholarships, official receipts and balances."], ["grd", "Grades", "Encoding by class, and search across any school year or semester."], ["list", "Records & reports", "Certificate of Registration, grade reports and exports to Excel."]];
  const s = REF.settings;
  return `<section class="abouthero">${sealImg()}<div>
    <div class="nm"><b>Sijil</b><span lang="ar">سجل</span></div>
    <p>Sijil means "record" or "register". It is the student information and enrollment system of ${esc(s.schoolName)}, made for the Registrar's Office and the Cashier.</p>
    <div class="row"><span class="pill">Version ${esc(BOOT.version)}</span><span class="pill">Works offline</span><span class="pill">Windows desktop app</span></div></div></section>
  <div class="g2">
   <div class="card"><h2>About the system</h2><p>Everything a registrar needs in one place, from admission to transcript.</p>
    <div class="feat">${F.map((f) => `<div><i>${icon(f[0])}</i><b>${f[1]}</b><span>${f[2]}</span></div>`).join("")}</div>
    <div class="sec" style="margin-top:28px;padding-top:24px;border-top:1px solid var(--line)"><h3>Your data stays in the college</h3><p class="mute" style="margin-top:8px">All records are saved in one database file on this computer, with a backup made automatically every day. Sijil connects to the internet only to check for updates and when you send feedback. It has no ads and no tracking.</p></div>
    <div class="sec"><div class="kv"><span>Version</span><b>Sijil ${esc(BOOT.version)}</b><span>Made for</span><b>${esc(s.schoolName)}${s.schoolNameEn ? ` (${esc(s.schoolNameEn)})` : ""}</b><span>Data folder</span><b>${esc(BOOT.dataFolder)}</b><span>Built with</span><b>Tauri, Rust, SQLite</b><span>Fonts</span><b>Reem Kufi, Figtree and Amiri (SIL Open Font License)</b><span>Seal</span><b>© ${esc(s.schoolName)}</b></div>
     <div class="row" style="margin-top:20px"><button class="btn" data-act="checkupdate">Check for updates</button><button class="btn" data-act="openfolder" data-which="data">${icon("folder")} Open data folder</button></div></div>
   </div>
   <div class="card sticky"><div class="dev"><div class="ph">FA</div><div class="mute small" style="margin-top:6px">About the developer</div><h2>Fatima Reedzqha Asaad</h2><p class="mute">Independent developer</p></div>
    <p style="margin-top:18px">Builds simple, offline-first desktop apps that schools and offices can rely on, even without internet.</p>
    <div class="kv"><span>Email</span><b>${FEEDBACK_EMAIL}</b></div>
    <div class="row" style="margin-top:22px"><button class="btn gold" data-act="feedback">Send feedback</button></div>
    <p class="note" style="margin-top:16px">Found a problem or have an idea? Feedback goes straight to the developer, and every message is read.</p>
   </div>
  </div>`;
};

/* ================= updates ================= */
const UPD = { info: null, pending: null };
async function checkUpdate(quiet) {
  if (!isDesktop()) { if (!quiet) notify("info", "Updates work in the installed app", "This window is the development preview."); return; }
  try {
    const { check } = await import("@tauri-apps/plugin-updater");
    const u = await check({ timeout: 20000 });
    if (!u) { if (!quiet) notify("ok", "Sijil is up to date", `You have the newest version, ${BOOT.version}.`); return; }
    UPD.pending = u; UPD.info = { version: u.version, notes: u.body || "" };
    $("updpill").hidden = false; $("updpill").textContent = `Update to ${u.version}`;
    notify("gold", `Sijil ${u.version} is available`, "Click the gold button at the top to update.", 6000, { label: "Update now", run: showUpdate });
  } catch (e) {
    if (!quiet) notify("err", "Couldn't check for updates", "Check the internet connection and try again.");
  }
}
function showUpdate() {
  if (!UPD.info) return;
  const notes = UPD.info.notes.split("\n").map((l) => l.replace(/^[-*]\s*/, "").trim()).filter(Boolean);
  openM(`<div class="row between"><h2>Sijil ${esc(UPD.info.version)} is ready</h2><button class="btn sm" data-act="close">Later</button></div>
   <p class="mute">You have ${esc(BOOT.version)}. Your records stay as they are, and a backup is made first.</p>
   ${notes.length ? `<div class="card tint"><b>What's new</b><ul style="margin:10px 0 0;padding-left:20px;line-height:1.8">${notes.map((n) => `<li>${esc(n)}</li>`).join("")}</ul></div>` : ""}
   <div><div class="prog"><i id="upbar"></i></div><div class="note" id="uplab" style="margin-top:8px">Sijil will restart after updating.</div></div>
   <div class="row"><button class="btn gold" data-act="install">Update now</button></div>`, true);
}
async function installUpdate(btn) {
  btn.disabled = true;
  try {
    await call("backup_now");
    let total = 0, got = 0;
    await UPD.pending.downloadAndInstall((ev) => {
      if (ev.event === "Started") total = ev.data.contentLength || 0;
      if (ev.event === "Progress") { got += ev.data.chunkLength; const p = total ? Math.round((got / total) * 100) : 50; $("upbar").style.width = p + "%"; $("uplab").textContent = `Downloading… ${p}%`; }
      if (ev.event === "Finished") { $("upbar").style.width = "100%"; $("uplab").textContent = "Installing. Sijil will restart in a moment."; }
    });
    const { relaunch } = await import("@tauri-apps/plugin-process");
    await relaunch();
  } catch (e) { btn.disabled = false; fail(e, "The update didn't finish"); }
}

/* ================= feedback ================= */
let fbKind = "Idea";
function feedbackForm() {
  openM(`<div class="row between"><h2>Send feedback</h2><button class="btn sm" data-act="close">Close</button></div>
 <p class="mute">Ideas, problems or praise. Every message is read by the developer.</p>
 <div class="seg">${["Idea", "Problem", "Praise", "Other"].map((k) => `<button data-k="${k}" class="${k === fbKind ? "on" : ""}">${k}</button>`).join("")}</div>
 <label>Message<textarea id="fbmsg" placeholder="${fbKind === "Problem" ? "What happened, and what did you expect?" : "Tell us what you think."}"></textarea></label>
 <label>Email for a reply (optional)<input id="fbmail" type="email" placeholder="you@example.com"></label>
 <label class="check"><input type="checkbox" id="fbsys" checked> Include the Sijil and Windows versions</label>
 <p class="note">Only what you write here is sent. No student records are included.</p>
 <div class="row"><button class="btn pri" data-act="fbsend">Send feedback</button><button class="btn" data-act="close">Cancel</button></div>`, true);
}
async function sendFeedback(btn) {
  const msg = val("fbmsg");
  if (!msg) return flagField("fbmsg", "Write your message first");
  const reply = val("fbmail");
  const ua = navigator.userAgent;
  const os = /Windows NT 10/.test(ua) ? "Windows 10 or 11" : /Windows/.test(ua) ? "Windows" : /Linux/.test(ua) ? "Linux" : "unknown";
  const sys = $("fbsys").checked ? `Sijil ${BOOT.version}, ${os}` : "";
  const subject = `Sijil feedback: ${fbKind}`;
  const body = [msg, "", `School: ${REF.settings.schoolName}`, reply && `Reply to: ${reply}`, sys].filter(Boolean).join("\n");
  await busy(btn, "Sending", async () => {
    if (WEB3FORMS_KEY) {
      try {
        const r = await fetch("https://api.web3forms.com/submit", { method: "POST", headers: { "Content-Type": "application/json", Accept: "application/json" }, body: JSON.stringify({ access_key: WEB3FORMS_KEY, subject, from_name: "Sijil", kind: fbKind, message: body, email: reply || undefined }) });
        const j = await r.json();
        if (!j.success) throw new Error(j.message || "not sent");
        closeM();
        return notify("ok", "Feedback sent. Thank you!", "The developer reads every message.");
      } catch { /* falls back to email below */ }
    }
    await openUrl(`https://mail.google.com/mail/?view=cm&fs=1&to=${encodeURIComponent(FEEDBACK_EMAIL)}&su=${encodeURIComponent(subject)}&body=${encodeURIComponent(body)}`);
    closeM();
    notify("info", "Your message is ready to send", `A Gmail window opened with your feedback to ${FEEDBACK_EMAIL}. Press Send there.`, 7000);
  });
}

/* ================= router ================= */
let renderSeq = 0;
async function render() {
  if (!ME) return;
  const k = V[location.hash.slice(1)] ? location.hash.slice(1) : "dashboard";
  $("nav").innerHTML = NAV.map((n) => `<a href="#${n[0]}" class="${n[0] === k ? "on" : ""}" title="${n[1]}">${icon(n[2])}<span>${n[1]}</span></a>`).join("");
  $("aboutlink").classList.toggle("on", k === "about");
  const seq = ++renderSeq;
  try {
    const html = await V[k]();
    if (seq !== renderSeq) return;
    const y = window.scrollY;
    $("page").classList.toggle("still", !!render.keepScroll);
    $("page").innerHTML = html;
    if (render.keepScroll) window.scrollTo(0, y);
    render.keepScroll = false;
  } catch (e) {
    if (seq === renderSeq) $("page").innerHTML = `<div class="card empty-state"><h2>This page couldn't load</h2><p>${esc(errText(e))}</p><button class="btn pri" data-act="reload">Try again</button></div>`;
  }
}
const refresh = () => { render.keepScroll = true; return render(); };

/* ================= events ================= */
document.addEventListener("click", async (e) => {
  if (e.target === $("modal")) return closeM();
  if (!e.target.closest(".acct")) $("menu").classList.remove("open");
  const es = e.target.closest("[data-es]");
  if (es) return pickStudent(es.dataset.es);
  if (!e.target.closest(".combo") && $("esres")) $("esres").hidden = true;
  const t = e.target.closest("[data-add],[data-drop],[data-over],[data-act],[data-stu],[data-sp],[data-ca],[data-tab],[data-gtab],[data-gview],[data-gq],[data-k],[data-sctab]");
  if (!t) return;
  const d = t.dataset;
  try {
    if (d.add) return busy(t, "Adding", async () => { const r = await call("add_subject", { studentId: EN.studentId, sectionId: +d.add }); await refresh(); notify("ok", `${r.subject} added to the load`, `${r.title}. Now ${units(r.units)} units.`); }).catch((x) => { fail(x, "Couldn't add the subject"); refresh(); });
    if (d.drop) return busy(t, "", async () => { await call("drop_subject", { studentId: EN.studentId, sectionId: +d.drop }); await refresh(); notify("info", `${d.label} removed from the load`); }).catch((x) => fail(x, "Couldn't remove it"));
    if (d.over) return openM(`<h2>Allow ${esc(d.label)} without its prerequisite?</h2><p class="mute">${esc(d.why)}. The reason is saved in the audit log.</p><label>Reason<input id="why" placeholder="e.g. Passed the equivalent at a ma'had"></label><div class="row"><button class="btn pri" data-act="doover" data-id="${d.over}" data-label="${esc(d.label)}">Allow and add</button><button class="btn" data-act="close">Cancel</button></div>`, true);
    if (d.stu) return showProfile(+d.stu);
    if (d.sp) { SF.p = d.sp; return render(); }
    if (d.ca) { CA.sel = +d.ca; return refresh(); }
    if (d.tab) { EN.tab = d.tab; return refresh(); }
    if (d.gtab) { G.tab = d.gtab; return render(); }
    if (d.gview) { G.view = d.gview; return refresh(); }
    if (d.gq) { G.q = d.gq; G.view = "grades"; return render(); }
    if (d.sctab) { SC.tab = d.sctab; return render(); }
    if (d.k) { fbKind = d.k; document.querySelectorAll("[data-k]").forEach((b) => b.classList.toggle("on", b.dataset.k === fbKind)); $("fbmsg").placeholder = fbKind === "Problem" ? "What happened, and what did you expect?" : "Tell us what you think."; return; }
    await action(d.act, t, d, e);
  } catch (x) { fail(x); }
});

async function action(act, t, d, e) {
  switch (act) {
    case "close": return closeM();
    case "reload": return render();
    case "acct": return $("menu").classList.toggle("open");
    case "peek": { const p = $("lp"); p.type = p.type === "password" ? "text" : "password"; t.textContent = p.type === "password" ? "Show" : "Hide"; return; }
    case "theme": { const dk = document.documentElement.classList.toggle("dark"); try { localStorage.setItem("sijil-theme", dk ? "dark" : "light"); } catch {} themeBtn(); return notify("info", dk ? "Dark mode on" : "Light mode on", "", 1800); }
    case "myaccount": $("menu").classList.remove("open"); SC.tab = "account"; location.hash = "school"; return render();
    case "signout": $("menu").classList.remove("open"); return confirmBox("Sign out of Sijil?", "Unsaved changes on this screen will be lost.", "Sign out", async () => { await call("logout"); const n = ME.fullName; ME = null; $("signin").classList.remove("hide"); $("lp").value = ""; notify("info", "Signed out", `See you again${n === "Administrator" ? "" : ", " + n.split(" ")[0]}. Your work is saved.`); setTimeout(() => $("lu").focus(), 300); });
    case "newenr": e.preventDefault(); location.hash = "enroll"; return setTimeout(() => $("esq")?.focus(), 250);
    case "schooltab": SC.tab = d.tab || "general"; return;
    case "feedback": return feedbackForm();
    case "fbsend": return sendFeedback(t);
    case "update": return showUpdate();
    case "install": return installUpdate(t);
    case "checkupdate": return busy(t, "Checking", () => checkUpdate(false));
    case "openfolder": { const p = await call("open_folder", { which: d.which }); if (!(await openPath(p).catch(() => false))) notify("info", "Folder location", p, 7000); return; }

    /* students */
    case "newstudent": return studentForm(null);
    case "editstudent": return studentForm(+d.id);
    case "savestudent": {
      if (!val("f_last")) return flagField("f_last", "Enter the last name");
      if (!val("f_first")) return flagField("f_first", "Enter the first name");
      const args = { id: d.id ? +d.id : null, no: val("f_no"), last: val("f_last"), first: val("f_first"), middle: val("f_middle"), suffix: val("f_suffix"), sex: val("f_sex"), birthdate: val("f_birth"), programId: val("f_prog") ? +val("f_prog") : null, year: +val("f_year"), status: val("f_status"), contact: val("f_contact"), email: val("f_email"), address: val("f_address"), guardian: val("f_guardian"), guardianContact: val("f_gcontact"), notes: val("f_notes") };
      return busy(t, "Saving", async () => {
        const r = await call("save_student", args);
        closeM(); await loadRef(); await refresh();
        notify("ok", d.id ? "Student updated" : "Student added", `${args.first} ${args.last} · ${r.no}`, 4500, d.id ? null : { label: "Enroll now", run: () => { EN.studentId = r.id; location.hash = "enroll"; } });
      }).catch((x) => fail(x, "Couldn't save the student"));
    }
    case "delstudent": return confirmBox("Delete this student?", "This removes the record permanently. Students with enrollments can't be deleted; set them to Inactive instead.", "Delete", async () => { await call("delete_student", { id: +d.id }); await refresh(); notify("ok", "Student deleted"); }, true);
    case "exportstu": return busy(t, "Exporting", async () => { const r = await call("export_students"); exported(r, "students"); });
    case "enrollstu": closeM(); EN.studentId = +d.id; EN.tab = "classes"; location.hash = "enroll"; return render();
    case "gradesof": closeM(); Object.assign(G, { tab: "search", q: d.no, sy: "", sem: "", prog: "", sub: "", res: "", view: "grades" }); location.hash = "grades"; return render();

    /* enrollment */
    case "doover": {
      const w = val("why");
      if (!w) return flagField("why", "Write the reason for allowing it");
      return busy(t, "Allowing", async () => { const r = await call("add_subject", { studentId: EN.studentId, sectionId: +d.id, reason: w }); closeM(); await refresh(); notify("ok", `${r.subject} added with an override`, "The reason was saved in the audit log."); }).catch((x) => fail(x, `Couldn't add ${d.label}`));
    }
    case "block": {
      const offers = await call("offerings", { studentId: EN.studentId });
      const codes = [...new Set(offers.map((o) => o.code))].sort();
      return openM(`<h2>Add a block section</h2><p class="mute">Adds every class of the block that fits this load. Classes that are full, clash or need a prerequisite are skipped.</p><label>Block<select id="blk">${codes.map((c) => `<option>${esc(c)}</option>`).join("")}</select></label><div class="row"><button class="btn pri" data-act="doblock">Add block</button><button class="btn" data-act="close">Cancel</button></div>`, true);
    }
    case "doblock": return busy(t, "Adding block", async () => {
      const code = val("blk");
      const r = await call("add_block", { studentId: EN.studentId, code });
      closeM(); await refresh();
      if (r.added.length) notify("ok", `Added ${r.added.length} subject${r.added.length > 1 ? "s" : ""} from ${code}`, r.skipped.length ? `${r.skipped.length} skipped: ${r.skipped.slice(0, 2).join("; ")}` : "Everything in the block fit.", 6000);
      else notify("err", `Nothing from ${code} could be added`, r.skipped.slice(0, 2).join("; "), 6000);
    }).catch((x) => fail(x));
    case "confirm": return busy(t, "Enrolling", async () => {
      const r = await call("confirm_enrollment", { studentId: EN.studentId });
      await refresh(); await showCor(true);
      notify("ok", "Successfully enrolled", `${fullName(r.student)} is officially enrolled for ${r.term} (${units(r.assessment.units)} units). The COR is ready to print.`, 6000);
    }).catch((x) => fail(x, "Couldn't confirm the enrollment"));
    case "cancelenr": return confirmBox("Cancel this enrollment?", "Subjects without grades are removed from the load and the seats are freed. This can't be undone.", "Cancel enrollment", async () => { await call("cancel_enrollment", { studentId: EN.studentId }); await refresh(); notify("ok", "Enrollment cancelled", "The seats were freed."); }, true);
    case "cor": return showCor(false);
    case "printcor": printHtml(await corHtml(false)); return notify("info", "Opening the print window", "Choose your printer, or Save as PDF.", 2500);

    /* classes */
    case "newclass": return classForm(null);
    case "editclass": return classForm(+d.id);
    case "addtrow": { const box = $("trows"); const n = box.children.length; box.insertAdjacentHTML("beforeend", window.__trow({ day: "Wed", start: "08:00", end: "09:30", room: "" }, n)); return; }
    case "deltrow": { const box = $("trows"); if (box.children.length <= 1) return notify("err", "A class needs at least one day and time"); t.closest(".trow").remove(); return; }
    case "saveclass": {
      if (!val("c_code")) return flagField("c_code", "Enter the section or block, e.g. ABIS-2A");
      const times = [...document.querySelectorAll(".trow")].map((r) => ({ day: r.querySelector(".t_day").value, start: r.querySelector(".t_start").value, end: r.querySelector(".t_end").value, room: r.querySelector(".t_room").value.trim() }));
      return busy(t, "Saving", async () => {
        const r = await call("save_section", { id: d.id ? +d.id : null, termId: CL.termId || REF.term.id, subjectId: +val("c_sub"), code: val("c_code"), instructor: val("c_ins"), capacity: +val("c_cap"), times });
        closeM(); await refresh(); notify("ok", d.id ? "Class updated" : "Class added", r.label);
      }).catch((x) => fail(x, "Couldn't save the class"));
    }
    case "delclass": return confirmBox("Delete this class?", "Classes that students already have in their loads can't be deleted.", "Delete class", async () => { await call("delete_section", { id: +d.id }); await refresh(); notify("ok", "Class deleted"); }, true);

    /* cashier */
    case "payfull": $("amt").value = d.bal; return;
    case "pay": {
      const amt = parseFloat(val("amt").replace(/,/g, ""));
      if (!(amt > 0)) return flagField("amt", "Enter the amount received");
      if (!val("orn")) return flagField("orn", "Enter the OR number");
      return busy(t, "Recording", async () => {
        const r = await call("add_payment", { enrollmentId: +d.id, amount: amt, method: val("mth"), or: val("orn"), reference: val("pref") });
        await refresh();
        notify("ok", "Payment recorded", `${r.or} · ${peso(r.amount)}. ${r.assessment.balance > 0.004 ? "Balance: " + peso(r.assessment.balance) + "." : "Fully paid."}`, 5500);
      }).catch((x) => { fail(x, "Couldn't record the payment"); if (/OR/.test(errText(x))) $("orn")?.classList.add("bad"); else $("amt")?.classList.add("bad"); });
    }
    case "voidpay": return openM(`<h2>Void ${esc(d.or)}?</h2><p class="mute">The payment stays on record, crossed out, and no longer counts toward the balance.</p><label>Reason<input id="vreason" placeholder="e.g. Wrong amount encoded"></label><div class="row"><button class="btn" style="background:var(--red);border-color:var(--red);color:#fff" data-act="dovoid" data-id="${d.id}">Void payment</button><button class="btn" data-act="close">Cancel</button></div>`, true);
    case "dovoid": { if (!val("vreason")) return flagField("vreason", "Write the reason"); return busy(t, "Voiding", async () => { const r = await call("void_payment", { id: +d.id, reason: val("vreason") }); closeM(); await refresh(); notify("ok", `${r.or} voided`, "The balance was updated."); }).catch((x) => fail(x)); }

    /* grades */
    case "more": G.limit += 50; return refresh();
    case "greset": Object.assign(G, { q: "", sy: "", sem: "", prog: "", sub: "", res: "", limit: 30 }); await render(); return notify("info", "Filters cleared", "", 2000);
    case "exportgrades": return busy(t, "Exporting", async () => { const r = await call("export_grades", gArgs()); exported(r, "grades"); });
    case "savegr": {
      const grades = [...document.querySelectorAll("[data-g]")].map((s) => ({ id: +s.dataset.g, grade: s.value }));
      return busy(t, "Saving grades", async () => { const r = await call("save_grades", { sectionId: G.sec, grades }); await refresh(); notify("ok", "Grades saved", `${grades.filter((g) => g.grade).length} of ${grades.length} grades for ${ROSTER.section.subject} ${ROSTER.section.code} are on each student's record.`); }).catch((x) => fail(x, "Couldn't save the grades"));
    }

    /* school setup */
    case "savesettings": {
      const args = { schoolName: val("s_name"), schoolNameEn: val("s_en"), schoolNameAr: val("s_ar"), schoolAddress: val("s_addr"), registrarName: val("s_reg"), tuitionPerUnit: val("s_rate"), maxUnits: val("s_max"), jumuahStart: val("s_js"), jumuahEnd: val("s_je") };
      if (!args.schoolName) return flagField("s_name", "The school name can't be empty");
      if (args.jumuahEnd <= args.jumuahStart) return flagField("s_je", "The Jumu'ah block must end after it starts");
      return busy(t, "Saving", async () => { await call("save_settings", args); await loadRef(); await refresh(); notify("ok", "Settings saved", `Tuition ${peso(+args.tuitionPerUnit)} per unit · Jumu'ah ${span(args.jumuahStart, args.jumuahEnd)}.`); }).catch((x) => fail(x, "Couldn't save the settings"));
    }
    case "newterm": case "editterm": {
      const x = act === "editterm" ? REF.terms.find((v) => v.id == d.id) : { schoolYear: nextSY(), semester: "1st", open: true };
      return simpleForm(act === "editterm" ? "Edit semester" : "Add a semester", `<div class="form"><label>School year<input id="t_sy" value="${esc(x.schoolYear)}" placeholder="2026-2027"></label><label>Semester<select id="t_sem">${["1st", "2nd", "Summer"].map((s) => `<option ${s === x.semester ? "selected" : ""}>${s}</option>`).join("")}</select></label></div><label class="check"><input type="checkbox" id="t_open" ${x.open ? "checked" : ""}> Enrollment is open</label>${act === "newterm" ? '<label class="check"><input type="checkbox" id="t_cur" checked> Make this the current semester</label>' : ""}`, "saveterm", d.id, act === "editterm" ? `<button class="btn" data-act="delterm" data-id="${d.id}" style="color:var(--red)">Delete</button>` : "");
    }
    case "saveterm": return busy(t, "Saving", async () => { const r = await call("save_term", { id: d.id ? +d.id : null, schoolYear: val("t_sy"), semester: val("t_sem"), open: $("t_open").checked, makeCurrent: $("t_cur")?.checked }); closeM(); await loadRef(); await refresh(); notify("ok", "Semester saved", r.name); }).catch((x) => fail(x, "Couldn't save the semester"));
    case "delterm": return confirmBox("Delete this semester?", "Only semesters without classes or enrollments can be deleted.", "Delete", async () => { await call("delete_term", { id: +d.id }); await loadRef(); await refresh(); notify("ok", "Semester deleted"); }, true);
    case "curterm": return busy(t, "Switching", async () => { const r = await call("set_current_term", { id: +d.id }); await loadRef(); await refresh(); notify("ok", "Current semester changed", `Enrollment, Classes and Cashier now use ${r.name}.`); });
    case "newprog": case "editprog": {
      const x = act === "editprog" ? REF.programs.find((p) => p.id == d.id) : { code: "", name: "", department: "", years: 4, active: 1 };
      return simpleForm(act === "editprog" ? "Edit program" : "Add a program", `<div class="form"><label>Code<input id="p_code" value="${esc(x.code)}" placeholder="ABIS"></label><label>Years<input id="p_years" type="number" min="1" max="8" value="${x.years}"></label></div><label>Name<input id="p_name" value="${esc(x.name)}" placeholder="AB Islamic Studies"></label><label>Department<input id="p_dept" value="${esc(x.department)}"></label>${act === "editprog" ? `<label class="check"><input type="checkbox" id="p_act" ${x.active ? "checked" : ""}> Active</label>` : ""}`, "saveprog", d.id, act === "editprog" ? `<button class="btn" data-act="delprog" data-id="${d.id}" style="color:var(--red)">Delete</button>` : "");
    }
    case "saveprog": if (!val("p_code")) return flagField("p_code", "Enter a program code"); if (!val("p_name")) return flagField("p_name", "Enter the program name");
      return busy(t, "Saving", async () => { await call("save_program", { id: d.id ? +d.id : null, code: val("p_code"), name: val("p_name"), department: val("p_dept"), years: +val("p_years"), active: $("p_act") ? $("p_act").checked : true }); closeM(); await loadRef(); await refresh(); notify("ok", "Program saved", val("p_name")); }).catch((x) => fail(x, "Couldn't save the program"));
    case "delprog": return confirmBox("Delete this program?", "Programs with students can't be deleted; mark them inactive instead.", "Delete", async () => { await call("delete_program", { id: +d.id }); await loadRef(); await refresh(); notify("ok", "Program deleted"); }, true);
    case "newsub": case "editsub": {
      const x = act === "editsub" ? REF.subjects.find((s) => s.id == d.id) : { code: "", title: "", units: 3, labFee: 0, prereqIds: [], active: 1 };
      return simpleForm(act === "editsub" ? "Edit subject" : "Add a subject", `<div class="form"><label>Code<input id="u_code" value="${esc(x.code)}" placeholder="ARB 101"></label><label>Units<input id="u_units" inputmode="decimal" value="${x.units}"></label><label>Lab fee (₱)<input id="u_lab" inputmode="decimal" value="${x.labFee || 0}"></label></div><label>Title<input id="u_title" value="${esc(x.title)}" placeholder="Nahw (Arabic Grammar) I"></label>
       <div><div class="note" style="margin-bottom:8px">Prerequisites (must be passed first)</div><div class="chips" style="max-height:180px;overflow:auto">${REF.subjects.filter((s) => s.id !== x.id).map((s) => `<label><input type="checkbox" name="pre" value="${s.id}" ${x.prereqIds.includes(s.id) ? "checked" : ""}>${esc(s.code)}</label>`).join("") || '<span class="mute small">No other subjects yet.</span>'}</div></div>${act === "editsub" ? `<label class="check"><input type="checkbox" id="u_act" ${x.active ? "checked" : ""}> Active</label>` : ""}`, "savesub", d.id, act === "editsub" ? `<button class="btn" data-act="delsub" data-id="${d.id}" style="color:var(--red)">Delete</button>` : "");
    }
    case "savesub": if (!val("u_code")) return flagField("u_code", "Enter a subject code"); if (!val("u_title")) return flagField("u_title", "Enter the subject title");
      return busy(t, "Saving", async () => { await call("save_subject", { id: d.id ? +d.id : null, code: val("u_code"), title: val("u_title"), units: val("u_units"), labFee: val("u_lab") || 0, prereqIds: [...document.querySelectorAll("[name=pre]:checked")].map((c) => +c.value), active: $("u_act") ? $("u_act").checked : true }); closeM(); await loadRef(); await refresh(); notify("ok", "Subject saved", `${val("u_code").toUpperCase()} · ${val("u_title")}`); }).catch((x) => fail(x, "Couldn't save the subject"));
    case "delsub": return confirmBox("Delete this subject?", "Subjects with classes can't be deleted; mark them inactive instead.", "Delete", async () => { await call("delete_subject", { id: +d.id }); await loadRef(); await refresh(); notify("ok", "Subject deleted"); }, true);
    case "newfee": case "editfee": { const x = act === "editfee" ? REF.fees.find((f) => f.id == d.id) : { name: "", amount: "", active: 1 }; return simpleForm(act === "editfee" ? "Edit fee" : "Add a fee", `<label>Name<input id="fe_name" value="${esc(x.name)}" placeholder="Library"></label><label>Amount (₱)<input id="fe_amt" inputmode="decimal" value="${x.amount}"></label>${act === "editfee" ? `<label class="check"><input type="checkbox" id="fe_act" ${x.active ? "checked" : ""}> Active</label>` : ""}`, "savefee", d.id, act === "editfee" ? `<button class="btn" data-act="delfee" data-id="${d.id}" style="color:var(--red)">Delete</button>` : ""); }
    case "savefee": if (!val("fe_name")) return flagField("fe_name", "Enter the fee name"); if (!(parseFloat(val("fe_amt")) >= 0)) return flagField("fe_amt", "Enter the amount");
      return busy(t, "Saving", async () => { await call("save_fee_item", { id: d.id ? +d.id : null, name: val("fe_name"), amount: val("fe_amt"), active: $("fe_act") ? $("fe_act").checked : true }); closeM(); await loadRef(); await refresh(); notify("ok", "Fee saved", `${val("fe_name")} · ${peso(+val("fe_amt"))}. Applies to new enrollments.`); }).catch((x) => fail(x));
    case "delfee": return confirmBox("Delete this fee?", "Enrollments already assessed keep their fees.", "Delete", async () => { await call("delete_fee_item", { id: +d.id }); await loadRef(); await refresh(); notify("ok", "Fee deleted"); }, true);
    case "newsch": case "editsch": { const x = act === "editsch" ? REF.scholarships.find((f) => f.id == d.id) : { name: "", pct: "", active: 1 }; return simpleForm(act === "editsch" ? "Edit scholarship" : "Add a scholarship", `<label>Name<input id="sc_name" value="${esc(x.name)}" placeholder="Hafiz al-Qur'an"></label><label>Discount on tuition (%)<input id="sc_pct" inputmode="decimal" value="${x.pct}"></label>${act === "editsch" ? `<label class="check"><input type="checkbox" id="sc_act" ${x.active ? "checked" : ""}> Active</label>` : ""}`, "savesch", d.id, act === "editsch" ? `<button class="btn" data-act="delsch" data-id="${d.id}" style="color:var(--red)">Delete</button>` : ""); }
    case "savesch": if (!val("sc_name")) return flagField("sc_name", "Enter the scholarship name"); if (!(parseFloat(val("sc_pct")) >= 0)) return flagField("sc_pct", "Enter the discount from 0 to 100");
      return busy(t, "Saving", async () => { await call("save_scholarship", { id: d.id ? +d.id : null, name: val("sc_name"), pct: val("sc_pct"), active: $("sc_act") ? $("sc_act").checked : true }); closeM(); await loadRef(); await refresh(); notify("ok", "Scholarship saved", `${val("sc_name")} · ${val("sc_pct")}% off tuition.`); }).catch((x) => fail(x));
    case "delsch": return confirmBox("Delete this scholarship?", "Enrollments that already use it keep their discount.", "Delete", async () => { await call("delete_scholarship", { id: +d.id }); await loadRef(); await refresh(); notify("ok", "Scholarship deleted"); }, true);
    case "saveaccount": {
      if (!val("a_user") || /\s/.test(val("a_user"))) return flagField("a_user", "Enter a username without spaces");
      if ($("a_pw").value && $("a_pw").value.length < 6) return flagField("a_pw", "Use a new password of at least 6 characters");
      if ($("a_pw").value !== $("a_pw2").value) return flagField("a_pw2", "The new passwords don't match");
      if (!$("a_cur").value) return flagField("a_cur", "Enter your current password to save");
      return busy(t, "Saving", async () => {
        const changedPw = !!$("a_pw").value;
        ME = await call("change_account", { username: val("a_user"), fullName: val("a_name"), password: $("a_pw").value, confirm: $("a_pw2").value, current: $("a_cur").value });
        setUser(); await refresh();
        notify("ok", "Admin account saved", changedPw ? `Sign in next time as “${ME.username}” with the new password.` : `Your username is “${ME.username}”.`, 6000);
      }).catch((x) => { fail(x, "Couldn't save the account"); if (/current password/i.test(errText(x))) $("a_cur")?.classList.add("bad"); });
    }
    case "backup": return busy(t, "Backing up", async () => { const n = await call("backup_now"); await refresh(); notify("ok", "Backup saved", n); });
    case "restore": return confirmBox(`Restore ${d.name}?`, "Everything in Sijil goes back to how it was in that backup. What you have now is saved as a new backup first, so you can undo this.", "Restore", async () => { const r = await call("restore_backup", { name: d.name }); await loadRef(); await refresh(); notify("ok", "Backup restored", `Your previous data was kept as ${r.savedAs}.`, 7000); }, true);
    case "sample": return confirmBox("Load sample data?", "Adds sample programs, subjects, classes, 18 students and their grades. This only works while there are no students yet.", "Load sample data", async () => { const r = await call("load_sample"); await loadRef(); await render(); notify("ok", "Sample data added", `${r.students} students and classes for ${r.term}. Try enrolling someone!`, 6000); });
  }
}
function exported(r, what) {
  notify("ok", `Exported ${r.rows} ${what}`, r.path, 8000, isDesktop() ? { label: "Open the folder", run: async () => openPath(await call("open_folder", { which: "exports" })) } : null);
  if (!isDesktop()) { const a = document.createElement("a"); a.href = URL.createObjectURL(new Blob([r.csv], { type: "text/csv" })); a.download = r.path.split(/[\\/]/).pop(); a.click(); }
}
const nextSY = () => { const y = new Date().getMonth() >= 5 ? new Date().getFullYear() : new Date().getFullYear() - 1; return `${y}-${y + 1}`; };

let searchTimer = 0;
const keep = (id, fn) => { const p = $(id)?.selectionStart; Promise.resolve(fn()).then(() => { const n = $(id); if (n) { n.focus(); try { n.setSelectionRange(p, p); } catch {} } }); };
document.addEventListener("input", (e) => {
  const id = e.target.id;
  if (id === "esq") { ES.hi = 0; clearTimeout(ES.timer); ES.timer = setTimeout(drawFinder, 120); }
  if (id === "sq") { clearTimeout(searchTimer); searchTimer = setTimeout(() => keep("sq", () => { SF.q = e.target.value; return refresh(); }), 200); }
  if (id === "caq") { clearTimeout(searchTimer); searchTimer = setTimeout(() => keep("caq", () => { CA.q = e.target.value; return refresh(); }), 200); }
  if (id === "gq") { clearTimeout(searchTimer); searchTimer = setTimeout(() => keep("gq", () => { G.q = e.target.value; G.limit = 30; return refresh(); }), 250); }
});
document.addEventListener("change", async (e) => {
  const t = e.target, id = t.id;
  try {
    if (id === "sch") { const r = await call("set_scholarship", { studentId: EN.studentId, scholarshipId: t.value ? +t.value : null }); await refresh(); notify("info", "Assessment updated", r.scholarship ? `${r.scholarship} applied: ${r.pct}% off tuition. Total due ${peso(r.total)}.` : `No scholarship. Total due ${peso(r.total)}.`, 3500); }
    if (id === "showall") { EN.all = t.checked; refresh(); }
    if (id === "sstatus") { SF.status = t.value; render(); }
    if (id === "clterm") { CL.termId = +t.value; render(); }
    if (id === "gsec") { G.sec = +t.value; render(); }
    if (["gsy", "gsem", "gprog", "gsub", "gres"].includes(id)) { G[{ gsy: "sy", gsem: "sem", gprog: "prog", gsub: "sub", gres: "res" }[id]] = t.value; G.limit = 30; refresh(); }
    if (t.dataset.g) { const m = remark(t.value); const cell = document.querySelector(`[data-rm="${t.dataset.g}"]`); if (cell) cell.innerHTML = m[1] ? `<span class="tag ${m[0]}">${m[1]}</span>` : ""; }
  } catch (x) { fail(x); }
});
addEventListener("keydown", (e) => {
  if (e.key === "Escape") { closeM(); if ($("esres")) $("esres").hidden = true; $("menu").classList.remove("open"); }
  if (e.target.id === "esq") {
    if (e.key === "ArrowDown" || e.key === "ArrowUp") { e.preventDefault(); ES.hi = (ES.hi + (e.key === "ArrowDown" ? 1 : -1) + ES.list.length) % Math.max(1, ES.list.length); drawFinder().then(() => $("esres")?.querySelector(".hi")?.scrollIntoView({ block: "nearest" })); }
    if (e.key === "Enter") { e.preventDefault(); clearTimeout(ES.timer); drawFinder().then(() => { if (ES.list[ES.hi]) pickStudent(ES.list[ES.hi].id); else if (e.target.value.trim()) notify("err", "No student found", `Nothing matches “${e.target.value.trim()}”. Check the spelling or the school ID.`); }); }
  } else if (e.key === "/" && ME && !/INPUT|TEXTAREA|SELECT/.test(document.activeElement.tagName) && $("esq")) { e.preventDefault(); $("esq").focus(); drawFinder(); }
});
document.addEventListener("focusin", (e) => { if (e.target.id === "esq") drawFinder(); });
addEventListener("hashchange", () => { loading(); render(); });

/* ================= sign in and start ================= */
function themeBtn() { const d = document.documentElement.classList.contains("dark"); for (const b of [$("themebtn"), $("themebtn2")]) { if (!b) continue; b.innerHTML = icon(d ? "sun" : "moon"); b.title = d ? "Switch to light mode" : "Switch to dark mode"; } }
function setUser() {
  const name = ME.fullName || ME.username;
  $("av").textContent = name.split(/\s+/).map((w) => w[0]).slice(0, 2).join("").toUpperCase();
  $("whotext").innerHTML = `<b>${esc(name)}</b><span class="mute">@${esc(ME.username)}</span>`;
  $("menu").innerHTML = `<div class="mh"><b>${esc(name)}</b><div class="small mute">Signed in as @${esc(ME.username)}</div></div><button data-act="myaccount">${icon("key")} Username &amp; password</button><button data-act="signout" class="dang">${icon("out")} Sign out</button>`;
}
$("loginform").addEventListener("submit", (e) => {
  e.preventDefault();
  const u = val("lu"), p = $("lp").value, err = $("lerr");
  const show = (m, f) => { err.textContent = m; err.hidden = false; if (f) $(f).classList.add("bad"); notify("err", "Couldn't sign in", m); };
  err.hidden = true; $("lu").classList.remove("bad"); $("lp").classList.remove("bad");
  if (!u) return show("Enter your username.", "lu");
  if (!p) return show("Enter your password.", "lp");
  busy($("lbtn"), "Signing in", async () => {
    try { ME = await call("login", { username: u, password: p }); } catch (x) { return show(errText(x), "lp"); }
    await loadRef();
    setUser();
    $("signin").classList.add("hide");
    if (!location.hash) history.replaceState(null, "", "#dashboard");
    loading(); await render();
    notify("ok", "Assalamu alaikum!", `Signed in as ${ME.username}.`);
    if (u === "admin" && p === "admin123") setTimeout(() => notify("gold", "Please change the default password", "Anyone who knows admin123 can sign in. Change it in School setup → Admin account.", 9000, { label: "Change it now", run: () => { SC.tab = "account"; location.hash = "school"; render(); } }), 1500);
    setTimeout(() => checkUpdate(true), 4000);
  });
});
for (const i of document.querySelectorAll(".logoimg")) i.src = logoUrl;
$("ornslot").outerHTML = ORN;
themeBtn();
const STEPS = [["Opening the database…", 35], ["Checking today's backup…", 65], ["Loading school settings…", 88], ["Ready", 100]];
(async function boot() {
  const started = performance.now();
  const bootP = call("boot").catch((e) => ({ error: errText(e) }));
  for (const [label, pct] of STEPS) { $("splashst").textContent = label; $("splashbar").style.width = pct + "%"; await sleep(380); }
  BOOT = await bootP;
  if (BOOT.error) { $("splashst").textContent = "Sijil couldn't open its database: " + BOOT.error; return; }
  $("ver").textContent = `Sijil ${BOOT.version} · works offline`;
  if (BOOT.schoolName) { $("sschool").textContent = BOOT.schoolName; $("topschool").textContent = BOOT.schoolName; }
  if (BOOT.schoolNameAr) $("sschoolar").textContent = BOOT.schoolNameAr;
  const wait = 1300 - (performance.now() - started);
  if (wait > 0) await sleep(wait);
  $("splash").classList.add("hide");
  $("signin").classList.remove("hide");
  setTimeout(() => $("lu").focus(), 350);
})();
