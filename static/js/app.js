// Progressive enhancement only: the quiz works fully without this file (FR-14).
(() => {
  "use strict";
  const find = (selector) => document.querySelector(selector);
  const still = find("#still");
  const calm = () => still.checked || matchMedia("(prefers-reduced-motion: reduce)").matches;

  // FR-15: keys 1–5 answer, Backspace goes back.
  document.addEventListener("keydown", (event) => {
    if (event.repeat || event.ctrlKey || event.metaKey || event.altKey) return;
    if (event.target.closest("input:not([type=checkbox]), select, textarea")) return;

    const card = find("#card");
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
  document.addEventListener("htmx:afterSettle", () => find("#question")?.focus());

  // FR-28: the same short reaction after every answer. It never looks at which one (02 §5b).
  const hat = find(".quiz .hat");
  document.addEventListener("htmx:beforeRequest", (event) => {
    if (!hat || calm() || event.detail.pathInfo.requestPath !== "/quiz/answer") return;
    hat.classList.remove("considering");
    void hat.offsetWidth; // restarts the animation
    hat.classList.add("considering");
  });
  hat?.addEventListener("animationend", () => hat.classList.remove("considering"));

  // Moving the mouse shifts near layers of the hall more than far ones.
  const depths = { back: 3, flags: 7, mid: 10, air: 18, front: 26 };
  addEventListener("pointermove", (event) => {
    if (event.pointerType !== "mouse" || calm()) return;
    const x = event.clientX / innerWidth - 0.5;
    const y = event.clientY / innerHeight - 0.5;
    for (const [layer, depth] of Object.entries(depths))
      for (const element of document.querySelectorAll(`.lay.${layer}`))
        element.style.translate = `${-x * depth}px ${-y * depth * 0.4}px`;
  });

  // The reveal is a CSS timeline (04 §4.3). This only ends it: with "Skip", with "Still the hall", or
  // when the result has unfurled, so that nothing can start it again.
  const ceremony = find(".ceremony");
  const settle = () => {
    if (document.body.classList.contains("settled")) return;
    document.body.classList.add("settled");
    scrollTo(0, 0);
    if (document.activeElement !== still) find("#house").focus({ preventScroll: true });
  };
  if (ceremony) {
    find(".skip").addEventListener("click", settle);
    still.addEventListener("change", settle);
    find(".banner").addEventListener("animationend", settle);
    if (calm()) document.body.classList.add("settled");
  }

  // FR-16: the print window offers "Save as PDF". The print styles are at the end of app.css.
  const print = find("[data-print]");
  if (print) {
    print.hidden = find("[data-print-option]").hidden = false;
    print.addEventListener("click", () => window.print());
    // A closed answer breakdown would print as a heading only.
    const breakdown = find(".breakdown");
    let open;
    addEventListener("beforeprint", () => {
      open = breakdown.open;
      breakdown.open ||= find("#with-answers").checked;
    });
    addEventListener("afterprint", () => (breakdown.open = open));

    // The clipboard API needs https or localhost, so copying a selected field comes first.
    const copy = find("[data-copy]");
    copy.hidden = false;
    copy.addEventListener("click", async () => {
      const address = location.origin + location.pathname;
      const field = document.createElement("textarea");
      field.value = address;
      field.className = "vh";
      copy.after(field);
      field.select();
      const copied = document.execCommand("copy");
      field.remove();
      copy.focus();
      if (!copied) await navigator.clipboard.writeText(address);
      find("#copied").textContent = "Copied. Send it by owl, or any way you like.";
    });
  }
})();
