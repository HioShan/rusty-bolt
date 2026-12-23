// Общее состояние рамки приложения: заставка, Rusty и ширина окна.
//
// Rusty в приложении один. Он нарисован в рамке (src/routes/+layout.svelte) и
// лежит поверх экранов, а экраны только говорят, где ему стоять и в каком он
// настроении. Место для него — пустой блок, «гнездо»: в широком окне оно в
// боковой панели, в узком — слева от окна с его словами (Screen.svelte).
import type { Mood } from "$lib/mascot/moods";
import { progress } from "$lib/progress.svelte";
import { lessMotion, settings } from "$lib/settings.svelte";

/** Что происходит с заставкой: стоит, Rusty очищается, Rusty едет в угол, заставки уже нет. */
export type Phase = "welcome" | "cleaning" | "moving" | "done";

/** Пометка «заставку в этом запуске уже видели». Живёт, пока приложение не закроют. */
const STARTED = "rusty-bolt.started";

function alreadyStarted(): boolean {
  try {
    return sessionStorage.getItem(STARTED) === "yes";
  } catch {
    return false;
  }
}

// С какой ширины окна начинается раскладка компьютера: с боковой панелью.
function fitsSidebar() {
  const rem = parseFloat(getComputedStyle(document.documentElement).fontSize);
  return window.innerWidth >= Math.max(760, rem * 46) && window.innerHeight >= rem * 25;
}

// Заставка показывается один раз за запуск и только если она не выключена в настройках.
const showWelcome = settings.welcome && !alreadyStarted();

export const shell = $state({
  phase: (showWelcome ? "welcome" : "done") as Phase,
  /**
   * Уровень ржавчины Rusty, который сейчас нарисован: от 0 (блестит) до 3
   * (совсем ржавый). На заставке он всегда совсем ржавый. В приложении — такой,
   * какой заслужен: чем дольше не было занятий, тем ржавее (см. rustNow ниже).
   */
  rust: showWelcome ? 3 : 1,
  /** Вспыхивают ли сейчас блёстки вокруг Rusty: с него сходит ржавчина. */
  glints: false,
  /** Настроение Rusty прямо сейчас. */
  mood: "idle" as Mood,
  /** Широкое ли окно. Широкое — раскладка компьютера, узкое — телефона. */
  wide: fitsSidebar(),
});

export function resizeShell() {
  shell.wide = fitsSidebar();
}
window.addEventListener("resize", resizeShell);

// --- Гнездо ------------------------------------------------------------------

// Блок, в котором сейчас стоит Rusty. $state.raw: Svelte следит только за
// заменой значения и не оборачивает сам блок страницы в свою обёртку.
let nestNode = $state.raw<HTMLElement | null>(null);

/** Блок-гнездо, который сейчас на экране. `null` — на этом экране Rusty нет. */
export function currentNest(): HTMLElement | null {
  return nestNode;
}

/**
 * Помечает блок как гнездо Rusty. Пишется так: <div use:nest></div>.
 * Когда блок появляется на экране, Rusty переезжает в него.
 */
export function nest(node: HTMLElement) {
  nestNode = node;
  return {
    destroy() {
      // Гнездо ушло с экрана. Если на его месте уже стоит новое, его не трогаем.
      if (nestNode === node) nestNode = null;
    },
  };
}

// --- Настроение --------------------------------------------------------------

// Настроение, к которому Rusty возвращается после короткой реакции.
let baseMood: Mood = "idle";
let calmDown: ReturnType<typeof setTimeout> | undefined;
let jump: ReturnType<typeof setTimeout> | undefined;

/** Ставит настроение надолго: например, на экране урока, где Rusty задумался. */
export function setMood(mood: Mood) {
  clearTimeout(calmDown);
  clearTimeout(jump);
  baseMood = mood;
  shell.mood = mood;
}

/** Короткая реакция: Rusty радуется или грустит, а через пару секунд успокаивается. */
export function react(mood: Mood) {
  clearTimeout(calmDown);
  clearTimeout(jump);
  // Прыжок случается при смене настроения, поэтому сначала возвращаем спокойное.
  shell.mood = "idle";
  jump = setTimeout(() => (shell.mood = mood), 40);
  calmDown = setTimeout(() => (shell.mood = baseMood), 2400);
}

// --- Ржавчина ----------------------------------------------------------------

/**
 * Какой уровень ржавчины Rusty заслужил. Его считает Rust по дням с занятиями
 * (src-tauri/src/progress.rs): занимался сегодня — 0, вчера — 1, давно — до 3.
 */
export function rustNow(): number {
  return progress.view.rust;
}

let glintsOff: ReturnType<typeof setTimeout> | undefined;

/** Блёстки вокруг Rusty: вспыхивают и через секунду с небольшим гаснут. */
export function sparkle() {
  if (lessMotion()) return;
  clearTimeout(glintsOff);
  shell.glints = true;
  glintsOff = setTimeout(() => (shell.glints = false), 1500);
}

// --- Заставка ----------------------------------------------------------------

/**
 * Кнопка «Начать»: Rusty очищается от ржавчины, радуется и уезжает на своё место.
 * Очищается он не до блеска, а до заслуженного уровня: до блеска его доводит урок.
 */
export function begin() {
  try {
    sessionStorage.setItem(STARTED, "yes");
  } catch {
    // Пометку записать не удалось: заставка покажется ещё раз после перезагрузки экрана.
  }
  // Сколько ржавчины сойдёт. Если занятий не было давно, не сойдёт нисколько.
  const cleaned = shell.rust - rustNow();
  shell.rust = rustNow();
  if (lessMotion()) {
    // «Меньше движения»: заставка просто исчезает.
    shell.phase = "done";
    return;
  }
  shell.phase = "cleaning";
  if (cleaned >= 1) {
    // Rusty заметно очистился: блёстки и радость.
    sparkle();
    shell.mood = "happy";
  }
  // Если очищаться не от чего, Rusty не задерживается на заставке.
  const pause = cleaned >= 1 ? 1150 : 350;
  setTimeout(() => (shell.phase = "moving"), pause);
  setTimeout(() => {
    shell.phase = "done";
    shell.mood = baseMood;
  }, pause + 1000);
}
