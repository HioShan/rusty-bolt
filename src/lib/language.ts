import { translateStatus } from "./status";
import awards from "../../content/en/achievements.json";
import { HATS, type Hat } from "./mascot/calendar";
import { MOOD_NAMES, type Mood } from "./mascot/moods";
import { settings } from "./settings.svelte";
import cards from "../../content/en/cards.json";

export function tr(ru: string, en: string) {
  return settings.language === "en" ? en : ru;
}

// Переводим при показе, чтобы смена языка не требовала нового запроса.
export function statusText(message: string) {
  return translateStatus(message, settings.language);
}

export function card<T extends { id: string; title: string; idea: string }>(lesson: T) {
  const translation = cards[lesson.id as keyof typeof cards];
  return settings.language === "en" && translation ? translation : lesson;
}

export function awardText(item: { id: string; title: string; about: string }) {
  const translation = awards[item.id as keyof typeof awards];
  return settings.language === "en" && translation ? translation : item;
}

const hats: Record<Hat, string> = {
  none: "No hat", winter: "New Year", summer: "Summer", graduate: "Graduate",
  cap: "Rookie cap", beret: "Master’s beret", pilot: "Aviator",
  helmet: "Engineer’s hard hat", witch: "Halloween", hearts: "Valentine’s Day",
};

export function hatName(hat: Hat) {
  return tr(HATS[hat], hats[hat]);
}

const moods: Record<Mood, string> = {
  idle: "Calm", happy: "Happy", sad: "Sad", surprised: "Surprised", thinking: "Thinking",
  sleeping: "Asleep", proud: "Proud", curious: "Reading code", support: "Supportive",
  wink: "Winking", yawn: "Yawning", adjust: "Adjusting the nut",
};

export function moodName(mood: Mood) {
  return tr(MOOD_NAMES[mood], moods[mood]);
}
