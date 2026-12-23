<script lang="ts">
  // Дни с занятиями в виде ряда шестигранников — как гайки, накрученные на болт.
  // Закрашенный шестигранник — в этот день было занятие, пустой — не было.
  // Сегодняшний день обведён.
  //
  // Два вида:
  //   <DayDots days={...} />            — последние семь дней, сегодня справа;
  //   <DayDots days={...} weeks={5} />  — календарь: пять недель, с понедельника по воскресенье.
  import { tr } from "$lib/language";
  import { dayText } from "$lib/progress.svelte";

  interface Props {
    /** Дни с занятиями в виде «2026-12-08». */
    days: string[];
    /** Сколько недель показать календарём. 0 — просто последние семь дней. */
    weeks?: number;
  }

  let { days, weeks = 0 }: Props = $props();

  const weekdays = $derived(tr("Пн Вт Ср Чт Пт Сб Вс", "Mo Tu We Th Fr Sa Su").split(" "));
  const MONTHS = ["января", "февраля", "марта", "апреля", "мая", "июня", "июля", "августа", "сентября", "октября", "ноября", "декабря"];

  /** Одна клетка: день и что про него известно. */
  interface Cell {
    /** День в виде «2026-12-08». */
    key: string;
    /** Подпись для программ чтения с экрана: «8 декабря, занятие было». */
    label: string;
    /** Короткое имя дня недели. */
    weekday: string;
    /** Было ли занятие. */
    on: boolean;
    today: boolean;
    /** День ещё не наступил. */
    future: boolean;
  }

  const cells = $derived.by(() => {
    // Множество (Set) отвечает на вопрос «есть ли такой день» сразу, без перебора списка.
    const practiced = new Set(days);
    const now = new Date();
    const todayKey = dayText(now);
    // Номер сегодняшнего дня недели: 0 — понедельник, 6 — воскресенье.
    // У JavaScript неделя начинается с воскресенья, поэтому сдвигаем.
    const weekday = (now.getDay() + 6) % 7;

    // Сколько клеток и на сколько дней от сегодня отстоит первая.
    const count = weeks > 0 ? weeks * 7 : 7;
    const first = weeks > 0 ? -(weekday + (weeks - 1) * 7) : -6;

    const result: Cell[] = [];
    for (let step = 0; step < count; step += 1) {
      // Дата «сегодня плюс столько-то дней». Переход через месяц и год JavaScript делает сам.
      const date = new Date(now.getFullYear(), now.getMonth(), now.getDate() + first + step);
      const key = dayText(date);
      const on = practiced.has(key);
      const future = key > todayKey;
      result.push({
        key,
        label: tr(`${date.getDate()} ${MONTHS[date.getMonth()]}, ${future ? "ещё не наступил" : on ? "занятие было" : "занятия не было"}`,
          `${date.toLocaleDateString("en-GB", { month: "long", day: "numeric" })}, ${future ? "upcoming" : on ? "studied" : "no lesson"}`),
        weekday: weekdays[(date.getDay() + 6) % 7],
        on,
        today: key === todayKey,
        future,
      });
    }
    return result;
  });
</script>

<div class="days" class:calendar={weeks > 0} role="list">
  {#if weeks > 0}
    <!-- Календарь: дни недели подписаны один раз, над столбцами. -->
    {#each weekdays as name (name)}
      <span class="head" aria-hidden="true">{name}</span>
    {/each}
  {/if}
  {#each cells as cell (cell.key)}
    <span class="day" class:on={cell.on} class:today={cell.today} class:future={cell.future} role="listitem" aria-label={cell.label}>
      {#if weeks === 0}<span class="name" aria-hidden="true">{cell.weekday}</span>{/if}
      <svg viewBox="-12 -12 24 24" aria-hidden="true">
        {#if cell.today}
          <!-- Сегодня: вокруг шестигранника второй контур. -->
          <polygon class="ring" points="0,-11 9.53,-5.5 9.53,5.5 0,11 -9.53,5.5 -9.53,-5.5" />
        {/if}
        <polygon class="nut" points="0,-7.5 6.5,-3.75 6.5,3.75 0,7.5 -6.5,3.75 -6.5,-3.75" />
        {#if cell.on}
          <!-- Отверстие гайки. -->
          <circle class="hole" r="2.4" />
        {/if}
      </svg>
    </span>
  {/each}
</div>

<style>
  .days {
    display: grid;
    grid-template-columns: repeat(7, minmax(0, 1fr));
    gap: 0.125rem;
    justify-items: center;
  }

  .calendar {
    gap: 0.25rem 0.125rem;
  }

  .head,
  .name {
    font-size: 0.6875rem;
    font-weight: 700;
    line-height: 1.3;
    color: var(--muted);
  }

  .day {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 0.125rem;
  }

  /* Подпись сегодняшнего дня — цветом текста: его видно сразу. */
  .day.today .name {
    color: var(--text);
  }

  svg {
    display: block;
    width: 1.75rem;
    height: 1.75rem;
  }

  .calendar svg {
    width: 1.625rem;
    height: 1.625rem;
  }

  .nut {
    fill: none;
    stroke: var(--line);
    stroke-width: 1.6;
    stroke-linejoin: round;
  }

  .day.on .nut {
    fill: var(--accent);
    stroke: var(--accent);
  }

  .hole {
    fill: var(--bg);
  }

  .ring {
    fill: none;
    stroke: var(--accent);
    stroke-width: 1.3;
    stroke-linejoin: round;
    opacity: 0.55;
  }

  /* День, который ещё не наступил: едва виден. */
  .day.future .nut {
    stroke-dasharray: 2 2.4;
    opacity: 0.6;
  }
</style>
