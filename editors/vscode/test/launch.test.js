"use strict";

const assert = require("node:assert/strict");
const { realpathSync } = require("node:fs");
const path = require("node:path");
const test = require("node:test");
const { contributes } = require("../package.json");
const { serverLaunch } = require("../extension");

test("one declarative .miz registration keeps editing independent of activation", () => {
  assert.equal(contributes.languages.length, 1);
  const [language] = contributes.languages;
  assert.equal(language.id, "mizar");
  assert.deepEqual(language.extensions, [".miz"]);
  assert.equal(language.configuration, "./language-configuration.json");
  assert.deepEqual(contributes.grammars, [{
    language: language.id,
    scopeName: "source.mizar",
    path: "./syntaxes/mizar.tmLanguage.json"
  }]);
  assert.equal(contributes.configuration.properties["mizar.serverPath"].scope, "machine");
});

test("workspace, folder, language and default values never supply an executable", async () => {
  assert.equal(await serverLaunch(), undefined);
  for (const key of ["defaultValue", "workspaceValue", "workspaceFolderValue",
    "globalLanguageValue", "workspaceLanguageValue", "workspaceFolderLanguageValue"]) {
    assert.equal(await serverLaunch({ [key]: process.execPath }), undefined, key);
  }
});

test("missing, non-executable and command-like user values fail closed", async () => {
  for (const value of [null, {}, "", "mizar", "./mizar", __dirname, __filename,
    path.join(__dirname, "absent-mizar"), process.execPath + " lsp", process.execPath + "\0"]) {
    assert.equal(await serverLaunch({ globalValue: value }), undefined, String(value));
  }
});

test("an explicit executable yields only fixed stdio arguments without running it", async () => {
  const launch = await serverLaunch({
    globalValue: process.execPath,
    workspaceValue: "mizar --other",
    workspaceFolderValue: __filename
  });
  assert.deepEqual(launch, {
    command: realpathSync(process.execPath),
    args: ["lsp"],
    options: { shell: false, stdio: "pipe" }
  });
});
