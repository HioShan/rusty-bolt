<script lang="ts" module>
  // Блок module выполняется один раз на весь файл.

  // Сколько значков уже нарисовано. Нужно для имён заливок: имена (id) внутри
  // рисунков общие на всю страницу, и у каждого значка они должны быть свои.
  let drawn = 0;

  /** Знак в середине значка — «клеймо». */
  type Mark = "turn" | "braces" | "check" | "fast" | "wrench" | "number" | "glint" | "flag" | "window" | "dot";

  /** Какой знак у достижения с именем `id` и какая на нём надпись, если знак — число. */
  function markOf(id: string): { mark: Mark; text: string } {
    // Серия дней: «streak-7» — на значке число дней.
    if (id.startsWith("streak-")) return { mark: "number", text: id.slice("streak-".length) };
    // Пройденный сезон: флажок.
    if (id.startsWith("season-")) return { mark: "flag", text: "" };
    // Мини-проект сезона: окно программы.
    if (id.startsWith("project-")) return { mark: "window", text: "" };
    const marks: Record<string, Mark> = {
      "first-lesson": "turn",
      "own-code": "braces",
      "clean-run": "check",
      "two-a-day": "fast",
      again: "wrench",
      comeback: "glint",
    };
    // У достижения, для которого знак ещё не нарисован, в середине точка.
    return { mark: marks[id] ?? "dot", text: "" };
  }
</script>

<script lang="ts">
  // Значок достижения: головка болта, вид сверху. На настоящих болтах на
  // головке выбито клеймо — здесь в середине знак достижения.
  //
  // Полученный значок — стальной, с оранжевой эмалью в середине. Не полученный —
  // плоский и серый: видно, что он есть, но ещё не твой.
  //
  // Пример:  <Badge id="first-lesson" />
  //          <Badge id="streak-7" earned={false} size="2.5rem" />

  interface Props {
    /** Имя достижения из content/<язык>/achievements.toml. */
    id: string;
    /** Получено ли достижение. */
    earned?: boolean;
    /** Сторона значка. По умолчанию 4rem: значок растёт вместе с текстом. */
    size?: string;
  }

  let { id, earned = true, size = "4rem" }: Props = $props();

  // Номер этого значка на странице: из него получаются имена заливок.
  const uid = `badge-${drawn++}`;
  const sign = $derived(markOf(id));

  // Шестиугольник головки: шесть углов на окружности радиуса 46, первый — сверху.
  const CORNERS = [-90, -30, 30, 90, 150, 210].map((degrees) => point(46, degrees));
  // Середины сторон: между соседними углами.
  const MIDDLES = [-60, 0, 60, 120, 180, 240].map((degrees) => point(46 * Math.cos(Math.PI / 6), degrees));
  // Тон каждой из шести граней-фасок. Свет падает сверху слева, поэтому
  // верхние левые грани светлее, нижние правые — темнее. Порядок как у углов.
  const TONES = ["#DDE4EB", "#A6B1BD", "#6F7D8C", "#8190A0", "#B4BFCA", "#EEF2F6"];

  /** Точка на окружности радиуса `radius` под углом `degrees` (0 — справа, 90 — снизу). */
  function point(radius: number, degrees: number): [number, number] {
    const angle = (degrees * Math.PI) / 180;
    return [radius * Math.cos(angle), radius * Math.sin(angle)];
  }

  /** Записывает точки через запятую и пробел — так их понимает SVG. */
  function list(points: [number, number][]): string {
    return points.map(([x, y]) => `${x.toFixed(2)},${y.toFixed(2)}`).join(" ");
  }

  const outline = list(CORNERS);
  // Шесть граней: от центра к середине стороны, к углу и к середине следующей стороны.
  const facets = CORNERS.map((corner, index) => list([[0, 0], MIDDLES[(index + 5) % 6], corner, MIDDLES[index]]));
</script>

