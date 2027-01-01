// Language: the address (?lang=ar), the last choice, or the browser's own.
const pick = document.getElementById("lang"), all = Object.keys(TEXTS), english = {};
document.querySelectorAll("[data-t]").forEach(e => english[e.dataset.t] = e.textContent);
TEXTS.en = { ...english, ...TEXTS.en };
const system = /android|iphone|ipad/i.test(navigator.userAgent) ? "" : /windows/i.test(navigator.userAgent) ? "Win" : /mac/i.test(navigator.userAgent) ? "Mac" : /linux/i.test(navigator.userAgent) ? "Lin" : "";
function front(l, t) {
  // In Arabic the page shows the Arabic window from the start, and not a second time below.
  document.querySelector(".hero img").src = `site/${l === "ar" ? "arabic" : "inbox"}.webp`;
  document.querySelector(".crop img").src = `site/list${l === "ar" ? "-ar" : ""}.webp`;
  document.querySelector("#extension img").src = `site/extension${l === "ar" ? "-ar" : ""}.webp`;
  document.querySelector(".wide figure").hidden = l === "ar";
  if (system) document.getElementById("get").textContent = t["d" + system];
}
function speak(l) {
  const t = TEXTS[l];
  document.documentElement.lang = l;
  document.documentElement.dir = l === "ar" ? "rtl" : "ltr";
  document.title = t.title;
  document.querySelectorAll("[data-t]").forEach(e => e.textContent = t[e.dataset.t] ?? english[e.dataset.t]);
  document.querySelectorAll("[data-alt]").forEach(e => e.alt = t[e.dataset.alt]);
  if (document.querySelector(".hero")) front(l, t);
  pick.value = l;
}
let saved = null;
try { saved = localStorage["foldwing-lang"] } catch {}
speak([new URLSearchParams(location.search).get("lang"), saved, ...navigator.languages.map(l => l.slice(0, 2))].find(l => all.includes(l)) ?? "en");
pick.onchange = () => { speak(pick.value); try { localStorage["foldwing-lang"] = pick.value } catch {} };

if (document.querySelector(".hero")) {
// The buttons lead straight to the newest files. Until GitHub answers, or if it does not, they open the release page.
const ends = { Win: "-setup.exe", Mac: ".dmg", Lin: ".AppImage" };
if (system) document.querySelector(`.files [data-end="${ends[system]}"]`).parentElement.classList.add("yours");
fetch("https://api.github.com/repos/iN4sser/Foldwing/releases/latest").then(r => r.ok ? r.json() : null).then(r => {
  const file = end => r?.assets.find(a => a.name.endsWith(end))?.browser_download_url;
  document.querySelectorAll("[data-end]").forEach(a => a.href = file(a.dataset.end) ?? a.href);
  if (system) { const g = document.getElementById("get"); g.href = file(ends[system]) ?? g.href }
}).catch(() => {});
}
