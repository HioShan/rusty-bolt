// Связь встроенной клавиатуры с полем, в которое набирают код.
//
// Клавиатура и поле для кода — разные части экрана и друг о друге не знают.
// Поле записывает сюда, что оно готово принимать буквы, а клавиатура
// берёт его отсюда и говорит ему: «вставь букву», «сотри», «перейди на новую строку».
import { setSetting, settings } from "$lib/settings.svelte";

/** Что поле для кода разрешает делать клавиатуре. */
export interface KeyTarget {
  /** Вставить текст на место курсора. */
  insert(text: string): void;
  /** Стереть символ перед курсором. */
  backspace(): void;
  /** Перейти на новую строку с тем же отступом. */
  enter(): void;
  /** Сделать отступ. */
  tab(): void;
  /** Сдвинуть курсор на символ влево (−1) или вправо (+1). */
  move(step: -1 | 1): void;
}

// Поле, в которое сейчас набирают код. `null` — такого поля на экране нет.
// $state.raw значит: Svelte следит только за заменой значения целиком и не
// подменяет сам объект своей обёрткой. Это важно: поле при закрытии проверяет,
// что в переменной лежит именно оно, а обёртка никогда не равна исходному объекту.
let target = $state.raw<KeyTarget | null>(null);

/** Поле появилось на экране: клавиатура будет набирать в него. */
export function attach(field: KeyTarget) {
  target = field;
}

/** Поле ушло с экрана. Если клавиатура набирала в него, набирать больше некуда. */
export function detach(field: KeyTarget) {
  if (target === field) target = null;
}

/** Поле, в которое сейчас набирают код. */
export function activeTarget(): KeyTarget | null {
  return target;
}

export const keyboard = $state({
  /** Раскрыта ли клавиатура. Раскрывается, когда в поле ставят курсор. */
  open: false,
});

// Чем управляют устройством: пальцем (телефон) или мышью (компьютер).
const finger = matchMedia("(pointer: coarse)");
let byFinger = $state(finger.matches);
finger.addEventListener("change", (event) => (byFinger = event.matches));

/** Управляют ли устройством пальцем. От этого зависит, какая настройка клавиатуры действует. */
export function usesFinger(): boolean {
  return byFinger;
}

/**
 * Набирают ли код встроенной клавиатурой, а не клавиатурой телефона или компьютера.
 * На телефоне это настройка «чем набирать код», на компьютере — «клавиатура на экране»:
 * там она по умолчанию выключена, потому что есть настоящая.
 */
export function builtinOn(): boolean {
  return byFinger ? settings.keyboard === "builtin" : settings.screenKeyboard;
}

/** Показана ли сейчас встроенная клавиатура. */
export function keyboardShown(): boolean {
  return target !== null && keyboard.open && builtinOn();
}

/** Кнопка в углу поля для кода: включает и выключает встроенную клавиатуру. Выбор запоминается. */
export function toggleBuiltin() {
  if (byFinger) {
    setSetting("keyboard", settings.keyboard === "builtin" ? "system" : "builtin");
  } else {
    setSetting("screenKeyboard", !settings.screenKeyboard);
  }
  keyboard.open = true;
}
