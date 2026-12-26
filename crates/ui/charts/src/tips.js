/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 19:44:38.827126
+ Revised: 	2026/12/26 21:10:20.601867
*/

// The small box that says a graph's exact figures, for the pointer and for the keyboard. Its markup comes escaped from
// the graphs (`draw.rs`).
if (!window.trebrisTips) {
  window.trebrisTips = true;
  const tip = document.createElement("div");
  tip.className = "tip";
  document.body.append(tip);
  const cursors = () => document.querySelectorAll(".cur").forEach((line) => line.setAttribute("d", ""));
  const hide = () => { tip.style.display = "none"; cursors(); };
  const show = (html, x, y) => {
    tip.innerHTML = html;
    tip.style.display = "block";
    const box = tip.getBoundingClientRect();
    tip.style.left = Math.max(6, Math.min(innerWidth - box.width - 6, x + 14)) + "px";
    tip.style.top = Math.max(6, y - box.height - 12) + "px";
  };
  addEventListener("pointermove", (event) => {
    const lines = event.target.closest?.(".hit"), mark = event.target.closest?.("[data-tip]");
    if (lines) {
      const rows = lines.dataset.rows.split("\n"), left = +lines.dataset.l, right = +lines.dataset.r;
      const part = (event.clientX - lines.getBoundingClientRect().left - left) / (right - left);
      const at = Math.max(0, Math.min(rows.length - 1, Math.round(part * (rows.length - 1))));
      const x = left + ((right - left) * at) / Math.max(1, rows.length - 1), line = lines.previousElementSibling;
      cursors();
      line.setAttribute("d", `M${x} ${line.dataset.t}V${line.dataset.b}`);
      show(rows[at], event.clientX, event.clientY);
    } else if (mark) show(mark.dataset.tip, event.clientX, event.clientY);
    else hide();
  });
  addEventListener("focusin", (event) => {
    const mark = event.target.closest?.("[data-tip]");
    if (!mark) return hide();
    const box = mark.getBoundingClientRect();
    show(mark.dataset.tip, box.left + box.width / 2, box.top + 20);
  });
  addEventListener("scroll", hide, true);
}
