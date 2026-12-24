// Progressive enhancement only: the quiz works fully without this file (FR-14).
(() => {
  "use strict";

  // FR-15: keys 1–5 answer, Backspace goes back.
  document.addEventListener("keydown", (event) => {
    if (event.repeat || event.ctrlKey || event.metaKey || event.altKey) return;
    if (event.target.closest("input, select, textarea")) return;

    const card = document.getElementById("card");
    if (!card) return;
    const button = /^[1-5]$/.test(event.key)
      ? card.querySelector(`[data-key="${event.key}"]`)
      : event.key === "Backspace" && card.querySelector("[data-back]");
    if (button) {
      event.preventDefault();
      button.click();
    }
  });

  // NFR-A1: after a swap, move focus to the new question so that it is announced.
  document.addEventListener("htmx:afterSettle", () => {
    document.getElementById("question")?.focus();
  });
})();
