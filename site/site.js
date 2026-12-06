// Sound: the film starts muted (browsers only autoplay muted video).
const film = document.getElementById("film");
const sound = document.getElementById("sound");
if (film && sound) sound.addEventListener("click", () => {
  const on = film.muted;
  film.muted = !on;
  if (on) { film.currentTime = 0; film.play(); }
  sound.textContent = on ? "Mute" : "Play with sound";
  sound.setAttribute("aria-pressed", String(on));
});

// A small highlighter for the hd sample: comments, strings, numbers,
// keywords, types and effects.
const rules = [
  ["c", /#[^\n]*/y],
  ["s", /"(?:[^"\\]|\\.)*"/y],
  ["n", /\b\d+(?:\.\d+)?\b/y],
  ["k", /\b(?:fn|pub|use|let|mut|if|else|for|in|match|return|struct|enum|impl|tests|it)\b/y],
  ["t", /\b[A-Z][A-Za-z0-9_]*\b/y],
  ["e", /\$/y],
  ["f", /\b[a-z_][a-z0-9_]*(?=\()/y],
];
const escape = (s) => s.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;");
for (const el of document.querySelectorAll('pre[data-lang="hd"] code, pre.hd code')) {
  const src = el.textContent;
  let out = "", i = 0, plain = "";
  outer: while (i < src.length) {
    for (const [cls, re] of rules) {
      re.lastIndex = i;
      const m = re.exec(src);
      if (m) {
        out += escape(plain) + `<span class="${cls}">${escape(m[0])}</span>`;
        plain = ""; i += m[0].length;
        continue outer;
      }
    }
    plain += src[i]; i += 1;
  }
  el.innerHTML = out + escape(plain);
}

// Doc pages: mark the sidebar's link to this page.
for (const a of document.querySelectorAll(".side a")) {
  if (a.href === location.href.split("#")[0]) a.classList.add("here");
}
