// Геометрия маскота. Здесь только расчёты: функции получают числа
// и возвращают координаты и строки для рисования. Самого рисования тут нет.

/** Ограничивает число рамками [min, max]. */
export function clamp(value: number, min = 0, max = 1): number {
  return Math.min(max, Math.max(min, value));
}

/** Плавный переход от 0 к 1, пока value идёт от from до to. */
export function smooth(from: number, to: number, value: number): number {
  const t = clamp((value - from) / (to - from));
  return t * t * (3 - 2 * t);
}

/** Смешивает два цвета вида "#rrggbb". При t = 0 получится a, при t = 1 — b. */
export function mix(a: string, b: string, t: number): string {
  const k = clamp(t);
  const pa = [1, 3, 5].map((i) => parseInt(a.slice(i, i + 2), 16));
  const pb = [1, 3, 5].map((i) => parseInt(b.slice(i, i + 2), 16));
  const c = pa.map((v, i) => Math.round(v + (pb[i] - v) * k));
  return `rgb(${c[0]} ${c[1]} ${c[2]})`;
}

/** Одна видимая грань шестигранника: от x1 до x2, light — насколько она освещена (0..1). */
export interface Facet {
  x1: number;
  x2: number;
  light: number;
}

/**
 * Видимые грани шестигранной призмы, если смотреть на неё сбоку.
 *
 * Головка болта и гайка — шестигранники. Сбоку видно две или три грани,
 * и при повороте вокруг оси они «переезжают» слева направо. Функция честно
 * считает это по углу поворота, поэтому гайку можно вращать.
 *
 * @param cx      центр по горизонтали
 * @param radius  расстояние от оси до ребра
 * @param turnDeg угол поворота вокруг оси в градусах
 */
export function hexFacets(cx: number, radius: number, turnDeg: number): Facet[] {
  const rad = (deg: number) => (deg * Math.PI) / 180;
  const facets: Facet[] = [];

  for (let k = 0; k < 6; k++) {
    // Направление, в которое «смотрит» грань.
    const normal = rad(turnDeg + 60 * k + 30);
    // Грани, отвернувшиеся от зрителя, не рисуем.
    if (Math.cos(normal) <= 0.001) continue;

    const xa = cx + radius * Math.sin(rad(turnDeg + 60 * k));
    const xb = cx + radius * Math.sin(rad(turnDeg + 60 * (k + 1)));
    // Свет падает слева сверху и немного спереди.
    const light = clamp(Math.sin(normal) * -0.62 + Math.cos(normal) * 0.78);

    facets.push({ x1: Math.min(xa, xb), x2: Math.max(xa, xb), light });
  }

  return facets.sort((p, q) => p.x1 - q.x1);
}

/**
 * Контур одной грани с фаской.
 *
 * У настоящего болта верх головки срезан конусом. Из-за этого верхний край
 * каждой грани на чертеже — дуга: самая высокая точка в середине грани,
 * самые низкие — на рёбрах. У гайки такие дуги и сверху, и снизу.
 *
 * @param corner насколько рёбра ниже верха (высота фаски)
 * @param apex   насколько середина дуги ниже верха
 */
export function facetPath(
  f: Facet,
  top: number,
  bottom: number,
  corner: number,
  apex: number,
  chamferBottom = false,
): string {
  const mid = (f.x1 + f.x2) / 2;
  // Опорная точка кривой подобрана так, чтобы вершина дуги была на высоте apex.
  const up = top + 2 * apex - corner;
  let d = `M${f.x1},${top + corner} Q${mid},${up} ${f.x2},${top + corner}`;

  if (chamferBottom) {
    const down = bottom - 2 * apex + corner;
    d += ` L${f.x2},${bottom - corner} Q${mid},${down} ${f.x1},${bottom - corner} Z`;
  } else {
    d += ` L${f.x2},${bottom} L${f.x1},${bottom} Z`;
  }
  return d;
}

/** Параметры стержня с резьбой. Все размеры — в единицах рисунка. */
export interface ThreadSpec {
  /** Центр по горизонтали. */
  cx: number;
  /** Где стержень выходит из-под головки. */
  top: number;
  /** Где начинается первый виток. */
  start: number;
  /** Половина ширины стержня по впадинам резьбы. */
  root: number;
  /** Насколько гребень витка выступает наружу. */
  crest: number;
  /** Шаг резьбы: расстояние между соседними витками. */
  pitch: number;
  /** Число витков. */
  turns: number;
  /** Нижняя точка болта. */
  bottom: number;
  /** Половина ширины торца. */
  tip: number;
}

