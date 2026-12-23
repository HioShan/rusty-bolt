import assert from "node:assert/strict";
import { translateStatus } from "../src/lib/status.ts";
import messages from "../content/en/messages.json" with { type: "json" };
import {
  checkDue, saveRelease, readRelease, describe, fetchRelease, latestUrl, newer, packages,
  preview, repository, GitHubLimit, releaseNotes, retryTime, validRetry,
} from "../src/lib/update.ts";

const notes = "New hats\r\n\r\n---\r\n\r\nПо-русски\r\n\r\nНовые шапки";
assert.equal(releaseNotes(notes, "en"), "New hats");
assert.equal(releaseNotes(notes, "ru"), "Новые шапки");
assert.equal(releaseNotes(notes.replace("По-русски", "## По-русски"), "ru"), "Новые шапки");
assert.equal(releaseNotes("Only English", "ru"), "Only English");
assert.equal(releaseNotes("News\n---\nDownloads", "en"), "News\n---\nDownloads");
assert.equal(releaseNotes("News\n---\nПо-русски\n", "en"), "News\n---\nПо-русски\n");

assert.ok(newer("v0.10.0", "0.9.9"));
assert.ok(!newer("0.2.0", "0.2.0"));
assert.ok(!newer("v0.1.9", "0.2.0"));
for (const tag of ["v2", "v2.0.0-beta", "2.0.0/file", "v02.0.1"]) {
  assert.throws(() => newer(tag, "0.2.0"));
}
const release = {
  draft: false, prerelease: false, tag_name: "v1.0.0",
  assets: [{ name: packages.android, size: 12, state: "uploaded",
    digest: "sha256:" + "a".repeat(64), browser_download_url: "https://example.invalid" }],
};
for (const field of ["draft", "prerelease"]) {
  assert.throws(() => describe({ ...release, [field]: true }, "0.2.0", "android"));
}
assert.equal(describe(release, "0.2.0", "linux").file, null);
const file = describe(release, "0.2.0", "android").file;
assert.equal(file.url, repository + "/releases/download/v1.0.0/" + packages.android);
assert.equal(file.digest, "a".repeat(64));
for (const platform of Object.keys(packages)) {
  assert.equal(preview("0.2.0", platform).file.name, packages[platform]);
}
// Проверяем повторное открытие, установку новой версии, порчу памяти и перевод часов.
const day = 86400000;
const limit = { "x-ratelimit-remaining": "0", "x-ratelimit-reset": String(day / 1000 + 300) };
assert.equal(retryTime(new Headers(limit), day), day + 300_000);
assert.equal(retryTime(new Headers({ ...limit, "retry-after": "120" }), day), day + 120_000);
assert.equal(retryTime(new Headers({ "retry-after": "garbage" }), day), day + 60_000);
assert.equal(retryTime(new Headers({ "x-ratelimit-reset": "87000" }), day), day + 60_000);
assert.equal(retryTime(new Headers(limit), day * 2), day * 2 + 60_000);
assert.ok(validRetry(day + 1, day));
for (const value of [day, day - 1, day * 2 + 1, NaN, Infinity]) assert.ok(!validRetry(value, day));
assert.ok(!checkDue(2 * day, day + 1, 0));
assert.ok(!checkDue(2 * day, 0, day + 1));
assert.ok(checkDue(2 * day, day, 0));
assert.ok(checkDue(day, day + 1, NaN));
const cached = saveRelease(describe(release, "0.11.10", "android"), day);
assert.deepEqual(readRelease(cached, "0.11.10", "android", day).release.file, file);
assert.equal(readRelease(cached, "1.0.0", "android", day).release.available, false);
assert.equal(readRelease(cached, "0.11.10", "windows", day).release.file, null);
assert.equal(readRelease(cached, "0.11.10", "android", 1), null);
assert.equal(readRelease("bad json", "1.0.0", "android", day), null);
assert.equal(readRelease(cached.replace("v1.0.0", "../other"), "0.11.10", "android", day), null);
const original = globalThis.fetch;
try {
  for (const [status, message] of [[404, /недоступен/], [403, /отклонил/], [429, /ограничил/], [500, /не ответил/]]) {
    globalThis.fetch = async () => new Response(null, { status });
    await assert.rejects(fetchRelease("0.2.0", "linux"), message);
  }
  for (const [status, headers, message] of [
    [403, { "x-ratelimit-remaining": "0" }, ""],
    [403, {}, "You have exceeded a secondary rate limit."],
    [429, { "retry-after": "100" }, ""],
  ]) {
    globalThis.fetch = async () => Response.json({ message }, { status, headers });
    const earliest = Date.now() + (status === 429 ? 100_000 : 60_000);
    await assert.rejects(fetchRelease("1.0.0", "linux"),
      error => error instanceof GitHubLimit && error.retryAt >= earliest);
  }
  globalThis.fetch = async () => new Response("<html>");
  await assert.rejects(fetchRelease("1.0.0", "linux"), /стабильного/);
  globalThis.fetch = async () => { throw new TypeError("offline"); };
  await assert.rejects(fetchRelease("1.0.0", "linux"), /без интернета/);
  // Истечение срока запроса проверяем без реального ожидания и сети.
  const realTimer = globalThis.setTimeout;
  try {
    let expire;
    globalThis.setTimeout = (callback, delay) => {
      assert.equal(delay, 12_000);
      expire = callback;
    };
    globalThis.fetch = async (_url, { signal }) => {
      assert.equal(signal.aborted, false);
      expire();
      signal.throwIfAborted();
    };
    await assert.rejects(fetchRelease("1.0.0", "linux"), /долго не отвечает/);
  } finally {
    globalThis.setTimeout = realTimer;
  }
  globalThis.fetch = async (url, options) => {
    assert.equal(options.redirect, "error");
    assert.equal(url, latestUrl);
    assert.equal(options.credentials, "omit");
    assert.equal(options.referrerPolicy, "no-referrer");
    assert.equal(options.cache, "no-store");
    return Response.json(release);
  };
  assert.ok((await fetchRelease("0.2.0", "android")).available);
  const assets = Object.values(packages).map(name => ({ name, size: 1024, state: "uploaded" }));
  for (const [installed, tag, available] of [
    ["0.11.10", "v1.0.0", true], ["1.0.0", "v1.0.0", false],
    ["1.0.0", "v1.0.1", true], ["1.0.0", "v0.11.10", false],
  ]) {
    globalThis.fetch = async () => Response.json({ ...release, tag_name: tag, assets });
    for (const [platform, name] of Object.entries(packages)) {
      const result = await fetchRelease(installed, platform);
      assert.equal(result.available, available);
      assert.equal(result.file.url, repository + "/releases/download/" + tag + "/" + name);
    }
  }
} finally {
  globalThis.fetch = original;
}
console.log("Проверены версии, сборки, демонстрация и ответы GitHub.");

