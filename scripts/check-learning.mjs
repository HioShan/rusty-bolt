// Проверяем переход со старого списка ошибок и подсказки на настоящих сообщениях rustc.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { afterAttempt, focusRound, focusTopics, readMisses } from "../src/lib/lesson/focus.ts";
import { diagnosticTip, firstDiagnostic } from "../src/lib/lesson/diagnostics.ts";

assert.deepEqual(readMisses({}), []);
const old = readMisses(["a", "a", null, { id: "b", rounds: 0 }, { id: "c", rounds: 2.5 }]);
assert.deepEqual(old, [{ id: "a", rounds: 1 }]);
const twice = afterAttempt(old, "a", false, 1);
assert.deepEqual(twice, [{ id: "a", rounds: 2 }]);
assert.deepEqual(readMisses(JSON.parse(JSON.stringify(twice))), twice);
assert.equal(afterAttempt(twice, "a", false, 2), twice);
assert.equal(afterAttempt(twice, "a", true, 3), twice);
assert.deepEqual(afterAttempt(twice, "a", true, 1), []);
assert.equal(afterAttempt(twice, "b", true, 1), twice);

function task(id, lesson, kind = "choice") {
  return { id, lesson, screen: { kind } };
}
const tasks = [task("a", "loops"), task("b", "types"), task("c", "types", "fill"),
  task("d", "loops"), task("e", "loops", "fill"), task("f", "loops", "order")];
const topics = focusTopics(tasks, [...twice, ...readMisses(["b", "c", "retired"])]);
assert.deepEqual(topics.map(t => [t.lesson, t.rounds]), [["types", 2], ["loops", 2]]);
const pending = topics[1].pending;
assert.deepEqual(focusRound(pending, tasks, false), [tasks[0]]);
assert.deepEqual(focusRound(pending, tasks, true).map(t => t.id), ["a", "e", "f"]);
assert.deepEqual(focusRound(topics[0].pending, tasks, true).map(t => t.id), ["b", "c"]);
const frequent = focusTopics(tasks, [...twice, ...readMisses(["d", "e", "f"])]);
assert.deepEqual(focusRound(frequent[0].pending, tasks, true).map(t => t.id), ["a", "d", "e"]);
assert.deepEqual(focusTopics(tasks, readMisses(["retired"])), []);

function compileError(body) {
  const result = spawnSync("rustc", ["--edition=2024", "--color=never", "--emit=metadata", "-o", "-", "-"],
    { encoding: "utf8", timeout: 15000, input: 'fn main() {\n' + body + '\n}' });
  assert.ifError(result.error);
  assert.equal(result.status, 1);
  return result.stderr;
}
const immutable = compileError("    let x = 1;\n    x = 2;");
const missing = compileError("    let x = unknown;");
const combined = (immutable + "\n" + missing).replaceAll("\n", "\r\n");
assert.deepEqual(firstDiagnostic(combined), { id: "E0384", line: 3, column: 5, source: "x = 2;" });
assert.equal(firstDiagnostic(missing).id, "E0425");
assert.equal(firstDiagnostic(compileError('let x: i32 = "text";')).id, "E0308");
assert.equal(firstDiagnostic(compileError("let x = ;")).id, "");
assert.equal(firstDiagnostic(immutable.split("\n")[0] + "\n" + missing), null);
assert.equal(firstDiagnostic(""), null);
for (const id of ["E0308", "E0384", "E0382", "E0425", "E0499", "E0502", "E0609", "E0765"]) {
  assert.notEqual(diagnosticTip(id, true), diagnosticTip("", true));
  assert.doesNotMatch(diagnosticTip(id, true), /[а-яё]/i);
  assert.match(diagnosticTip(id, false), /[а-яё]/i);
}
console.log("Practice history, topic selection and rustc diagnostics passed.");
