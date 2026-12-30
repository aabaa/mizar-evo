"use strict";

const { constants } = require("node:fs");
const { access, realpath, stat } = require("node:fs/promises");
const path = require("node:path");

// Only the explicit user value from Configuration.inspect is eligible.
async function serverLaunch(setting) {
  const file = setting?.globalValue;
  if (typeof file !== "string" || !path.isAbsolute(file)) return;
  if (process.platform === "win32" && !/^[a-z]:[\\/].*\.exe$/i.test(file)) return;

  try {
    const command = await realpath(file);
    if (!(await stat(command)).isFile()) return;
    await access(command, constants.X_OK);
    return { command, args: ["lsp"], options: { shell: false, stdio: "pipe" } };
  } catch {
    return;
  }
}

async function activate() {
  const { env, window, workspace } = require("vscode");
  if (!workspace.isTrusted || env.remoteName) return;

  const launch = await serverLaunch(workspace.getConfiguration("mizar").inspect("serverPath"));
  // No language client is bundled. Never start an unattended stdio process.
  const guidance = launch ? "" :
    "No executable found. The user setting mizar.serverPath requires an absolute path to a trusted executable. ";
  window.showInformationMessage(
    guidance + "This preview has no Mizar language client. Syntax editing remains available."
  );
}

module.exports = { activate, serverLaunch };
