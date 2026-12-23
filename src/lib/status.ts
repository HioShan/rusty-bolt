import messages from "../../content/en/messages.json" with { type: "json" };

// В полном сообщении тоже бывает двоеточие. Сначала ищем его целиком,
// затем пробуем перевести часть перед подробностями системной ошибки.
export function translateStatus(message: string, language: "ru" | "en") {
  if (language !== "en") return message;
  const text = message.replace(/^Error: /, "");
  const colon = Object.hasOwn(messages, text) ? -1 : text.indexOf(": ");
  const key = colon < 0 ? text : text.slice(0, colon);
  if (!Object.hasOwn(messages, key)) return message;
  return messages[key as keyof typeof messages] + text.slice(key.length);
}
