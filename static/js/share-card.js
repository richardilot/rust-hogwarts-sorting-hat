// CR-007: draws the text of `_share_card.html` as a picture, here in the browser. Nothing is sent.
const WIDTH = 1080;
const MARGIN = 96;
const SMALLEST = 30;
// In a story, apps cover the outer 250 px with their own buttons, so no text goes there.
const SHAPES = {
  story: { height: 1920, bottom: 1658, crest: 330, crestTop: 64 },
  post: { height: 1350, bottom: 1290, crest: 190, crestTop: 54 },
};
const GOLD = "#e3c26b";
const display = (size, weight = 600) => `${weight} ${size}px Cinzel, "Times New Roman", serif`;
const text = (size, weight = 500) => `${weight} ${size}px "Cormorant Garamond", Georgia, serif`;

// `share-card-button.js` calls this when the visitor asks for a picture.
export function open(section) {
  const find = (selector) => section.querySelector(selector);
  const canvas = find("canvas");
  const status = find("[role=status]");
  const share = find("[data-share-card]");
  const card = read(find("template").content, section);
  const say = (what) => (status.textContent = status.dataset[what] ?? "");
  let file;

  const render = async () => {
    file = undefined;
    say();
    try {
      await card.ready;
      const wanted = find("[name=card-shape]:checked").value;
      draw(canvas, card, wanted);
      // Not `toBlob`: after a key press, Chromium can keep that waiting for seven seconds.
      const png = atob(canvas.toDataURL().split(",")[1]);
      const bytes = Uint8Array.from(png, (byte) => byte.charCodeAt());
      file = new File([bytes], `${card.house.toLowerCase()}-${wanted}.png`, { type: "image/png" });
      share.hidden = !navigator.canShare?.({ files: [file] });
      say("ready");
    } catch {
      say("failed");
    }
  };

  // SC-3: only the picture, without a text, a title or an address.
  share.addEventListener("click", () => {
    if (file)
      navigator.share({ files: [file] }).catch((error) => {
        // Closing the share window is not a failure.
        if (error.name !== "AbortError") say("failed");
      });
  });
  find("[data-save-card]").addEventListener("click", () => {
    if (!file) return;
    const link = document.createElement("a");
    link.href = URL.createObjectURL(file);
    link.download = file.name;
    link.click();
    setTimeout(() => URL.revokeObjectURL(link.href), 60000);
    say("saved");
  });
  find("fieldset").addEventListener("change", render);

  find(".card-panel").hidden = false;
  find("[data-make-card]").hidden = true;
  find("input").focus();
  render();
}

function read(content, section) {
  const texts = (selector) => [...content.querySelectorAll(selector)].map((part) => part.textContent);
  // The house colours come from the stylesheet.
  const probe = section.appendChild(document.createElement("i"));
  const colour = (slug, name) => {
    probe.dataset.house = slug;
    return getComputedStyle(probe).getPropertyValue(name);
  };
  const rows = [...content.querySelectorAll("ul li")];
  const slug = rows[0].dataset.house;
  const crest = document.importNode(content.querySelector("img"));
  const fonts = [display(9, 700), display(9), text(9), text(9, 600)];
  return {
    crest,
    shade: colour(slug, "--shade"),
    light: colour(slug, "--light"),
    matches: rows.map((row) => [...row.children].map((part) => part.textContent).concat(colour(row.dataset.house, "--light"))),
    house: texts("h1")[0],
    titles: texts("h2"),
    strengths: texts("ol:first-of-type li"),
    reasons: texts("ol:last-of-type li"),
    welcome: { story: texts("p")[0], post: texts("p span")[0] },
    notice: texts("footer")[0],
    ready: Promise.all([crest.decode(), ...fonts.map((font) => document.fonts.load(font))]),
  };
}

function draw(canvas, card, name) {
  const shape = SHAPES[name];
  canvas.width = WIDTH;
  canvas.height = shape.height;
  const pen = canvas.getContext("2d");
  const start = shape.crestTop + shape.crest;

  // Shrink the text until it fits. If the smallest is still too tall, leave out the last reason.
  let size = 56;
  let reasons = card.reasons;
  const write = (paint) => compose(pen, { ...card, reasons, welcome: card.welcome[name] }, start, size, paint);
  while (write(false) > shape.bottom && reasons.length) {
    if (size > SMALLEST) size -= 0.5;
    else reasons = reasons.slice(0, -1);
  }

  background(pen, card, shape.height, start);
  const width = (shape.crest * card.crest.naturalWidth) / card.crest.naturalHeight;
  pen.drawImage(card.crest, (WIDTH - width) / 2, shape.crestTop, width, shape.crest);
  write(true);
}

