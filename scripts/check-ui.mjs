import { readFileSync } from "node:fs";
import { strict as assert } from "node:assert";
import { Script, runInNewContext } from "node:vm";

const read = file => readFileSync(new URL("../" + file, import.meta.url), "utf8");
const html = read("assets/ui/index.html");
const js = read("assets/ui/app.js");
new Script(js);
for (const [, code] of read("assets/renderer/wallpaper.html").matchAll(/<script>([\s\S]*?)<\/script>/g)) {
  new Script(code);
}
const table = runInNewContext("(" + js.match(/const I18N = (\{[\s\S]*?\n  \});/)[1] + ")");
assert.deepEqual(Object.keys(table.en).sort(), Object.keys(table.tr).sort());
for (const [, key] of html.matchAll(/\bdata-i18n(?:-[\w-]+)?="([^"]+)"/g)) {
  assert.ok(key in table.en, "Untranslated attribute " + key);
}
const ids = [...html.matchAll(/\bid="([^"]+)"/g)].map(m => m[1]);
assert.equal(ids.length, new Set(ids).size, "Duplicate DOM ID");
for (const [, id] of js.matchAll(/\$\("([^"]+)"\)/g)) {
  assert.ok(ids.includes(id), "Unknown element " + id);
}
console.log(ids.length, "unique elements,", Object.keys(table.en).length, "keys per language");
