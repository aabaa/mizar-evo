"use strict";

const assert = require("node:assert/strict");
const { constants, readFileSync } = require("node:fs");
const path = require("node:path");
const test = require("node:test");
const vm = require("node:vm");

const source = readFileSync(require.resolve("../extension"), "utf8");
const denied = path.join(path.dirname(process.execPath), "denied.exe");

function host() {
  const subscriptions = [];
  const details = [];
  const probes = [];
  let delay;
  const status = {
    set detail(value) { details.push(value); },
    get detail() { return details.at(-1); },
    dispose() { this.disposed = true; }
  };
  const workspace = {
    isTrusted: true,
    getConfiguration(section) {
      assert.equal(section, "mizar");
      return {
        inspect(key) {
          assert.equal(key, "serverPath");
          return workspace.setting;
        }
      };
    },
    onDidChangeConfiguration(listener) {
      this.changed = listener;
      return { dispose() { delete workspace.changed; } };
    },
    onDidGrantWorkspaceTrust(listener) {
      this.granted = listener;
      return { dispose() { delete workspace.granted; } };
    }
  };
  const env = {};
  const modules = {
    vscode: { env, workspace, languages: {
      createLanguageStatusItem(id, selector) {
        assert.equal(id, "mizar.serverPath");
        assert.equal(selector, "mizar");
        return status;
      }
    } },
    "node:path": path,
    "node:fs": { constants },
    "node:fs/promises": {
      async realpath(file) {
        probes.push(file);
        const pending = delay;
        delay = undefined;
        await pending;
        return file;
      },
      stat() { return { isFile: () => true }; },
      access(file, mode) {
        assert.equal(mode, constants.X_OK);
        if (file !== process.execPath) throw new Error("EACCES");
      }
    }
  };
  const extension = {};
  vm.runInNewContext(source, {
    module: extension, process: { platform: process.platform },
    require(name) {
      assert.ok(Object.hasOwn(modules, name), name);
      return modules[name];
    }
  });
  return {
    workspace, env, status, details, probes,
    delayNextProbe() {
      let release;
      delay = new Promise(resolve => { release = resolve; });
      return release;
    },
    activate: () => extension.exports.activate({ subscriptions }),
    change(value, key = "mizar.serverPath") {
      workspace.setting = { globalValue: value };
      return workspace.changed({ affectsConfiguration: name => name === key });
    },
    dispose: () => subscriptions.forEach(item => item.dispose())
  };
}

test("only an explicit user path can change syntax-only status", async () => {
  const { workspace, status, activate, change, probes } = host();
  const { configuration } = require("../package.json").contributes;
  assert.equal(configuration.properties["mizar.serverPath"].scope, "machine");
  workspace.setting = {
    defaultValue: process.execPath, workspaceValue: process.execPath,
    workspaceFolderValue: process.execPath, globalLanguageValue: process.execPath
  };
  await activate();
  assert.match(status.text, /syntax only/);
  assert.match(status.detail, /unset/);
  assert.equal(status.command.command, "workbench.action.openSettings");
  assert.deepEqual([...status.command.arguments], ["@id:mizar.serverPath"]);
  await change("./mizar");
  assert.match(status.detail, /absolute path/);
  await change(process.execPath, "mizar.other");
  assert.match(status.detail, /absolute path/);
  assert.deepEqual(probes, []);
  await change(denied);
  assert.match(status.detail, /accessible executable/);
  await change(process.execPath);
  assert.match(status.detail, /no Mizar language client/);
  await change("");
  assert.match(status.detail, /unset/);
  assert.deepEqual(probes, [denied, process.execPath]);
});

test("untrusted and remote windows skip inspection and expose no action", async () => {
  const { workspace, env, status, activate, change, probes } = host();
  const inspect = workspace.getConfiguration;
  workspace.getConfiguration = () => assert.fail("unexpected settings read");
  workspace.isTrusted = false;
  await activate();
  assert.match(status.detail, /untrusted/);
  assert.equal(status.command, undefined);
  await change(process.execPath);
  workspace.isTrusted = true;
  env.remoteName = "ssh-remote";
  await workspace.granted();
  assert.match(status.detail, /remote/);
  assert.equal(status.command, undefined);
  assert.deepEqual(probes, []);
  env.remoteName = undefined;
  workspace.getConfiguration = inspect;
  await workspace.granted();
  assert.match(status.detail, /no Mizar language client/);
});

test("late success and failure cannot publish stale details, even temporarily", async () => {
  const { workspace, status, activate, change, delayNextProbe, details } = host();
  const finishFirst = delayNextProbe();
  workspace.setting = { globalValue: process.execPath };
  const first = activate();
  assert.match(status.detail, /Checking/);
  await change("relative");
  assert.match(status.detail, /absolute path/);
  const count = details.length;
  finishFirst();
  await first;
  assert.equal(details.length, count);

  const finishSecond = delayNextProbe();
  const second = change(denied);
  assert.match(status.detail, /Checking/);
  await change(process.execPath);
  assert.match(status.detail, /no Mizar language client/);
  const updated = details.length;
  finishSecond();
  await second;
  assert.equal(details.length, updated);
});

test("disposal removes listeners and invalidates a pending probe", async () => {
  const { workspace, activate, delayNextProbe, status, details, dispose } = host();
  workspace.setting = { globalValue: process.execPath };
  const finish = delayNextProbe();
  const pending = activate();
  const count = details.length;
  dispose();
  assert.equal(status.disposed, true);
  assert.equal(workspace.changed, undefined);
  assert.equal(workspace.granted, undefined);
  finish();
  await pending;
  assert.equal(details.length, count);
});