// Writes the card from `y` down, or only measures it. Returns where it ends.
function compose(pen, card, y, size, paint) {
  const right = WIDTH - MARGIN;
  const line = (words, font, colour, x = WIDTH / 2, align = "center") => {
    pen.font = font;
    pen.fillStyle = colour;
    pen.textAlign = align;
    if (paint) pen.fillText(words, x, y);
  };
  const wide = (words, font) => {
    pen.font = font;
    return pen.measureText(words).width;
  };
  // Every word is kept.
  const paragraph = (words, px, colour, x, align) => {
    const room = right - (align ? x : MARGIN);
    let row = "";
    const flush = () => {
      y += px * 1.2;
      line(row, text(px), colour, x, align);
    };
    for (const word of words.trim().split(/\s+/)) {
      const longer = row ? `${row} ${word}` : word;
      if (row && wide(longer, text(px)) > room) {
        flush();
        row = word;
      } else row = longer;
    }
    flush();
  };
  const heading = (words, px, colour, weight) => {
    const fitting = Math.min(px, (px * (right - MARGIN)) / wide(words, display(px, weight)));
    y += px * 1.2;
    line(words, display(fitting, weight), colour);
    y += size * 0.2;
  };

  const foil = pen.createLinearGradient(0, y + size, 0, y + size * 3);
  foil.addColorStop(0, "#fff6cf");
  foil.addColorStop(0.5, "#f0cb68");
  foil.addColorStop(1, "#c98f2f");
  heading(card.house, size * 2.4, foil, 700);

  y += size * 0.5;
  heading(card.titles[0], size, GOLD);
  const names = text(Math.max(SMALLEST, size * 0.95), 600);
  const figures = display(Math.max(SMALLEST, size * 0.8));
  const left = MARGIN + 28 + Math.max(...card.matches.map(([house]) => wide(house, names)));
  const room = right - 28 - wide("100 %", figures) - left;
  for (const [house, percent, colour] of card.matches) {
    y += size * 1.2;
    line(house, names, "#efe6d2", MARGIN, "left");
    line(percent, figures, "#efe6d2", right, "right");
    const bar = (width, fill) => {
      pen.fillStyle = fill;
      pen.beginPath();
      pen.roundRect(left, y - size * 0.3 - 9, width, 18, 9);
      if (paint) pen.fill();
    };
    bar(room, "#ffffff24");
    const share = parseInt(percent, 10) / 100;
    if (share) bar(Math.max(18, room * share), colour);
  }

  [card.strengths, card.reasons].forEach((list, i) => {
    y += size * 0.7;
    heading(card.titles[i + 1], size, GOLD);
    for (const words of list) {
      y += size * 0.15;
      pen.fillStyle = GOLD;
      pen.beginPath();
      pen.arc(MARGIN + 8, y + size * 0.9, size * 0.13, 0, 7);
      if (paint) pen.fill();
      paragraph(words, size, "#efe6d2", MARGIN + 40, "left");
    }
  });

  y += size * 0.7;
  heading(card.titles[3], size, GOLD);
  paragraph(card.welcome, size, "#efe6d2");
  y += size * 0.5;
  paragraph(card.notice, Math.max(SMALLEST, size * 0.75), "#c3c9d6");
  return y + 10;
}

// A night sky in the colour of the house, with a glow and stars around the crest and a gold border.
function background(pen, card, height, starry) {
  const fill = (gradient, ...colours) => {
    colours.forEach((colour, i) => gradient.addColorStop(i / (colours.length - 1), colour));
    pen.fillStyle = gradient;
    pen.fillRect(0, 0, WIDTH, height);
  };
  fill(pen.createLinearGradient(0, 0, 0, height), card.shade, "#0d1324", "#070a14");
  pen.globalAlpha = 0.3;
  fill(pen.createRadialGradient(WIDTH / 2, starry * 0.6, 0, WIDTH / 2, starry * 0.6, 620), card.light, "transparent");

  pen.fillStyle = "#fff3d6";
  for (let i = 1; i < 50; i += 1) {
    pen.globalAlpha = 0.15 + (i % 7) / 14;
    pen.fillRect(((i * 0.618) % 1) * WIDTH, ((i * 0.755) % 1) * starry, 2 + (i % 2), 2 + (i % 2));
  }
  pen.globalAlpha = 1;
  pen.strokeStyle = GOLD;
  for (const inset of [28, 40]) {
    pen.lineWidth = 140 / inset - 2;
    pen.strokeRect(inset, inset, WIDTH - 2 * inset, height - 2 * inset);
  }
}
