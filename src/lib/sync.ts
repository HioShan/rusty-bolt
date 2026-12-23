// Ключ пары не входит в прогресс. Для каждого обмена оба устройства создают
// новые случайные числа. Пакеты другого обмена или направления не подходят.
export function randomBytes() {
  return crypto.getRandomValues(new Uint8Array(16));
}

export function newSecret() {
  return Array.from(randomBytes(), (byte) => byte.toString(16).padStart(2, "0")).join("");
}

async function pairKey(secret: string) {
  if (!/^[a-f0-9]{32}$/.test(secret)) throw new Error("Проверь код подключения.");
  const bytes = Uint8Array.from(secret.match(/../g)!, (part) => parseInt(part, 16));
  return crypto.subtle.importKey("raw", bytes, "AES-GCM", false, ["encrypt", "decrypt"]);
}

export async function channel(secret: string, host: boolean, local: number[], remote: number[]) {
  if (local.length !== 16 || remote.length !== 16) {
    throw new Error("Проверь код подключения.");
  }
  const key = await pairKey(secret);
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

// Метка подтверждает адрес компьютера, даже если на Wi-Fi несколько пар.
// Данные для поиска и для обмена различаются. Метка не заменяет проверку
// зашифрованного прогресса перед сохранением нового адреса.
function discoveryParams(address: string, iv: Uint8Array<ArrayBuffer>) {
  return { name: "AES-GCM", iv, additionalData: new TextEncoder().encode("Rusty Bolt discovery v1/" + address) };
}

export async function addressProof(secret: string, address: string) {
  const key = await pairKey(secret);
  const iv = crypto.getRandomValues(new Uint8Array(12));
  const tag = await crypto.subtle.encrypt(discoveryParams(address, iv), key, new Uint8Array());
  return [...iv, ...new Uint8Array(tag)];
}

export async function findComputer(secret: string, candidates: [string, number[]][]) {
  const key = await pairKey(secret);
  for (const [address, proof] of candidates) {
    if (proof.length !== 28) continue;
    const bytes = Uint8Array.from(proof);
    try {
      await crypto.subtle.decrypt(discoveryParams(address, bytes.slice(0, 12)), key, bytes.slice(12));
      return address;
    } catch {
      // Ответ другой пары в той же сети.
    }
  }
  return null;
}
