// Настроения маскота.
//
// Каждое настроение — это набор чисел («поза»): насколько открыты глаза,
// куда смотрят зрачки, как наклонена голова и так далее. Маскот не переключает
// картинки, а плавно переводит эти числа от одной позы к другой, поэтому
// переходы между настроениями получаются живыми.

export type Mood = "idle" | "happy" | "sad" | "surprised" | "thinking" | "sleeping" | "proud" | "curious" | "support" | "wink" | "yawn" | "adjust";

export interface Pose {
  /** Насколько открыты глаза: 1 — обычно, 0 — закрыты, больше 1 — распахнуты. */
  eyeOpen: number;
  /** Форма закрытых глаз: +1 — дуга вверх (улыбаются), −1 — дуга вниз (спят). */
  closedCurve: number;
  /** Насколько верхнее веко прикрывает левый и правый глаз, 0..1. */
  lidL: number;
  lidR: number;
  /** Наклон век: больше нуля — «домиком», как при грусти. */
  lidTilt: number;
  /** Куда смотрят зрачки, от −1 до 1 по каждой оси. */
  pupilX: number;
  pupilY: number;
  /** Размер зрачка: 1 — обычный. */
  pupilSize: number;
  /** Рот: +1 — улыбка, 0 — прямая линия, −1 — уголки вниз. */
  smile: number;
  /** Открытая улыбка, 0..1. */
  mouthOpen: number;
  /** Рот буквой «о», 0..1. */
  mouthO: number;
  /** Сдвиг рта в сторону. */
  mouthShift: number;
  /** Наклон головы в градусах. */
  tilt: number;
  /** Сдвиг всего тела по вертикали: меньше нуля — вверх. */
  lift: number;
  /** Положение гайки на резьбе: 0 — под головкой, 1 — внизу. */
  nut: number;
  /** Сжатие тела по вертикали: 1 — обычное. */
  squash: number;
}

const basic = {
  // Спокойное состояние: смотрит на пользователя и слегка улыбается.
  idle: {
    eyeOpen: 1,
    closedCurve: -0.5,
    lidL: 0,
    lidR: 0,
    lidTilt: 0,
    pupilX: 0,
    pupilY: 0.08,
    pupilSize: 1,
    smile: 0.65,
    mouthOpen: 0,
    mouthO: 0,
    mouthShift: 0,
    tilt: 0,
    lift: 0,
    nut: 0.5,
    squash: 1,
  },
  // Радость: глаза-дуги, открытая улыбка, гайка взлетает к головке.
  happy: {
    eyeOpen: 0,
    closedCurve: 1,
    lidL: 0,
    lidR: 0,
    lidTilt: 0,
    pupilX: 0,
    pupilY: 0,
    pupilSize: 1,
    smile: 1,
    mouthOpen: 1,
    mouthO: 0,
    mouthShift: 0,
    tilt: -4,
    lift: -4,
    nut: 0.12,
    squash: 1.02,
  },
  // Грусть: веки домиком, взгляд вниз, гайка сползла.
  sad: {
    eyeOpen: 0.94,
    closedCurve: -0.5,
    lidL: 0.34,
    lidR: 0.34,
    lidTilt: 17,
    pupilX: -0.1,
    pupilY: 0.6,
    pupilSize: 1.06,
    smile: -0.85,
    mouthOpen: 0,
    mouthO: 0,
    mouthShift: 0,
    tilt: 5,
    lift: 4,
    nut: 1,
    squash: 0.97,
  },
  // Удивление: глаза распахнуты, зрачки сузились, рот буквой «о».
  surprised: {
    eyeOpen: 1.14,
    closedCurve: -0.5,
    lidL: 0,
    lidR: 0,
    lidTilt: 0,
    pupilX: 0,
    pupilY: -0.05,
    pupilSize: 0.6,
    smile: 0,
    mouthOpen: 0,
    mouthO: 1,
    mouthShift: 0,
    tilt: 0,
    lift: -8,
    nut: 0.3,
    squash: 1.04,
  },
  // Задумчивость: взгляд вверх и вбок, один глаз прищурен, гайка медленно крутится.
  thinking: {
    eyeOpen: 1,
    closedCurve: -0.5,
    lidL: 0.48,
    lidR: 0.1,
    lidTilt: -5,
    pupilX: 0.62,
    pupilY: -0.62,
    pupilSize: 1,
    smile: 0.05,
    mouthOpen: 0,
    mouthO: 0,
    mouthShift: 5,
    tilt: -7,
    lift: 0,
    nut: 0.5,
    squash: 1,
  },
  // Сон: глаза закрыты, голова набок, гайка съехала вниз.
  sleeping: {
    eyeOpen: 0,
    closedCurve: -1,
    lidL: 0,
    lidR: 0,
    lidTilt: 0,
    pupilX: 0,
    pupilY: 0,
    pupilSize: 1,
    smile: 0.2,
    mouthOpen: 0,
    mouthO: 0.45,
    mouthShift: 0,
    tilt: 9,
    lift: 4,
    nut: 0.85,
    squash: 0.98,
  },
};

export const MOODS: Record<Mood, Pose> = {
  ...basic,
  yawn: { ...basic.sleeping, lift: -3, tilt: -4, mouthO: 1.15, squash: 1.03 },
  adjust: { ...basic.idle, pupilY: .98, tilt: 5, nut: .67, smile: .2, lidL: .2 },
  proud: { ...basic.idle, smile: 1, lidL: .32, lidR: .32, tilt: -5, lift: -5, nut: .26 },
  curious: { ...basic.idle, pupilX: .65, pupilY: .6, tilt: 6, lidR: .24, nut: .38 },
  support: { ...basic.idle, eyeOpen: 1.08, pupilSize: 1.12, lidTilt: 12, tilt: -8, smile: .52 },
  wink: { ...basic.idle, lidL: 1, tilt: -6, mouthShift: 4, smile: 1, nut: .32 },
};

/** Названия настроений для подписей в интерфейсе. */
export const MOOD_NAMES: Record<Mood, string> = {
  idle: "Спокойный",
  happy: "Радость",
  sad: "Грусть",
  surprised: "Удивление",
  thinking: "Задумчивость",
  sleeping: "Сон",
  proud: "Гордость",
  curious: "Изучает код",
  support: "Поддержка",
  wink: "Подмигивает",
  yawn: "Зевает",
  adjust: "Поправляет гайку",
};

/** Все настроения по порядку. */
export const MOOD_LIST = Object.keys(MOODS) as Mood[];
