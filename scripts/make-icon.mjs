// Рисует исходники иконки приложения.
//
// Иконка — это портрет Rusty на оранжевой плитке. Она собирается из тех же
// расчётов формы, что и сам маскот (src/lib/mascot/geometry.ts), поэтому
// болт на иконке и болт в приложении совпадают.
//
// Запуск из корня репозитория:   node scripts/make-icon.mjs
// Потом из исходников делаются файлы всех нужных размеров:
//                                npm run tauri icon src-tauri/icons/source/icon.json
//
// Подробности — в docs/BUILDING.md, раздел «Иконка».

import { mkdirSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { buildThread, facetPath, hexFacets, mix, nutMark } from "../src/lib/mascot/geometry.ts";

const OUT = join(dirname(fileURLToPath(import.meta.url)), "..", "src-tauri", "icons", "source");

// Те же цвета, что в src/lib/mascot/Mascot.svelte.
const C = {
  ink: "#1C222A",
  white: "#FFFFFF",
  steelLight: "#DDE4EB",
  steelDark: "#8190A0",
  groove: "#5D6A79",
  nutLight: "#A6B1BD",
  nutDark: "#4B5663",
  nutTop: "#B9C3CD",
  nutBottom: "#414B57",
  iris: "#E27A2E",
  irisRing: "#B4531C",
  freckle: "#E98B4B",
  mark: "#2C343E",
};

// Контур головки, как в маскоте.
const HEAD =
  "M40,116 V56 Q40,52.5 42.2,50 L54.6,38.3 Q57,36 60.4,36 H179.6 Q183,36 185.4,38.3 " +
  "L197.8,50 Q200,52.5 200,56 V116 Q200,124 192,124 H48 Q40,124 40,116 Z";

const thread = buildThread({ cx: 120, top: 134, start: 146, root: 27, crest: 5, pitch: 14, turns: 6, bottom: 248, tip: 19 });
const headFacets = hexFacets(120, 80, 30);

// Гайка стоит ровно и чуть ниже середины стержня.
const NUT_Y = 186;
const nutFacets = hexFacets(120, 50, 30);
const nutOutline =
  `M70,${NUT_Y - 9} L76,${NUT_Y - 15} H164 L170,${NUT_Y - 9} ` +
  `V${NUT_Y + 9} L164,${NUT_Y + 15} H76 L70,${NUT_Y + 9} Z`;

const LINE = `fill="none" stroke="${C.ink}" stroke-width="2.6" stroke-linejoin="round"`;

/** Один глаз. side: −1 — левый, +1 — правый. */
function eye(side) {
  const ex = 120 + side * 19.5;
  return `
    <g transform="translate(${ex} 84)">
      <g clip-path="url(#eye)">
        <ellipse rx="15.5" ry="17.5" fill="${C.white}"/>
        <ellipse cy="-23" rx="22" ry="13" fill="#C5CFDA" opacity="0.6"/>
        <g transform="translate(${-side * 0.8} 0.4)">
          <circle r="9.8" fill="${C.iris}"/>
          <circle r="9.8" fill="none" stroke="${C.irisRing}" stroke-width="1.6"/>
          <circle r="5.6" fill="${C.ink}"/>
          <circle cx="-3.2" cy="-3.8" r="2.7" fill="${C.white}"/>
          <circle cx="3.4" cy="3.2" r="1.2" fill="${C.white}" opacity="0.85"/>
        </g>
      </g>
      <ellipse rx="15.5" ry="17.5" fill="none" stroke="${C.ink}" stroke-width="2.6"/>
    </g>`;
}

/** Весь Rusty в своих единицах: рисунок 240 на 300, как в приложении. */
function mascot() {
  return `
    <!-- Стержень с резьбой -->
    <g clip-path="url(#shank)">
      <path d="${thread.outline}" fill="url(#shank-fill)"/>
      ${thread.glints.map((d) => `<path d="${d}" fill="url(#glint)"/>`).join("")}
      ${thread.grooves.map((d) => `<path d="${d}" fill="${C.groove}"/>`).join("")}
      <rect x="80" y="134" width="80" height="6" fill="${C.ink}" opacity="0.2"/>
      <rect x="80" y="${NUT_Y + 15}" width="80" height="6" fill="${C.ink}" opacity="0.22"/>
    </g>
    <path d="${thread.outline}" ${LINE}/>

    <!-- Гайка -->
    <g clip-path="url(#nut)">
      <path d="${nutOutline}" fill="${C.nutTop}"/>
      <rect x="60" y="${NUT_Y}" width="120" height="20" fill="${C.nutBottom}"/>
      ${nutFacets
        .map((f) => `<path d="${facetPath(f, NUT_Y - 15, NUT_Y + 15, 6, 1.5, true)}" fill="${mix(C.nutDark, C.nutLight, f.light)}"/>`)
        .join("")}
      <rect x="75" y="${NUT_Y - 7}" width="4" height="14" rx="2" fill="${C.white}" opacity="0.7"/>
    </g>
    <path d="${nutOutline}" ${LINE}/>
    <path d="${nutMark(120, NUT_Y)}" fill="none" stroke="${C.mark}" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" opacity="0.9"/>

    <!-- Фланец -->
    <rect x="54" y="121" width="132" height="14" rx="5" fill="url(#flange-fill)"/>
    <rect x="54" y="121" width="132" height="14" rx="5" ${LINE}/>

    <!-- Головка -->
    <g clip-path="url(#head)">
      <path d="${HEAD}" fill="url(#cone-fill)"/>
      ${headFacets
        .map((f) => `<path d="${facetPath(f, 36, 126, 16, 4)}" fill="${mix(C.steelDark, C.steelLight, Math.pow(f.light, 0.85))}"/>`)
        .join("")}
      <rect x="40" y="117" width="160" height="8" fill="${C.ink}" opacity="0.07"/>
      ${headFacets
        .map((f) => `<path d="M${f.x1},52 Q${(f.x1 + f.x2) / 2},28 ${f.x2},52" fill="none" stroke="${C.white}" stroke-width="1.6" opacity="0.85"/>`)
        .join("")}
      <line x1="80" y1="52" x2="80" y2="124" stroke="${C.white}" stroke-width="1.4" opacity="0.7"/>
      <line x1="160" y1="52" x2="160" y2="124" stroke="${C.ink}" stroke-width="1.4" opacity="0.1"/>
      <rect x="47" y="60" width="6.5" height="34" rx="3.25" fill="${C.white}" opacity="0.9"/>
      <rect x="47" y="99" width="6.5" height="7" rx="3.25" fill="${C.white}" opacity="0.9"/>
    </g>
    <path d="${HEAD}" ${LINE}/>

    <!-- Веснушки, глаза, улыбка -->
    <g fill="${C.freckle}">
      <circle cx="87" cy="108" r="2"/><circle cx="92.5" cy="112.5" r="1.5"/><circle cx="84.5" cy="114" r="1.4"/>
      <circle cx="153" cy="108" r="2"/><circle cx="147.5" cy="112.5" r="1.5"/><circle cx="155.5" cy="114" r="1.4"/>
    </g>
    ${eye(-1)}${eye(1)}
    <path d="M112,108.4 Q120,114.4 128,108.4" fill="none" stroke="${C.ink}" stroke-width="3" stroke-linecap="round"/>`;
}

/** Общие описания: вырезки и плавные заливки. Координаты — в единицах маскота. */
const DEFS = `
    <clipPath id="head"><path d="${HEAD}"/></clipPath>
    <clipPath id="shank"><path d="${thread.outline}"/></clipPath>
    <clipPath id="nut"><path d="${nutOutline}"/></clipPath>
    <clipPath id="eye"><ellipse rx="15.5" ry="17.5"/></clipPath>
    <linearGradient id="shank-fill" gradientUnits="userSpaceOnUse" x1="88" x2="152" y1="0" y2="0">
      <stop offset="0" stop-color="#BAC4CF"/><stop offset="0.24" stop-color="#E6EBF0"/>
      <stop offset="0.55" stop-color="#AAB5C1"/><stop offset="1" stop-color="#7B8998"/>
    </linearGradient>
    <linearGradient id="flange-fill" gradientUnits="userSpaceOnUse" x1="54" x2="186" y1="0" y2="0">
      <stop offset="0" stop-color="#B4BEC9"/><stop offset="0.22" stop-color="#DAE0E7"/>
      <stop offset="0.55" stop-color="#A3AFBC"/><stop offset="1" stop-color="#6F7D8C"/>
    </linearGradient>
    <linearGradient id="cone-fill" gradientUnits="userSpaceOnUse" x1="40" x2="200" y1="0" y2="0">
      <stop offset="0" stop-color="#E9EEF2"/><stop offset="0.26" stop-color="#FCFDFE"/>
      <stop offset="0.6" stop-color="#D3DAE2"/><stop offset="1" stop-color="#97A4B2"/>
    </linearGradient>
    <linearGradient id="glint" gradientUnits="userSpaceOnUse" x1="86" x2="154" y1="0" y2="0">
      <stop offset="0" stop-color="#FFFFFF" stop-opacity="0.35"/><stop offset="0.22" stop-color="#FFFFFF" stop-opacity="1"/>
      <stop offset="0.72" stop-color="#FFFFFF" stop-opacity="0"/>
    </linearGradient>
    <linearGradient id="tile-fill" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0" stop-color="#EB7A3C"/><stop offset="1" stop-color="#BC4813"/>
    </linearGradient>
    <radialGradient id="tile-glow" gradientUnits="userSpaceOnUse" cx="512" cy="380" r="620">
      <stop offset="0" stop-color="#FFFFFF" stop-opacity="0.2"/><stop offset="1" stop-color="#FFFFFF" stop-opacity="0"/>
    </radialGradient>`;

/** Оранжевый фон плитки. */
const BACKGROUND = `
    <rect width="1024" height="1024" fill="url(#tile-fill)"/>
    <rect width="1024" height="1024" fill="url(#tile-glow)"/>`;

/** Оборачивает содержимое в файл SVG размером 1024 на 1024. */
const svg = (body) =>
  `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1024 1024" width="1024" height="1024">\n  <defs>${DEFS}\n  </defs>${body}\n</svg>\n`;

// Портрет: головка занимает около 70 % ширины, резьба уходит за нижний край.
const SCALE = 4.4;
const place = (scale, top) => `translate(${512 - 120 * scale} ${top - 36 * scale}) scale(${scale})`;

// 1. Обычная иконка: плитка со скруглёнными углами.
const icon = svg(`
  <clipPath id="tile"><rect width="1024" height="1024" rx="232"/></clipPath>
  <g clip-path="url(#tile)">${BACKGROUND}
    <g transform="${place(SCALE, 178)}">${mascot()}
    </g>
  </g>`);

// 2. Android рисует иконку из двух слоёв и сам обрезает её по своей форме: где-то это
//    круг, где-то квадрат со скруглениями. Видна только середина, две трети по ширине
//    и высоте (683 из 1024). Чтобы круг не срезал углы головки, она занимает 60 %
//    ширины видимой части и стоит чуть выше середины.
const VISIBLE = (1024 * 2) / 3;
const foreground = svg(`
  <g transform="${place((0.6 * VISIBLE) / 160, 512 - 0.28 * VISIBLE)}">${mascot()}
  </g>`);
const background = svg(BACKGROUND);

// 3. Описание для команды «tauri icon»: какой файл для чего.
const manifest = {
  default: "icon.svg",
  android_fg: "icon-android-fg.svg",
  android_bg: "icon-android-bg.svg",
  android_fg_scale: 85,
};

mkdirSync(OUT, { recursive: true });
writeFileSync(join(OUT, "icon.svg"), icon);
writeFileSync(join(OUT, "icon-android-fg.svg"), foreground);
writeFileSync(join(OUT, "icon-android-bg.svg"), background);
writeFileSync(join(OUT, "icon.json"), JSON.stringify(manifest, null, 2) + "\n");
console.log(`Исходники иконки записаны в ${OUT}`);
