// Для приглашения хватает одного размера QR: версия 3, уровень L, 29 × 29.
// Внутри один блок из 55 байтов данных и 15 байтов коррекции ошибок.
const size = 29;

function multiply(a: number, b: number) {
  let result = 0;
  while (b > 0) {
    if (b & 1) result ^= a;
    a <<= 1;
    if (a & 256) a ^= 0x11d;
    b >>= 1;
  }
  return result;
}

function codewords(text: string) {
  const input = new TextEncoder().encode(text);
  if (input.length > 53) throw new Error("Слишком длинное приглашение");
  // Четыре бита режима, восемь бит длины, текст и четыре нулевых бита.
  const data = [0x40 | (input.length >> 4)];
  let high = input.length << 4;
  for (const byte of input) {
    data.push((high & 255) | (byte >> 4));
    high = byte << 4;
  }
  data.push(high & 255);
  for (let i = 0; data.length < 55; i++) data.push(i % 2 ? 0x11 : 0xec);

  // Строим делитель кода Рида — Соломона и находим остаток от деления.
  const divisor = [1];
  let root = 1;
  for (let i = 0; i < 15; i++) {
    divisor.push(0);
    for (let j = divisor.length - 1; j > 0; j--) divisor[j] ^= multiply(root, divisor[j - 1]);
    root = multiply(root, 2);
  }
  const work = [...data, ...Array(15).fill(0)];
  for (let i = 0; i < data.length; i++) {
    const factor = work[i];
    for (let j = 0; j < divisor.length; j++) work[i + j] ^= multiply(factor, divisor[j]);
  }
  return data.concat(work.slice(55));
}

export function qrMatrix(text: string) {
  const data = codewords(text);
  const rows = Array.from({ length: size }, () => new Int8Array(size).fill(-1));
  function mark(x: number, y: number, dark: boolean) {
    if (x >= 0 && x < size && y >= 0 && y < size) rows[y][x] = Number(dark);
  }
  for (let i = 0; i < size; i++) {
    mark(6, i, i % 2 === 0);
    mark(i, 6, i % 2 === 0);
  }
  // Три угловые метки вместе с белой рамкой.
  for (const [cx, cy] of [[3, 3], [25, 3], [3, 25]]) {
    for (let y = -4; y <= 4; y++) for (let x = -4; x <= 4; x++) {
      const r = Math.max(Math.abs(x), Math.abs(y));
      mark(cx + x, cy + y, r === 3 || r < 2);
    }
  }
  for (let y = -2; y <= 2; y++) for (let x = -2; x <= 2; x++) {
    mark(22 + x, 22 + y, Math.max(Math.abs(x), Math.abs(y)) !== 1);
  }
  // Две копии строки формата для уровня L и маски 0.
  for (let i = 0; i < 15; i++) {
    const bit = Boolean(0x77c4 & (1 << i));
    if (i < 8) mark(8, i < 6 ? i : i + 1, bit);
    else mark(i === 8 ? 7 : 14 - i, 8, bit);
    if (i < 8) mark(28 - i, 8, bit);
    else mark(8, 14 + i, bit);
  }
  mark(8, 21, true);

  // Заполняем свободные клетки парами столбцов, начиная справа снизу.
  let index = 0;
  let up = true;
  for (let right = size - 1; right > 0; right -= 2) {
    if (right === 6) right--;
    for (let i = 0; i < size; i++) {
      const y = up ? size - 1 - i : i;
      for (const x of [right, right - 1]) {
        if (rows[y][x] !== -1) continue;
        const bit = ((data[index >> 3] ?? 0) >> (7 - index % 8)) & 1;
        mark(x, y, Boolean(bit) !== ((x + y) % 2 === 0));
        index++;
      }
    }
    up = !up;
  }
  return rows;
}

export function qrPath(text: string) {
  return qrMatrix(text).map((row, y) => Array.from(row, (bit, x) =>
    bit ? `M${x} ${y}h1v1h-1z` : "").join("")).join("");
}

export function readInvitation(value: string) {
  const match = /^(?:RB1 )?((?:\d{1,3}\.){3}\d{1,3})\/([a-f0-9]{32})$/i.exec(value.trim());
  if (!match) return null;
  const ip = match[1];
  if (!/^(10\.|192\.168\.|172\.(1[6-9]|2\d|3[01])\.)/.test(ip)) return null;
  if (ip.split(".").some((x) => +x > 255 || String(+x) !== x)) return null;
  return { ip, secret: match[2].toLowerCase() };
}
