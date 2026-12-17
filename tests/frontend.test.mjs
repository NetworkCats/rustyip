import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { runInNewContext } from "node:vm";

const script = readFileSync(new URL("../static/script.js", import.meta.url), "utf8");
const cases = JSON.parse(readFileSync(new URL("./ip-cases.json", import.meta.url), "utf8"));

test("search form agrees with the IP endpoint", () => {
  const error = { hidden: true };
  const input = { addEventListener() {}, setAttribute() {}, focus() {} };
  let submit;
  const form = {
    querySelector: () => input,
    getAttribute: name => name,
    addEventListener: (name, callback) => { if (name === "submit") submit = callback; },
  };
  const document = {
    querySelector: selector => selector === ".search-form" ? form : null,
    getElementById: id => id === "ip-error" ? error : null,
  };
  runInNewContext(script, { document });
  for (const [group, expected] of [
    ["public", null],
    ["nonPublic", "data-msg-non-public"],
    ["invalid", "data-msg-invalid"],
  ]) {
    for (const ip of cases[group]) {
      input.value = ip;
      let blocked = false;
      submit({ preventDefault() { blocked = true; } });
      assert.equal(blocked, expected !== null, ip);
      if (blocked) assert.equal(error.textContent, expected, ip);
    }
  }
});

test("dual-stack requests share a deadline and failures hide the loading state", async () => {
  const calls = [];
  const section = {
    hidden: true,
    classList: { add() {}, remove() {} },
    setAttribute() {}, removeAttribute() {}, replaceChildren() {},
  };
  const root = {
    hasAttribute: () => false,
    getAttribute: key => key === "data-ipv4-domain" ? "v4.example.com" : null,
    querySelector: key => key === ".ip-display" ? { textContent: "2606:4700:4700::1111" } : null,
    querySelectorAll: () => [],
  };
  const document = {
    querySelector: () => null,
    getElementById: id => id === "ip-info-root" ? root : section,
  };
  const fetch = async (url, { signal }) => {
    calls.push({ url, signal });
    if (calls.length === 1) return { ok: true, text: async () => "1.1.1.1\n" };
    throw new Error("timed out");
  };
  runInNewContext(script, { document, fetch, AbortSignal, setTimeout: fn => fn() });
  await new Promise(resolve => setImmediate(resolve));
  assert.deepEqual(calls.map(call => call.url), ["https://v4.example.com/", "/json?ip=1.1.1.1"]);
  assert.ok(calls[0].signal instanceof AbortSignal);
  assert.equal(calls[1].signal, calls[0].signal);
  assert.equal(section.hidden, true);
});
