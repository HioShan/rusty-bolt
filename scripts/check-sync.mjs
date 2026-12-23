// Проверка обмена на двух устройствах в памяти. Запуск на Node 24: node scripts/check-sync.mjs
import assert from "node:assert/strict";
import { addressProof, findComputer, channel, newSecret, randomBytes } from "../src/lib/sync.ts";
import { activeHat, HATS, greeting, holiday } from "../src/lib/mascot/calendar.ts";

const secret = newSecret();
const a = [...randomBytes()];
const b = [...randomBytes()];
const pc = await channel(secret, true, a, b);
const phone = await channel(secret, false, b, a);
const draft = "Привет, Rusty! ".repeat(10000);
const packet = await pc.encode(draft);
assert.equal(await phone.decode(packet), draft);
assert.equal(await pc.decode(await phone.encode("телефон")), "телефон");
await assert.rejects(pc.decode(packet));
await assert.rejects(phone.decode(packet.slice(0, -8)));
await assert.rejects((await channel(secret, false, b, [...randomBytes()])).decode(packet));
await assert.rejects((await channel(newSecret(), false, b, a)).decode(packet));

const ip = "192.168.10.17";
const other = "192.168.10.18";
const proof = await addressProof(secret, ip);
assert.equal(proof.length, 28);
assert.notDeepEqual(await addressProof(secret, ip), proof);
assert.equal(await findComputer(secret, [[other, proof], [ip, proof.slice(1)]]), null);
assert.equal(await findComputer(newSecret(), [[ip, proof]]), null);
assert.equal(await findComputer(secret, [[other, await addressProof(newSecret(), other)], [ip, proof]]), ip);
console.log("Поиск своего компьютера среди нескольких пар проверен.");

// Начало и конец праздника по местному времени, включая переход через Новый год.
for (const [month, day, length, hat] of [
  [12, 25, 15, "winter"], [2, 14, 1, "hearts"], [6, 1, 7, "summer"],
  [9, 1, 1, "graduate"], [10, 29, 3, "witch"],
]) {
  const start = new Date(2028, month - 1, day);
  const end = new Date(2028, month - 1, day + length);
  assert.equal(holiday(new Date(start.getTime() - 1)), "none");
  assert.equal(holiday(start), hat);
  assert.equal(holiday(new Date(end.getTime() - 1)), hat);
  assert.equal(holiday(end), "none");
  for (const everyday of Object.keys(HATS)) {
    assert.equal(activeHat(everyday, true, hat), hat);
    assert.equal(activeHat(everyday, false, hat), everyday);
    assert.equal(activeHat(everyday, true, holiday(end)), everyday);
  }
}
console.log("Обмен данными и праздничный календарь проверены.");

import { createHash } from "node:crypto";
import { qrMatrix, readInvitation } from "../src/lib/qr.ts";
const sample = "RB1 192.168.123.123/" + "1234abcd".repeat(4);
const cells = qrMatrix(sample).map(row => row.join("")).join("");
// Контрольная сумма для байтового режима версии 3-L с маской 0.
assert.equal(createHash("sha256").update(cells).digest("hex"), "236d10d833f4dcf785c23098ffa1905f65b1fbd66901508acd798bac815b087c");
assert.equal(readInvitation(sample).ip, "192.168.123.123");
assert.deepEqual(readInvitation(sample), readInvitation(sample.slice(4)));
assert.equal(readInvitation(sample + "/extra"), null);
assert.equal(readInvitation(sample.replace("192.168", "123.123")), null);
assert.equal(readInvitation(sample.replace("192.168", "10.999")), null);
console.log("QR-код и чтение приглашения проверены.");

import { wardrobe, canWear, rewardFor } from "../src/lib/mascot/calendar.ts";
assert.equal(canWear("none", []), true);
for (const { id, need } of wardrobe.filter(item => item.need)) {
  assert.equal(canWear(id, [{ id: need, day: null }]), false);
  assert.equal(canWear(id, [{ id: need, day: "2026-12-01" }]), true);
  assert.equal(rewardFor(need), id);
}
console.log("Открытие наград проверено.");

for (const kind of ["resume", "done", "back", "perfect", "start"]) {
  assert.match(greeting(kind, "ru"), /\p{Script=Cyrillic}/u);
  assert.match(greeting(kind, "en"), /^[^\p{Script=Cyrillic}]+$/u);
}
