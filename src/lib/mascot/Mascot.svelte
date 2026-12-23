<script lang="ts">
  // Rusty — маскот приложения: стальной болт с гайкой.
  //
  // Он целиком нарисован кодом. Настроение (mood) задаёт выражение лица и позу,
  // уровень ржавчины (rust) — насколько он запущен: 0 — блестит, 3 — совсем ржавый.
  //
  // Пример:  <Mascot mood="happy" rust={1} size={160} />
  import { untrack } from "svelte";
  import { Spring, Tween } from "svelte/motion";
  import { cubicIn, cubicOut } from "svelte/easing";
  import Hat from "./Hat.svelte";
  import { activeHat, festiveHat, type Hat as HatName } from "./calendar";
  import { moodName } from "$lib/language";
  import { lessMotion, settings } from "$lib/settings.svelte";
  import { buildThread, clamp, facetPath, hexFacets, mix, nutMark, smooth } from "./geometry";
  import { MOODS, type Mood, type Pose } from "./moods";

  interface Props {
    /** Настроение. */
    mood?: Mood;
    hat?: HatName;
    everyday?: HatName;
    /** Уровень ржавчины от 0 до 3, можно дробный. */
    rust?: number;
    /** Ширина в пикселях. Высота подбирается сама. */
    size?: number;
    /** Выключить, чтобы маскот стоял неподвижно. */
    animated?: boolean;
  }

  let { hat, everyday = "none", mood = "idle", rust = 0, size = 200, animated = true }: Props = $props();

  // У явной примерки в гардеробе и на витрине приоритет над календарём.
  const outfit = $derived(hat ?? activeHat(everyday, settings.festive, $festiveHat));

  // Палитра. Сталь холодная, серо-голубая; ржавчина и глаза — тёплые оранжевые.
  const C = {
    ink: "#1C222A",
    white: "#FFFFFF",
    steelLight: "#DDE4EB",
    steelDark: "#8190A0",
    chamferShade: "#B4BFCA",
    flange: "#9AA7B5",
    shank: "#AEB9C5",
    groove: "#5D6A79",
    nutLight: "#A6B1BD",
    nutDark: "#4B5663",
    nutTop: "#B9C3CD",
    nutBottom: "#414B57",
    lid: "#B3BECA",
    iris: "#E27A2E",
    irisRing: "#B4531C",
    spark: "#F3A251",
    rust300: "#E98B4B",
    rust400: "#CF632A",
    rust500: "#A9481C",
    rust600: "#7A3214",
    web: "#8B98A7",
  };

  // Номер экземпляра: у каждого маскота на странице свои имена вырезок.
  const uid = `rusty-${Math.random().toString(36).slice(2, 9)}`;

  // Контур головки: шестигранник сбоку со срезанными (фаска) верхними углами.
  const HEAD =
    "M40,116 V56 Q40,52.5 42.2,50 L54.6,38.3 Q57,36 60.4,36 H179.6 Q183,36 185.4,38.3 " +
    "L197.8,50 Q200,52.5 200,56 V116 Q200,124 192,124 H48 Q40,124 40,116 Z";

  // Грани головки не меняются, считаем их один раз.
  const headFacets = hexFacets(120, 80, 30);

  // Стержень с резьбой.
  const THREAD = { cx: 120, top: 134, start: 146, root: 27, crest: 5, pitch: 14, turns: 6, bottom: 248, tip: 19 };
  const thread = buildThread(THREAD);

  // Блёстки: четырёхконечная звезда нужного размера.
  const star = (s: number) =>
    `M0,${-s} Q${s * 0.16},${-s * 0.16} ${s},0 Q${s * 0.16},${s * 0.16} 0,${s} ` +
    `Q${-s * 0.16},${s * 0.16} ${-s},0 Q${-s * 0.16},${-s * 0.16} 0,${-s} Z`;

  // --- Движение -------------------------------------------------------------

  // Уважаем настройку «меньше движения» — и в приложении, и в системе.
  const lively = $derived(animated && !lessMotion());

  // Поза плавно, с лёгкой пружинкой, идёт к позе текущего настроения.
  const pose = new Spring<Pose>({ ...MOODS[untrack(() => mood)] }, { stiffness: 0.11, damping: 0.4 });
  // Ржавчина появляется и сходит постепенно.
  const rustNow = new Tween(untrack(() => rust), { duration: 700, easing: cubicOut });
  // Моргание: 1 — веки там, где им положено по настроению, 0 — сомкнуты.
  const blink = new Tween(1, { duration: 80 });
  // Идёт ли моргание прямо сейчас: второе поверх первого не начинаем.
  let blinking = false;

  /** Ждёт указанное число миллисекунд. */
  const pause = (ms: number) => new Promise((done) => setTimeout(done, ms));

  // Поворот гайки вокруг оси, в градусах.
  let turn = $state(30);
  let spinSpeed = 0;
  let frame = 0;
  let lastTime = 0;

  // Группа, которая подпрыгивает.
  let hopper: SVGGElement | undefined = $state();
  let jump: Animation | undefined;
  let headwear: Hat | undefined = $state();

  /** Прыжок со сжатием перед толчком и при приземлении. */
  function hop(height: number, duration = 560) {
    if (!hopper) return;
    jump?.cancel();
    headwear?.bounce(duration, height / 26);
    jump = hopper.animate(
      [
        { transform: "translateY(0px) scale(1, 1)", easing: "cubic-bezier(.3,0,.6,1)" },
        { transform: "translateY(0px) scale(1.05, 0.93)", offset: 0.14, easing: "cubic-bezier(.2,.8,.4,1)" },
        { transform: `translateY(${-height}px) scale(0.97, 1.05)`, offset: 0.5, easing: "cubic-bezier(.6,0,.9,.4)" },
        { transform: "translateY(0px) scale(1.06, 0.92)", offset: 0.8, easing: "ease-out" },
        { transform: "translateY(0px) scale(1, 1)" },
      ],
      { duration },
    );
  }

  /**
   * Моргнуть прямо сейчас. Rusty и сам моргает время от времени, но экран может
   * попросить об этом отдельно:  <Mascot bind:this={rusty} />,  затем  rusty.blinkNow().
   */
  export async function blinkNow() {
    if (!lively || blinking || pose.current.eyeOpen <= 0.5) return;
    blinking = true;
    // Как у живых глаз: веко падает быстро, миг держится закрытым и мягко поднимается.
    await blink.set(0, { duration: 85, easing: cubicIn });
    await pause(50);
    await blink.set(1, { duration: 210, easing: cubicOut });
    blinking = false;
  }

  /** Раскручивает гайку. Без толчка просто запускает расчёт движения. */
  function spin(push = 0) {
    spinSpeed += push;
    if (!frame) {
      lastTime = 0;
      frame = requestAnimationFrame(step);
    }
  }

  /** Один шаг вращения гайки. Вызывается перед каждой отрисовкой кадра. */
  function step(time: number) {
    const dt = lastTime ? Math.min(0.05, (time - lastTime) / 1000) : 0.016;
    lastTime = time;
    const pondering = mood === "thinking" && lively;

    if (pondering) {
      // Пока маскот думает, гайка неторопливо крутится.
      spinSpeed += (46 - spinSpeed) * Math.min(1, dt * 3);
      turn += spinSpeed * dt;
    } else if (Math.abs(spinSpeed) > 50) {
      // После толчка гайка постепенно теряет скорость.
      spinSpeed *= Math.exp(-dt * 2.3);
      turn += spinSpeed * dt;
    } else {
      // В конце она доворачивается до ровного положения и останавливается.
      spinSpeed = 0;
      const rest = Math.ceil((turn - 30) / 60 - 0.001) * 60 + 30;
      turn += (rest - turn) * Math.min(1, dt * 9);
      if (Math.abs(rest - turn) < 0.15) {
        turn = 30;
        frame = 0;
        return;
      }
    }
    frame = requestAnimationFrame(step);
  }

  // Смена настроения.
  let previous: Mood | null = null;
  $effect(() => {
    const next = mood;
    const live = lively;
    untrack(() => {
      const first = previous === null;
      pose.set({ ...MOODS[next] }, { instant: first || !live });
      if (!first && previous !== next && live) {
        if (next === "happy") {
          hop(26);
          spin(1250);
        } else if (next === "proud") {
          hop(12);
          spin(900);
        } else if (next === "surprised") {
          hop(15, 380);
        }
      }
      if (next === "thinking" && live) spin();
      if (next === "adjust" && live) spin(340);
      previous = next;
    });
  });

  // Смена уровня ржавчины.
  $effect(() => {
    const level = clamp(rust, 0, 3);
    const live = lively;
    untrack(() => rustNow.set(level, { duration: live ? 700 : 0 }));
  });

  $effect(() => {
    if (!lively) return;
    let mounted = true;
    // Время от времени Rusty моргает.
    let timer: ReturnType<typeof setTimeout>;
    const planBlink = () => {
      timer = setTimeout(
        async () => {
          await blinkNow();
          if (!mounted) return;
          // Изредка он моргает дважды подряд.
          if (Math.random() < 0.18) {
            await pause(120);
            await blinkNow();
          }
          if (mounted) planBlink();
        },
        2200 + Math.random() * 3400,
      );
    };
    planBlink();

    return () => {
      mounted = false;
      jump?.cancel();
      headwear?.stop();
      clearTimeout(timer);
      cancelAnimationFrame(frame);
      frame = 0;
      spinSpeed = 0;
      turn = 30;
    };
  });

  // --- Что рисовать прямо сейчас ---------------------------------------------

  const p = $derived(pose.current);
  const r = $derived(rustNow.current);

  // Насколько заметны блеск и каждая «ступень» ржавчины.
  const shine = $derived(1 - smooth(0.3, 1.3, r));
  const sparkle = $derived(1 - smooth(0.1, 0.8, r));
  const rust1 = $derived(smooth(0.4, 1.1, r));
  const rust2 = $derived(smooth(1.2, 2.1, r));
  const rust3 = $derived(smooth(2.2, 3, r));

  // Гайка.
  const nutY = $derived(163 + clamp(p.nut, -0.05, 1.05) * 52);
  const nutFacets = $derived(hexFacets(120, 50, turn));
  const nutLeft = $derived(nutFacets[0].x1);
  const nutRight = $derived(nutFacets[nutFacets.length - 1].x2);
  const nutOutline = $derived(
    `M${nutLeft},${nutY - 9} L${nutLeft + 6},${nutY - 15} H${nutRight - 6} L${nutRight},${nutY - 9} ` +
      `V${nutY + 9} L${nutRight - 6},${nutY + 15} H${nutLeft + 6} L${nutLeft},${nutY + 9} Z`,
  );
  // Клеймо на гайке видно, только когда гайка стоит ровно.
  const markShown = $derived(1 - smooth(0, 6, Math.abs(turn - 30)));

  // Глаза.
  const eyeOpen = $derived(clamp(p.eyeOpen, 0, 1.3));
  const eyeShown = $derived(smooth(0.1, 0.3, eyeOpen));
  // Насколько веки сомкнуты морганием: 0 — нет, 1 — полностью.
  const shut = $derived(lively ? 1 - blink.current : 0);
  // Очень ржавый Rusty смотрит устало: веки чуть опущены.
  const droop = $derived(rust3 * 0.16);

  // Признаки отдельных настроений: «думает» и «спит».
  const pondering = $derived(mood === "thinking" ? clamp(p.mouthShift / 5) : 0);
  const asleep = $derived(clamp((-p.closedCurve - 0.5) * 2) * (1 - clamp(p.eyeOpen * 4)));

  // Канавки резьбы ржавеют снизу вверх.
  const grooveColor = (k: number) => {
    const fromBottom = THREAD.turns - k;
    return mix(C.groove, C.rust600, smooth(0, 0.5, r - 0.45 - fromBottom * 0.55));
  };

  const mouthX = $derived(120 + p.mouthShift);
  const curveMouth = $derived(1 - Math.max(clamp(p.mouthOpen), clamp(p.mouthO * 2.5)));