export interface Thread {
  /** Внешний контур стержня. */
  outline: string;
  /** Канавки между витками, сверху вниз. */
  grooves: string[];
  /** Светлые блики на гребнях витков. */
  glints: string[];
  /** Контур конца болта ниже последнего витка. */
  end: string;
}

/**
 * Строит стержень с резьбой.
 *
 * Резьба — это винтовая линия. Сбоку она выглядит как ряд наклонных полос,
 * а край стержня — как ряд выступов. Справа выступы сдвинуты на полшага
 * относительно левых: так и получается ощущение, что линия идёт по спирали.
 */
export function buildThread(s: ThreadSpec): Thread {
  const left = s.cx - s.root;
  const right = s.cx + s.root;
  const half = s.pitch / 2;
  const bulge = s.crest * 2;

  // Левый край: прямой участок под головкой, затем выступы витков.
  let outline = `M${left},${s.top} L${left},${s.start}`;
  for (let k = 0; k < s.turns; k++) {
    const y = s.start + k * s.pitch;
    outline += ` Q${left - bulge},${y + half} ${left},${y + s.pitch}`;
  }
  const leftEnd = s.start + s.turns * s.pitch;
  const rightEnd = leftEnd - half;

  // Торец со скруглёнными углами.
  outline +=
    ` L${s.cx - s.tip},${s.bottom - 3} Q${s.cx - s.tip + 1},${s.bottom} ${s.cx - s.tip + 5},${s.bottom}` +
    ` L${s.cx + s.tip - 5},${s.bottom} Q${s.cx + s.tip - 1},${s.bottom} ${s.cx + s.tip},${s.bottom - 3}` +
    ` L${right},${rightEnd}`;

  // Правый край, снизу вверх. Он на полшага выше левого.
  for (let k = s.turns - 1; k >= 0; k--) {
    const y = s.start + k * s.pitch - half;
    outline += ` Q${right + bulge},${y + half} ${right},${y}`;
  }
  outline += ` L${right},${s.top} Z`;

  // Наклон витка: на ширине стержня линия поднимается на полшага.
  const slope = half / (2 * s.root);
  const pad = bulge + 4;
  const x1 = left - pad;
  const x2 = right + pad;
  const band = (y: number, offset: number, thickness: number) => {
    const yl = y + pad * slope + offset;
    const yr = y - half - pad * slope + offset;
    return `M${x1},${yl - thickness / 2} L${x2},${yr - thickness / 2} L${x2},${yr + thickness / 2} L${x1},${yl + thickness / 2} Z`;
  };

  const grooves: string[] = [];
  const glints: string[] = [];
  for (let k = 0; k <= s.turns; k++) {
    const y = s.start + k * s.pitch;
    grooves.push(band(y, 0, s.pitch * 0.34));
    if (k < s.turns) glints.push(band(y, s.pitch * 0.3, 1.5));
  }

  // Конец болта: всё, что ниже последней канавки.
  const yl = leftEnd + pad * slope;
  const yr = rightEnd - pad * slope;
  const end = `M${x1},${yl} L${x2},${yr} L${x2},${s.bottom + 4} L${x1},${s.bottom + 4} Z`;

  return { outline, grooves, glints, end };
}

/**
 * Клеймо «.rs» на гайке — так оканчиваются имена файлов с кодом на Rust.
 *
 * Буквы нарисованы линиями, а не шрифтом: шрифты на телефоне и на компьютере
 * разные, а клеймо должно выглядеть везде одинаково.
 *
 * @param cx центр клейма по горизонтали
 * @param cy центр клейма по вертикали
 */
export function nutMark(cx: number, cy: number): string {
  const x = (dx: number) => cx + dx;
  const y = (dy: number) => cy + dy;
  // Точка.
  const dot = `M${x(-10)},${y(3.4)} v0.2`;
  // Буква r: ножка и плечо.
  const r = `M${x(-4)},${y(-3.4)} V${y(3.6)} M${x(-4)},${y(-0.4)} Q${x(-3)},${y(-3.7)} ${x(1.2)},${y(-3.2)}`;
  // Буква s: две дуги, соединённые наклонной чертой.
  const letterS =
    `M${x(10.2)},${y(-2.3)} Q${x(7.6)},${y(-4.3)} ${x(5.4)},${y(-3)} Q${x(3.6)},${y(-1.5)} ${x(5.8)},${y(-0.3)}` +
    ` L${x(8.6)},${y(0.9)} Q${x(10.8)},${y(2.2)} ${x(9)},${y(3.5)} Q${x(6.6)},${y(4.7)} ${x(3.8)},${y(2.7)}`;
  return `${dot} ${r} ${letterS}`;
}
