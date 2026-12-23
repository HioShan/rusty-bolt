// Ключ пары не входит в прогресс. Для каждого обмена оба устройства создают
// новые случайные числа. Пакеты другого обмена или направления не подходят.
export function randomBytes() {
  return crypto.getRandomValues(new Uint8Array(16));
}

export function newSecret() {
  return Array.from(randomBytes(), (byte) => byte.toString(16).padStart(2, "0")).join("");
}

export async function channel(secret: string, host: boolean, local: number[], remote: number[]) {
  if (!/^[a-f0-9]{32}$/.test(secret) || local.length !== 16 || remote.length !== 16) {
    throw new Error("Проверь код подключения.");
  }
  const bytes = Uint8Array.from(secret.match(/../g)!, (part) => parseInt(part, 16));
  const key = await crypto.subtle.importKey("raw", bytes, "AES-GCM", false, ["encrypt", "decrypt"]);
  const order = host ? [...local, ...remote] : [...remote, ...local];
  const params = (iv: Uint8Array<ArrayBuffer>, fromHost: boolean) => ({
    name: "AES-GCM", iv, additionalData: new Uint8Array([1, Number(fromHost), ...order]),
  });
  return {
    async encode(text: string) {
      const iv = crypto.getRandomValues(new Uint8Array(12));
      const data = await crypto.subtle.encrypt(params(iv, host), key, new TextEncoder().encode(text));
      let binary = String.fromCharCode(...iv);
      for (const byte of new Uint8Array(data)) binary += String.fromCharCode(byte);
      return btoa(binary);
    },
    async decode(packet: string) {
      try {
        const bytes = Uint8Array.from(atob(packet), (char) => char.charCodeAt(0));
        const data = await crypto.subtle.decrypt(params(bytes.slice(0, 12), !host), key, bytes.slice(12));
        return new TextDecoder().decode(data);
      } catch {
        throw new Error("Данные не приняты. Проверь код подключения на обоих устройствах.");
      }
    },
  };
}