</script>

{#snippet eye(side: number, lid: number)}
  {@const ex = 120 + side * 19.5}
  {@const ey = 84}
  {@const wink = smooth(.65, .95, lid)}
  <!-- Где край верхнего века, когда Rusty не моргает -->
  {@const rest = -17.5 + clamp(lid + droop) * 35}
  <!-- Линия, на которой веки встречаются при моргании: чуть ниже середины глаза -->
  {@const meet = Math.max(rest, 6)}
  <!-- Края верхнего и нижнего века сейчас -->
  {@const upper = rest + (meet - rest) * shut}
  {@const lower = 19 + (meet - 19) * shut}
  <!-- Закрываясь, край века мягко прогибается вниз, по форме глаза -->
  {@const sag = 7 * shut}
  <!-- Открытый глаз. Сам глаз при моргании не сплющивается: его прикрывают веки. -->
  <g transform="translate({ex} {ey}) scale(1 {Math.max(eyeOpen, 0.1) * (1 - 0.05 * shut)})" opacity={eyeShown * (1 - wink)}>
    <g clip-path="url(#{uid}-eye)">
      <ellipse rx="15.5" ry="17.5" fill={C.white} />
      <!-- Лёгкая тень от века в верхней части глаза -->
      <ellipse cy="-23" rx="22" ry="13" fill="#C5CFDA" opacity="0.6" />
      <g transform="translate({p.pupilX * 4.4 - side * 0.8} {p.pupilY * 5})">
        <circle r="9.8" fill={C.iris} />
        <circle r="9.8" fill="none" stroke={C.irisRing} stroke-width="1.6" />
        <circle r={5.6 * p.pupilSize} fill={C.ink} />
        <circle cx="-3.2" cy="-3.8" r="2.7" fill={C.white} />
        <circle cx="3.4" cy="3.2" r="1.2" fill={C.white} opacity="0.85" />
      </g>
      <!-- Нижнее веко: поднимается только при моргании -->
      <path d="M-34,50 H34 V{lower} H17 Q0,{lower + sag} -17,{lower} H-34 Z" fill={C.lid} />
      <!-- Верхнее веко. Наклон «домиком» при моргании выравнивается. -->
      <g transform="rotate({side * p.lidTilt * (1 - shut)})">
        <path d="M-34,-50 H34 V{upper} H17 Q0,{upper + sag} -17,{upper} H-34 Z" fill={C.lid} />
        <path
          d="M-34,{upper} H-17 Q0,{upper + sag} 17,{upper} H34"
          fill="none"
          stroke={C.ink}
          stroke-width="2.6"
        />
      </g>
    </g>
    <ellipse rx="15.5" ry="17.5" fill="none" stroke={C.ink} stroke-width="2.6" />
  </g>
  <path d="M{ex-11} 86Q{ex} 75 {ex+11} 85" fill="none" stroke={C.ink} stroke-width="3.2" stroke-linecap="round" opacity={wink}/>
  <!-- Закрытый глаз: дуга. Так глаза выглядят при радости и во сне. -->
  <path
    d="M{ex - 11},{ey + 1.5 + 2.5 * p.closedCurve} Q{ex},{ey + 0.5 - 9.5 * p.closedCurve} {ex + 11},{ey + 1.5 + 2.5 * p.closedCurve}"
    fill="none"
    stroke={C.ink}
    stroke-width="3.2"
    stroke-linecap="round"
    opacity={1 - eyeShown}
  />
{/snippet}

<svg
  class="rusty"
  class:lively
  viewBox="0 0 240 300"
  width={size}
  height={size * 1.25}
  role="img"
  aria-label="Rusty: {moodName(mood).toLowerCase()}"
>
  <defs>
    <clipPath id="{uid}-head"><path d={HEAD} /></clipPath>
    <clipPath id="{uid}-flange"><rect x="54" y="121" width="132" height="14" rx="5" /></clipPath>
    <clipPath id="{uid}-shank"><path d={thread.outline} /></clipPath>
    <clipPath id="{uid}-nut"><path d={nutOutline} /></clipPath>
    <clipPath id="{uid}-eye"><ellipse rx="15.5" ry="17.5" /></clipPath>

    <!-- Круглые детали (стержень, фланец, фаска) освещены плавно: свет слева.
         Гранёные детали (головка, гайка) закрашены ровными тонами, по грани на тон. -->
    <linearGradient id="{uid}-shank-fill" gradientUnits="userSpaceOnUse" x1="88" x2="152" y1="0" y2="0">
      <stop offset="0" stop-color="#BAC4CF" />
      <stop offset="0.24" stop-color="#E6EBF0" />
      <stop offset="0.55" stop-color="#AAB5C1" />
      <stop offset="1" stop-color="#7B8998" />
    </linearGradient>
    <linearGradient id="{uid}-flange-fill" gradientUnits="userSpaceOnUse" x1="54" x2="186" y1="0" y2="0">
      <stop offset="0" stop-color="#B4BEC9" />
      <stop offset="0.22" stop-color="#DAE0E7" />
      <stop offset="0.55" stop-color="#A3AFBC" />
      <stop offset="1" stop-color="#6F7D8C" />
    </linearGradient>
    <linearGradient id="{uid}-cone-fill" gradientUnits="userSpaceOnUse" x1="40" x2="200" y1="0" y2="0">
      <stop offset="0" stop-color="#E9EEF2" />
      <stop offset="0.26" stop-color="#FCFDFE" />
      <stop offset="0.6" stop-color="#D3DAE2" />
      <stop offset="1" stop-color="#97A4B2" />
    </linearGradient>
    <linearGradient id="{uid}-glint" gradientUnits="userSpaceOnUse" x1="86" x2="154" y1="0" y2="0">
      <stop offset="0" stop-color="#FFFFFF" stop-opacity="0.35" />
      <stop offset="0.22" stop-color="#FFFFFF" stop-opacity="1" />
      <stop offset="0.72" stop-color="#FFFFFF" stop-opacity="0" />
    </linearGradient>
    <linearGradient id="{uid}-tip-fill" gradientUnits="userSpaceOnUse" x1="92" x2="148" y1="0" y2="0">
      <stop offset="0" stop-color="#9CA8B5" />
      <stop offset="0.26" stop-color="#C2CBD5" />
      <stop offset="0.6" stop-color="#8996A5" />
      <stop offset="1" stop-color="#66737F" />
    </linearGradient>
    <!-- Пятно света под Rusty: яркое в середине и сходит на нет к краям. -->
    <radialGradient id="{uid}-floor">
      <stop offset="0" stop-color="currentColor" stop-opacity="1" />
      <stop offset="0.55" stop-color="currentColor" stop-opacity="0.45" />
      <stop offset="1" stop-color="currentColor" stop-opacity="0" />
    </radialGradient>
  </defs>

  <!-- Пятно света на «полу». Оно видно только в тёмной теме: без него тень
       сливалась бы с тёмным фоном. Яркость задаётся в src/app.css. -->
  <ellipse class="floor" cx="120" cy="264" rx="94" ry="19" fill="url(#{uid}-floor)" />
  <!-- Тень на земле: чем выше Rusty, тем она меньше -->
  <ellipse class="ground" cx="120" cy="263" rx={46 + p.lift * 0.9} ry={6.5 + p.lift * 0.12} />

  <g bind:this={hopper} class="pivot">
    <g transform="translate(0 {p.lift}) translate(120 262) scale({2 - p.squash} {p.squash}) translate(-120 -262)">
      <g class="pivot breath">
        <!-- Стержень с резьбой -->
        <g clip-path="url(#{uid}-shank)">
          <path d={thread.outline} fill="url(#{uid}-shank-fill)" />
          <path d={thread.end} fill="url(#{uid}-tip-fill)" />
          <!-- У потускневшего болта плавный блеск пропадает -->
          <path d={thread.outline} fill={C.shank} opacity={(1 - shine) * 0.5} />

          <!-- Ржавчина на стержне: пятно внизу и потёки из-под головки -->
          <path d={thread.end} fill={C.rust500} opacity={rust1 * 0.9} />
          <path
            d="M86,198 c9,-4 18,1 20,9 c2,8 12,8 14,18 l3,16 h-40 z"
            fill={C.rust400}
            opacity={rust2 * 0.92}
          />
          <path d="M154,148 c-9,2 -13,10 -9,18 c3,7 -2,12 2,20 h14 z" fill={C.rust400} opacity={rust3 * 0.92} />

          {#each thread.glints as d (d)}
            <path {d} fill="url(#{uid}-glint)" opacity={0.4 + 0.6 * shine} />
          {/each}
          {#each thread.grooves as d, k (d)}
            <path {d} fill={grooveColor(k)} />
          {/each}

          <path
            d="M98,134 v13 q0,4.5 3.5,4.5 q3.5,0 3.5,-4.5 v-5 q0,-2 2,-2 q2,0 2,2 v15 q0,4 3,4 q3,0 3,-4 v-23 z"
            fill={C.rust500}
            opacity={rust2 * 0.95}
          />
          <path d="M131,134 v10 q0,4 3,4 q3,0 3,-4 v-10 z" fill={C.rust500} opacity={rust2 * 0.95} />

          <!-- Блик на стали и тени от головки и гайки -->
          <rect x="80" y="134" width="80" height="6" fill={C.ink} opacity="0.2" />
          <rect x="80" y={nutY + 15} width="80" height="6" fill={C.ink} opacity="0.22" />
          <rect x="80" y="130" width="80" height="124" fill="#6B3F22" opacity={rust3 * 0.12} />
        </g>
        <path class="line" d={thread.outline} />

        <!-- Паутина в углу под головкой: появляется у совсем запущенного Rusty -->
        <g fill="none" stroke={C.web} stroke-width="1" stroke-linecap="round" opacity={rust3 * 0.95}>
          <path d="M150,137 L186,137 M150,137 L151,172 M150,137 L177,160" />
          <path d="M162,137 Q161,146 151,148 M173,137 Q170,154 151,159 M185,137 Q180,165 151,171" />
        </g>

        <!-- Гайка -->
        <g>
          <g clip-path="url(#{uid}-nut)">
            <path d={nutOutline} fill={C.nutTop} />
            <rect x="60" y={nutY} width="120" height="20" fill={C.nutBottom} />
            {#each nutFacets as f, i (i)}
              <path d={facetPath(f, nutY - 15, nutY + 15, 6, 1.5, true)} fill={mix(C.nutDark, C.nutLight, f.light)} />
            {/each}
            <!-- Ржавчина на гайке -->
            <path
              d="M152,{nutY - 17} c-3,7 4,9 2,16 c-1,6 5,8 5,18 h18 v-34 z"
              fill={C.rust400}
              opacity={rust2 * 0.95}
            />
            <path d="M66,{nutY + 3} c8,0 13,5 14,14 h-14 z" fill={C.rust400} opacity={rust3 * 0.95} />
            <circle cx="162" cy={nutY + 2} r="1.8" fill={C.rust600} opacity={rust3} />
            <circle cx="158" cy={nutY - 7} r="1.3" fill={C.rust600} opacity={rust3} />
            <rect x="60" y={nutY - 16} width="120" height="32" fill="#6B3F22" opacity={rust3 * 0.12} />
            <!-- Блик -->
            <rect
              x={nutLeft + 5}
              y={nutY - 7}
              width="4"
              height="14"
              rx="2"
              fill={C.white}
              opacity={0.7 * shine * markShown}
            />
          </g>
          <path class="line" d={nutOutline} />
          <!-- Клеймо на гайке: расширение файлов с кодом на Rust -->
          <path class="mark" d={nutMark(120, nutY)} opacity={markShown * 0.9} />
        </g>

        <!-- Голова: фланец и головка наклоняются вместе -->
        <g transform="rotate({p.tilt} 120 132)">
          <g clip-path="url(#{uid}-flange)">
            <rect x="54" y="121" width="132" height="14" fill="url(#{uid}-flange-fill)" />
            <rect x="54" y="121" width="132" height="14" fill={C.flange} opacity={(1 - shine) * 0.5} />
            <rect x="146" y="121" width="40" height="14" fill={C.rust500} opacity={rust2 * 0.9} />
            <rect x="54" y="121" width="16" height="14" fill={C.rust500} opacity={rust3 * 0.9} />
            <rect x="54" y="131" width="132" height="4" fill={C.ink} opacity="0.14" />
          </g>
          <rect class="line" x="54" y="121" width="132" height="14" rx="5" />

          <g clip-path="url(#{uid}-head)">
            <!-- Фаска (срезанный верх) и три видимые грани -->
            <path d={HEAD} fill="url(#{uid}-cone-fill)" />
            <path d={HEAD} fill={C.chamferShade} opacity={(1 - shine) * 0.45} />
            {#each headFacets as f, i (i)}
              <path d={facetPath(f, 36, 126, 16, 4)} fill={mix(C.steelDark, C.steelLight, Math.pow(f.light, 0.85))} />
            {/each}
            <rect x="40" y="117" width="160" height="8" fill={C.ink} opacity="0.07" />

            <!-- Ржавчина на головке -->
            <path
              d="M148,30 C153,41 166,40 170,51 C174,61 186,63 188,75 C190,86 200,89 204,102 L212,24 Z"
              fill={C.rust500}
              opacity={rust3 * 0.95}
            />
            <path
              d="M166,30 C170,38 178,37 181,45 C184,53 192,52 194,61 C196,69 204,70 206,80 L212,24 Z"
              fill={C.rust400}
              opacity={rust2 * 0.95}
            />
            <path
              d="M186,42 c5,-3 11,1 10,7 c-1,6 -9,7 -12,2 c-2,-3 -1,-7 2,-9 z"
              fill={C.rust600}
              opacity={rust2 * 0.9}
            />
            <path
              d="M34,92 C44,93 49,100 48,107 C47,114 56,115 59,128 L34,130 Z"
              fill={C.rust400}
              opacity={rust2 * 0.95}
            />
            <path d="M40,106 c4,-1 7,3 6,7 c-1,4 -6,5 -8,2 z" fill={C.rust600} opacity={rust2 * 0.9} />
            <path
              d="M92,50 c6,-5 17,-4 20,2 c2,5 -3,9 -11,9 c-7,0 -13,-5 -9,-11 z"
              fill={C.rust400}
              opacity={rust3 * 0.95}
            />
            <path d="M150,113 c5,-3 10,0 10,6 v8 h-16 c-1,-6 2,-11 6,-14 z" fill={C.rust400} opacity={rust3 * 0.95} />
            <g fill={C.rust400} opacity={rust2}>
              <circle cx="163" cy="45" r="2.2" /><circle cx="174" cy="55" r="1.6" />
              <circle cx="184" cy="67" r="2.4" /><circle cx="191" cy="78" r="1.5" />
              <circle cx="197" cy="90" r="2" /><circle cx="53" cy="96" r="1.8" />
              <circle cx="62" cy="113" r="2.2" /><circle cx="66" cy="121" r="1.4" />
            </g>
            <g fill={C.rust600} opacity={rust3}>
              <circle cx="176" cy="46" r="1.5" /><circle cx="190" cy="60" r="1.8" />
              <circle cx="199" cy="74" r="1.3" /><circle cx="160" cy="62" r="1.4" />
              <circle cx="44" cy="118" r="1.6" /><circle cx="100" cy="54" r="1.5" />
              <circle cx="107" cy="57" r="1.1" /><circle cx="154" cy="119" r="1.4" />
              <circle cx="118" cy="57" r="1.6" /><circle cx="86" cy="64" r="1.3" />
            </g>
            <rect x="36" y="30" width="170" height="98" fill="#6B3F22" opacity={rust3 * 0.1} />

            <!-- Кромки: светлая вдоль фаски и между гранями -->
            {#each headFacets as f, i (i)}
              <path
                d="M{f.x1},52 Q{(f.x1 + f.x2) / 2},28 {f.x2},52"
                fill="none"
                stroke={C.white}
                stroke-width="1.6"
                opacity={0.35 + 0.5 * shine}
              />
            {/each}
            <line x1="80" y1="52" x2="80" y2="124" stroke={C.white} stroke-width="1.4" opacity={0.3 + 0.4 * shine} />
            <line x1="160" y1="52" x2="160" y2="124" stroke={C.ink} stroke-width="1.4" opacity="0.1" />

            <!-- Блики на отполированной стали -->
            <rect x="47" y="60" width="6.5" height="34" rx="3.25" fill={C.white} opacity={0.9 * shine} />
            <rect x="47" y="99" width="6.5" height="7" rx="3.25" fill={C.white} opacity={0.9 * shine} />
          </g>
          <path class="line" d={HEAD} />

          <!-- Веснушки-ржавчинки на щеках: они есть всегда, это часть характера -->
          <g fill={mix(C.rust300, C.rust500, r / 3)}>
            <circle cx="87" cy="108" r="2" /><circle cx="92.5" cy="112.5" r="1.5" />
            <circle cx="84.5" cy="114" r="1.4" /><circle cx="153" cy="108" r="2" />
            <circle cx="147.5" cy="112.5" r="1.5" /><circle cx="155.5" cy="114" r="1.4" />
          </g>

          <!-- Глаза -->
          {@render eye(-1, p.lidL)}
          {@render eye(1, p.lidR)}

          <!-- Рот: линия, открытая улыбка или буква «о» -->
          <path
            d="M{mouthX - 8},{110 - 2.2 * p.smile} Q{mouthX},{110 + 6.5 * p.smile} {mouthX + 8},{110 - 2.2 * p.smile}"
            fill="none"
            stroke={C.ink}
            stroke-width="3"
            stroke-linecap="round"
            opacity={curveMouth}
          />
          <g opacity={clamp(p.mouthOpen)}>
            <path
              d="M{mouthX - 10},107 H{mouthX + 10} Q{mouthX + 10},119.5 {mouthX},119.5 Q{mouthX - 10},119.5 {mouthX - 10},107 Z"
              fill={C.ink}
              stroke={C.ink}
              stroke-width="2"
              stroke-linejoin="round"
            />
            <ellipse cx={mouthX} cy="116.6" rx="5" ry="2.5" fill={C.rust300} />
          </g>
          <ellipse cx={mouthX} cy="111.5" rx="4.6" ry={5.8 * clamp(p.mouthO)} fill={C.ink} opacity={clamp(p.mouthO * 3)} />
          {#if outfit !== "none"}<Hat bind:this={headwear} hat={outfit} />{/if}
        </g>

        <!-- Блёстки вокруг начищенного Rusty -->
        <g fill={C.spark} opacity={sparkle}>
          <g transform="translate(18 85)"><path class="spark" d={star(9)} /></g>
          <g transform="translate(220 105)"><path class="spark s2" d={star(6)} /></g>
          <g transform="translate(192 164)"><path class="spark s3" d={star(7.5)} /></g>
        </g>

        <!-- Точки-мысли -->
        <g fill={C.web} opacity={pondering} transform={outfit === "none" ? undefined : "translate(4 -34)"}>
          <circle class="dot" cx="204" cy="42" r="3" />
          <circle class="dot d2" cx="215" cy="28" r="4.2" />
          <circle class="dot d3" cx="229" cy="11" r="5.6" />
        </g>

        <!-- Буквы «z» над спящим -->
        <g fill="none" stroke={C.web} stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round" opacity={asleep}
          transform={outfit === "none" ? undefined : "translate(2 -44)"}>
          <g transform="translate(198 40)"><path class="zed" d="M-4,-4 H4 L-4,4 H4" /></g>
          <g transform="translate(211 23)"><path class="zed z2" d="M-5.5,-5.5 H5.5 L-5.5,5.5 H5.5" /></g>
          <g transform="translate(226 4)"><path class="zed z3" d="M-7,-7 H7 L-7,7 H7" /></g>
        </g>
      </g>
    </g>
  </g>
</svg>

<style>
  .rusty {
    display: block;
    overflow: visible;
  }

  /* Цвет и плотность тени зависят от темы: переменные заданы в src/app.css.
     Значения после запятой — запасные, на случай если переменных нет. */
  .ground {
    fill: var(--shadow-color, currentColor);
    opacity: var(--shadow-strength, 0.13);
  }

  .floor {
    opacity: var(--floor-light, 0);
  }

  /* Общий контур деталей. */
  .line {
    fill: none;
    stroke: #1c222a;
    stroke-width: 2.6;
    stroke-linejoin: round;
  }

  /* Точка, вокруг которой Rusty сжимается и подпрыгивает: земля под ним. */
  .pivot {
    transform-box: view-box;
    transform-origin: 120px 262px;
  }

  .mark {
    fill: none;
    stroke: #2c343e;
    stroke-width: 1.9;
    stroke-linecap: round;
    stroke-linejoin: round;
  }

  .spark,
  .dot,
  .zed {
    transform-box: fill-box;
    transform-origin: center;
  }

  /* Все постоянные движения включаются, только если анимация разрешена. */
  .lively .breath {
    animation: breath 3.8s ease-in-out infinite;
  }

  .lively .spark {
    animation: twinkle 2.6s ease-in-out infinite;
  }
  .lively .spark.s2 {
    animation-delay: -0.9s;
  }
  .lively .spark.s3 {
    animation-delay: -1.7s;
  }

  .lively .dot {
    animation: ponder 1.5s ease-in-out infinite;
  }
  .lively .dot.d2 {
    animation-delay: 0.2s;
  }
  .lively .dot.d3 {
    animation-delay: 0.4s;
  }

  .lively .zed {
    animation: snooze 2.7s ease-in-out infinite;
  }
  .lively .zed.z2 {
    animation-delay: 0.45s;
  }
  .lively .zed.z3 {
    animation-delay: 0.9s;
  }

  /* Дыхание: Rusty едва заметно оседает и расправляется. */
  @keyframes breath {
    0%,
    100% {
      transform: scale(1, 1);
    }
    50% {
      transform: scale(1.012, 0.984);
    }
  }

  @keyframes twinkle {
    0%,
    100% {
      transform: scale(1) rotate(0deg);
      opacity: 1;
    }
    50% {
      transform: scale(0.45) rotate(45deg);
      opacity: 0.35;
    }
  }

  @keyframes ponder {
    0%,
    100% {
      transform: translateY(0) scale(1);
      opacity: 0.55;
    }
    40% {
      transform: translateY(-2.5px) scale(1.18);
      opacity: 1;
    }
  }

  @keyframes snooze {
    0% {
      transform: translate(-3px, 4px) scale(0.6);
      opacity: 0;
    }
    35% {
      opacity: 1;
    }
    100% {
      transform: translate(4px, -7px) scale(1.1);
      opacity: 0;
    }
  }
</style>