<svg class="badge" class:earned viewBox="-50 -50 100 100" style:width={size} style:height={size} aria-hidden="true">
  {#if earned}
    <defs>
      <!-- Плоская верхушка головки: гладкая сталь, светлее сверху слева. -->
      <linearGradient id="{uid}-top" x1="0.15" y1="0.1" x2="0.85" y2="0.95">
        <stop offset="0" stop-color="#FCFDFE" />
        <stop offset="0.45" stop-color="#D3DAE2" />
        <stop offset="1" stop-color="#97A4B2" />
      </linearGradient>
      <!-- Эмаль в середине: оранжевая, как глаза Rusty. -->
      <linearGradient id="{uid}-enamel" x1="0.2" y1="0.05" x2="0.8" y2="1">
        <stop offset="0" stop-color="#F3A251" />
        <stop offset="0.5" stop-color="#E27A2E" />
        <stop offset="1" stop-color="#B4531C" />
      </linearGradient>
    </defs>

    <!-- Грани-фаски: каждая своим ровным тоном. -->
    {#each facets as facet, index (index)}
      <polygon points={facet} fill={TONES[index]} />
    {/each}
    <polygon class="ink" points={outline} fill="none" stroke-width="3.5" />

    <!-- Верхушка головки и углубление с эмалью. -->
    <circle r="36.5" fill="url(#{uid}-top)" stroke="#5D6A79" stroke-width="1.2" />
    <circle class="ink" r="27" fill="url(#{uid}-enamel)" stroke-width="2.6" />
    <!-- Блик на эмали. -->
    <path d="M-20.5,-6.5 A21.5 21.5 0 0 1 -4,-21.2" fill="none" stroke="#FFFFFF" stroke-width="2.6" stroke-linecap="round" opacity="0.55" />

    <!-- Знак: сначала его тень, потом он сам. Так знак выглядит выбитым в эмали. -->
    <g class="mark shade" transform="translate(0 1.6)">{@render mark()}</g>
    <g class="mark">{@render mark()}</g>
  {:else}
    <polygon class="blank" points={outline} stroke-width="3" />
    <circle class="blank hole" r="27" stroke-width="2.4" />
    <g class="mark">{@render mark()}</g>
  {/if}
</svg>

<!-- Знак в середине значка. Нарисован один раз, а показывается дважды: тень и сам знак. -->
{#snippet mark()}
  {#if sign.mark === "turn"}
    <!-- Один оборот: стрелка по кругу. -->
    <path class="line" d="M8.03,-9.58 A12.5 12.5 0 1 1 -8.03,-9.58" stroke-width="5.2" />
    <polygon class="solid edge" points="-1.9,-14.7 -4.6,-3.9 -13.2,-13.9" />
  {:else if sign.mark === "braces"}
    <!-- Фигурные скобки: в них живёт код. -->
    <path class="line" d="M-5,-14 Q-10.5,-14 -10.5,-9 L-10.5,-4.5 Q-10.5,0 -15,0 Q-10.5,0 -10.5,4.5 L-10.5,9 Q-10.5,14 -5,14" stroke-width="4.4" />
    <path class="line" d="M5,-14 Q10.5,-14 10.5,-9 L10.5,-4.5 Q10.5,0 15,0 Q10.5,0 10.5,4.5 L10.5,9 Q10.5,14 5,14" stroke-width="4.4" />
  {:else if sign.mark === "check"}
    <path class="line" d="M-12.5,0.5 L-4.5,8.5 L12.5,-9" stroke-width="6" />
  {:else if sign.mark === "fast"}
    <!-- Две стрелки подряд: «быстрее». -->
    <path class="line" d="M-11.5,-10 L-1.5,0 L-11.5,10 M1.5,-10 L11.5,0 L1.5,10" stroke-width="5.4" />
  {:else if sign.mark === "wrench"}
    <!-- Гаечный ключ: рукоятка и зев. Нарисован стоя и повёрнут набок. -->
    <g transform="rotate(42) translate(0 2)">
      <rect class="solid" x="-3.4" y="-6" width="6.8" height="23" rx="3.4" />
      <path class="solid" d="M-3.5,-18.25 A8.5 8.5 0 1 0 3.5,-18.25 L3.5,-10.2 L-3.5,-10.2 Z" />
    </g>
  {:else if sign.mark === "number"}
    <!-- Число дней. Трёхзначное число мельче, чтобы поместилось. -->
    <text class="solid digits" y="0" dy="0.35em" font-size={sign.text.length > 2 ? 17 : sign.text.length === 2 ? 24 : 31}>{sign.text}</text>
  {:else if sign.mark === "glint"}
    <!-- Блёстки: такие же вспыхивают вокруг Rusty, когда с него сходит ржавчина. -->
    <path class="solid" transform="translate(-3 3)" d="M0,-15.5 Q2.6,-2.6 15.5,0 Q2.6,2.6 0,15.5 Q-2.6,2.6 -15.5,0 Q-2.6,-2.6 0,-15.5 Z" />
    <path class="solid" transform="translate(11.5 -11.5)" d="M0,-6.5 Q1.2,-1.2 6.5,0 Q1.2,1.2 0,6.5 Q-1.2,1.2 -6.5,0 Q-1.2,-1.2 0,-6.5 Z" />
  {:else if sign.mark === "flag"}
    <!-- Флажок на финише. -->
    <path class="line" d="M-9.5,-14.5 L-9.5,15.5" stroke-width="4.6" />
    <path class="solid edge" d="M-8,-13.5 L12.5,-13.5 L7,-6 L12.5,1.5 L-8,1.5 Z" />
  {:else if sign.mark === "window"}
    <!-- Окно программы со строкой, в которую набирают команды. -->
    <rect class="line" x="-14.5" y="-11.5" width="29" height="23" rx="3.5" stroke-width="3.8" />
    <path class="line" d="M-8,-4 L-3,0.5 L-8,5 M1,5.5 L8,5.5" stroke-width="3.4" />
  {:else}
    <circle class="solid" r="6" />
  {/if}
{/snippet}

<style>
  .badge {
    /* Значок не сжимается, когда рядом длинный текст. */
    flex: none;
    display: block;
    overflow: visible;
  }

  /* Тёмный контур — такой же, как у Rusty. */
  .ink {
    stroke: #1c222a;
    stroke-linejoin: round;
  }

  /* --- Знак ---------------------------------------------------------------- */

  /* Знак белый; его цвет задан один раз здесь, а фигуры берут его как currentColor. */
  .mark {
    color: #ffffff;
  }

  /* Тень знака: тёмно-ржавая, чуть ниже самого знака. */
  .mark.shade {
    color: #7a3214;
    opacity: 0.45;
  }

  .line {
    fill: none;
    stroke: currentColor;
    stroke-linecap: round;
    stroke-linejoin: round;
  }

  .solid {
    fill: currentColor;
  }

  /* Залитая фигура со скруглёнными углами: обводка того же цвета их сглаживает. */
  .solid.edge {
    stroke: currentColor;
    stroke-width: 2.4;
    stroke-linejoin: round;
  }

  .digits {
    font-family: inherit;
    font-weight: 800;
    text-anchor: middle;
    /* Все цифры одной ширины: «30» стоит ровно по центру. */
    font-variant-numeric: tabular-nums;
  }

  /* --- Не полученный значок ------------------------------------------------ */

  .blank {
    fill: var(--panel);
    /* Контур чуть темнее обычных линий приложения: иначе на белом фоне значок теряется. */
    stroke: color-mix(in srgb, var(--muted) 38%, var(--line));
    stroke-linejoin: round;
  }

  .blank.hole {
    fill: var(--bg);
  }

  .badge:not(.earned) .mark {
    color: var(--muted);
    opacity: 0.6;
  }
</style>