// Проверяем подготовку пакета в отдельной временной папке без запуска установщика.
const { mkdtempSync, mkdirSync, readFileSync, rmSync, writeFileSync } = await import("node:fs");
const { join } = await import("node:path");
const { tmpdir } = await import("node:os");
const { spawnSync } = await import("node:child_process");
const target = mkdtempSync(join(tmpdir(), "bolt-win-"));
try {
  const { version } = JSON.parse(readFileSync("src-tauri/tauri.conf.json", "utf8"));
  assert.equal(JSON.parse(readFileSync("package.json", "utf8")).version, version);
  const lock = JSON.parse(readFileSync("package-lock.json", "utf8"));
  assert.equal(lock.version, version);
  assert.equal(lock.packages[""].version, version);
  for (const file of ["Cargo.toml", "Cargo.lock"]) {
    const rust = readFileSync("src-tauri/" + file, "utf8");
    assert.equal(rust.match(/name = "rusty-bolt"\s+version = "([^"]+)"/)?.[1], version, file);
  }
  for (const arch of ["x86_64-pc-windows-msvc", "x86_64-pc-windows-gnu"]) {
    const folder = join(target, arch, "release/bundle/nsis");
    mkdirSync(folder, { recursive: true });
    const prepare = () => spawnSync(process.execPath, ["scripts/windows-installer.mjs", arch], {
      env: { ...process.env, CARGO_TARGET_DIR: target }, encoding: "utf8",
    });
    writeFileSync(join(folder, "Rusty Bolt_0.0.1_x64-setup.exe"), "old");
    assert.equal(prepare().status, 1);
    writeFileSync(join(folder, `Rusty Bolt_${version}_x64-setup.exe`), "new");
    const result = prepare();
    assert.equal(result.status, 0, result.stderr);
    assert.equal(readFileSync(join(folder, packages.windows), "utf8"), "new");
  }
  const windowsRelease = { ...release, assets: [...release.assets, { name: packages.windows, size: 3, state: "uploaded" }] };
  assert.equal(describe(windowsRelease, version, "windows").file.name, packages.windows);
} finally {
  rmSync(target, { recursive: true, force: true });
}

for (const [ru, en] of Object.entries(messages)) {
  assert.doesNotMatch(en, /\p{Script=Cyrillic}/u);
  assert.equal(translateStatus(ru, "en"), en);
  assert.equal(translateStatus("Error: " + ru, "en"), en);
  assert.equal(translateStatus(ru, "ru"), ru);
}
assert.equal(translateStatus("не получилось записать прогресс: disk full", "en"), "Couldn’t save progress: disk full");
assert.equal(translateStatus("Error: unknown", "en"), "Error: unknown");
console.log("Проверены переводы сообщений синхронизации, прогресса и обновлений.");

// Новые сообщения должны попадать в словарь, даже если тест ещё не вызвал эту ошибку.
for (const file of ["src/lib/update.ts", "src/lib/sync.ts", "src/lib/sync.svelte.ts",
  "src/lib/ui/PairScanner.svelte", "src/routes/settings/+page.svelte"]) {
  const source = readFileSync(file, "utf8");
  const statuses = /(?:throw new Error\(|(?:message|transferNote) = )"([^"]+)"/g;
  for (const [, text] of source.matchAll(statuses)) {
    if (/\p{Script=Cyrillic}/u.test(text)) {
      assert.ok(Object.hasOwn(messages, text), `Нет перевода в ${file} — ${text}`);
    }
  }
}
