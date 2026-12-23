// Установщик для обновления должен называться так же, как в приложении.
import { copyFileSync, readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { packages } from "../src/lib/update.ts";

const { version } = JSON.parse(readFileSync("src-tauri/tauri.conf.json", "utf8"));
const target = process.env.CARGO_TARGET_DIR || "src-tauri/target";
const arch = process.argv[2] ?? "x86_64-pc-windows-msvc";
if (!["x86_64-pc-windows-msvc", "x86_64-pc-windows-gnu"].includes(arch)) throw new Error("Нужна сборка Windows x64");
const folder = join(target, arch, "release", "bundle", "nsis");
const installers = readdirSync(folder).filter(name => name.endsWith(`_${version}_x64-setup.exe`));
if (installers.length !== 1) {
  throw new Error(`Ожидался один установщик Windows x64 версии ${version} в ${folder}`);
}
const destination = join(folder, packages.windows);
copyFileSync(join(folder, installers[0]), destination);
console.log(destination);
