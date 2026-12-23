// Development only. Run with jsdom installed in target/ui-test.
const { JSDOM } = require("../target/ui-test/node_modules/jsdom");
const fs = require("node:fs");
const assert = require("node:assert/strict");

for (const language of ["en", "tr"]) {
  const { window } = new JSDOM(fs.readFileSync("assets/ui/index.html", "utf8"), {
    runScripts: "outside-only", pretendToBeVisual: true, url: "http://localhost/",
  });
  const get = id => window.document.getElementById(id);
  let receive;
  const sent = [];
  window.chrome = { webview: {
    addEventListener: (_, callback) => { receive = data => callback({ data }); },
    postMessage: raw => sent.push(JSON.parse(raw)),
  }};
  window.HTMLElement.prototype.scrollIntoView = () => {};
  window.addEventListener("error", e => { throw e.error; });
  window.eval(fs.readFileSync("assets/ui/app.js", "utf8"));
  assert.equal(sent.pop().cmd, "request_state");
  const assignment = { wallpaper_id: "one", fit: "cover", muted: true, volume: 70, speed: 1 };
  const config = {
    general: { language }, performance: {}, game_mode: {},
    monitor_layout_mode: "per_monitor", monitor_assignments: { A: assignment },
    playlists: {}, library: ["one", "two"].map(id => ({ id, name: id, source: id, kind: "builtin" })),
  };
  const snapshot = {
    event: "state_snapshot", config, diagnostics: { feedback_direct_configured: true },
    monitors: [{ id: "A", index: 0, is_primary: true, width: 1920, height: 1080, x: 0, y: 0,
      friendly_name: "Monitor", assignment, run_state: { state: "playing" } }],
  };
  receive(snapshot);
  assert.equal(window.document.documentElement.lang, language);
  for (const id of ["one", "two"]) {
    assert.equal(get("playlist-enabled").disabled, true);
    get("playlist-add").click();
    const event = sent.pop();
    assert.equal(event.cmd, "set_playlist");
    assert.equal(event.target_monitor_id, "A");
    assert.equal(event.playlist.ids.at(-1), id);
    config.playlists.A = event.playlist;
    receive(snapshot);
  }
  get("playlist-enabled").click();
  assert.equal(sent.pop().playlist.enabled, true);
  get("playlist-next").click();
  assert.equal(sent.pop().cmd, "next_wallpaper");
  receive({ event: "playlist_advanced", key: "A", assignment: { ...assignment, wallpaper_id: "two" } });
  assert.match(get("playlist-items").querySelector("[aria-current]").textContent, /two/);
  get("playlist-items").querySelectorAll("button")[1].click();
  assert.deepEqual(sent.pop().playlist.ids, ["two", "one"]);
  receive({ event: "update_check_result", result: { update_available: true, latest_version: "v3.0.0" } });
  assert.equal(get("update-banner").hidden, false);
  get("banner-review").click();
  assert.equal(get("tab-general").hidden, false);
  assert.equal(get("btn-install-update").hidden, true);
  get("banner-dismiss").click();
  assert.equal(get("update-banner").hidden, true);
  assert.equal(get("fb-email-fields").hidden, false);
  assert.equal(get("fb-upload-fields").hidden, true);
  get("fb-message").value = "test";
  get("btn-fb-submit").click();
  const submission = sent.pop();
  assert.equal(submission.cmd, "send_direct_feedback");
  assert.equal(submission.include_diag, false);
  assert.equal(submission.email, "");
  receive({ event: "feedback_send_result", ok: false });
  assert.equal(get("fb-message").value, "test");
  get("btn-fb-submit").click();
  receive({ event: "feedback_send_result", ok: true });
  assert.equal(get("fb-message").value, "");
  window.close();
  console.log(language, "panel interactions passed");
}
