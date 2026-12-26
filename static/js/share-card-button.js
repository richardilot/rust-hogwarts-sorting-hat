// CR-007: shows the section, and loads the script that draws the picture only when somebody asks for it.
(() => {
  "use strict";
  const section = document.querySelector(".card-maker");
  const button = section.querySelector("[data-make-card]");
  const status = section.querySelector("[role=status]");
  section.hidden = false;
  button.addEventListener("click", async () => {
    try {
      (await import(button.dataset.makeCard)).open(section);
    } catch {
      status.textContent = status.dataset.failed;
    }
  });
})();
