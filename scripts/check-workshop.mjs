// Проверяем готовую программу тем же компилятором, что и в лаборатории.
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { recentLessons, weeklySample, weeklyTasks } from "../src/lib/lesson/week.ts";
import { assembly, checkResults, inspection, inspectionNumbers, programFor, englishStamping, stamping, workshop } from "../src/lib/lesson/workshop.ts";

const folder = mkdtempSync(join(tmpdir(), "bolt-orders-"));
function run(expression, task = workshop) {
  const code = task === assembly
    ? assembly.code.replace("    false", "    " + expression)
    : task.id === stamping.id
    ? stamping.code.replace("// Допиши штамп здесь", expression)
    : task === workshop
    ? workshop.code.replace("    0", "    " + expression)
    : inspection.code.replace("// Добавь цикл и проверку здесь", expression);
  const binary = join(folder, process.platform === "win32" ? "example.exe" : "example");
  writeFileSync(join(folder, "main.rs"), programFor(code, task));
  execFileSync("rustc", ["--edition=2024", "-Awarnings", "main.rs", "-o", binary], { cwd: folder });
  return execFileSync(binary, [], { encoding: "utf8", cwd: folder, timeout: 5000 });
}
try {
  assert.equal(checkResults(run("0")).passed, false);
  const wrong = checkResults(run("count * (price + 3)"));
  assert.deepEqual(wrong.rows.map(row => row.correct), [true, false, false, false]);
  const result = run("count * price + 3");
  assert.equal(checkResults(result).passed, true);
  assert.equal(checkResults(run("3 + price * count")).passed, true);
  assert.equal(checkResults(result.trim().replace(/\r?\n/g, "\r\n")).passed, true);
  assert.equal(checkResults(result + "0\n").passed, false);
  assert.equal(checkResults("11\n15\n3\n").passed, false);
  console.log("Проверены расчёты мастерской. Вывод программы", result.trim().split(/\r?\n/));
  assert.deepEqual(inspectionNumbers(9, 3), [3, 6, 9]);
  assert.deepEqual(inspectionNumbers(2, 4), []);
  const solution = "for id in 1..=size { if id % step == 0 { count = count + 1; } }";
  const inspected = run(solution, inspection);
  assert.deepEqual(inspected.trim().split(/\r?\n/), ["0", "3", "2", "5"]);
  assert.ok(checkResults(inspected, inspection).passed);
  const english = checkResults(inspected, inspection, true);
  assert.ok(english.passed);
  assert.equal(english.rows[1].label, "Batch of 9, step 3");
  assert.equal(checkResults(inspected, inspection).rows[1].label, "Партия 9, шаг 3");
  const missingLast = run(solution.replace("..=", ".."), inspection);
  assert.deepEqual(checkResults(missingLast, inspection).rows.map(row => row.correct), [true, false, true, false]);
  assert.equal(checkResults(run("", inspection), inspection).passed, false);
  assert.ok(checkResults(run("let mut i = step; while i <= size { count = count + 1; i = i + step; }", inspection), inspection).passed);
  const assembled = run("if bolt.diameter == 6 { bolt.length == 20 } else { false }", assembly);
  assert.deepEqual(assembled.trim().split(/\r?\n/), ["false", "true", "false", "false"]);
  assert.ok(checkResults(assembled, assembly).passed);
  assert.equal(checkResults(assembled, assembly).rows[1].label, "6 × 20 мм");
  assert.equal(checkResults(assembled, assembly, true).rows[1].label, "6 × 20 mm");
  for (const partial of ["bolt.length == 20", "bolt.diameter == 6", "false"]) {
    assert.equal(checkResults(run(partial, assembly), assembly).passed, false);
  }
  const printed = run('tag.push_str("-OK");', stamping);
  assert.deepEqual(printed.trim().split(/\r?\n/), ["А-OK", "Б-2-OK", "-OK", "Ящик 7-OK"]);
  assert.ok(checkResults(printed, stamping).passed);
  assert.equal(checkResults(printed, stamping).rows[2].label, "Пустая бирка");
  const labels = run('tag.push_str("-OK");', englishStamping);
  assert.deepEqual(labels.trim().split(/\r?\n/), ["A-OK", "B-2-OK", "-OK", "Box 7-OK"]);
  assert.ok(checkResults(labels, englishStamping, true).passed);
  assert.equal(checkResults(printed, englishStamping, true).passed, false);
  assert.equal(checkResults(run("", stamping), stamping).passed, false);
  assert.equal(checkResults(run('tag.push_str("-ОК");', stamping), stamping).passed, false);
  console.log("Проверены четыре бирки и ошибки в штампе.");
  console.log("Проверены партии деталей, обе границы и два решения.");
} finally {
  rmSync(folder, { recursive: true, force: true });
}

// Проверяем границы календарной недели и выбор заданий на обеих платформах.
const ids = recentLessons({
  old: { last_day: "2026-12-26" },
  first: { last_day: "2026-12-27" },
  "s1-07-return": { last_day: "2027-01-02" },
  "s1-06-parameters": { last_day: "2027-01-02" },
  future: { last_day: "2027-01-03" },
}, "2027-01-02");
assert.deepEqual(ids, ["s1-07-return", "s1-06-parameters", "first"]);
assert.equal(weeklySample(ids[0]), workshop.id);
assert.equal(weeklySample("s0-03-terminal"), "s0-02-compiler-errors");
assert.equal(weeklySample("s1-41-project"), "s1-41-project");
const pool = ["write", "spot", "write", "fill"].map((kind, i) => ({ lesson: ids[0], screen: { kind }, i }));
pool.push({ lesson: "first", screen: { kind: "spot" }, i: 4 });
assert.deepEqual(weeklyTasks(ids, pool).map(t => t.i), [2, 4]);
assert.deepEqual(weeklyTasks([], pool), []);
console.log("Проверены подборки недели и переходы в лабораторию.");
