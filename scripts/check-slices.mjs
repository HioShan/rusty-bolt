// Сверяем каждое положение двух ползунков с безопасной проверкой среза в Rust.
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { layout, readSlice } from "../src/lib/lesson/slices.ts";

const folder = mkdtempSync(join(tmpdir(), "bolt-slices-"));
try {
  const binary = join(folder, process.platform === "win32" ? "ranges.exe" : "ranges");
  writeFileSync(join(folder, "ranges.rs"), `
fn main() {
    let tag = std::env::args().nth(1).unwrap();
    for start in 0..=tag.len() {
        for end in 0..=tag.len() {
            match tag.get(start..end) {
                Some(part) => println!("+{part}"),
                None => println!("-"),
            }
        }
    }
}`);
  execFileSync("rustc", ["ranges.rs", "-o", binary], { cwd: folder });
  for (const tag of ["BOLT-42", "Я-42", "A€🔩"]) {
    const row = layout(tag);
    const expected = execFileSync(binary, [tag], { encoding: "utf8" }).trimEnd().split(/\r?\n/);
    const actual = [];
    for (let start = 0; start <= row.length; start++) {
      for (let end = 0; end <= row.length; end++) {
        const part = readSlice(row, start, end);
        assert.equal(Boolean(part.englishError), Boolean(part.error));
        actual.push(part.error ? "-" : "+" + part.text);
      }
    }
    assert.deepEqual(actual, expected);
    console.log(tag, actual.length);
  }
} finally {
  rmSync(folder, { recursive: true, force: true });
}
