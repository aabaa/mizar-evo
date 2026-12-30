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

function activate(context) {
  const { env, languages, workspace } = require("vscode");
  const status = languages.createLanguageStatusItem("mizar.serverPath", "mizar");
  status.text = "Mizar syntax only";
  let revision = 0;

  async function refresh() {
    const current = ++revision;
    if (!workspace.isTrusted || env.remoteName) {
      status.command = undefined;
      status.detail = !workspace.isTrusted
        ? "Server path checks are disabled in untrusted workspaces."
        : "Server path checks are disabled in remote windows.";
      return;
    }

    status.command = {
      title: "Open Mizar Server Path in User Settings",
      command: "workbench.action.openSettings",
      arguments: ["@id:mizar.serverPath"]
    };
    const setting = workspace.getConfiguration("mizar").inspect("serverPath");
    const file = setting?.globalValue;
    if (file === undefined || file === "") {
      status.detail = "The user setting mizar.serverPath is unset.";
    } else if (typeof file !== "string" || !path.isAbsolute(file)) {
      status.detail = "Use an absolute path to a trusted executable in mizar.serverPath.";
    } else {
      status.detail = "Checking mizar.serverPath…";
      const launch = await serverLaunch(setting);
      if (current !== revision) return;
      status.detail = launch
        ? "Executable found. This preview has no Mizar language client."
        : "mizar.serverPath does not point to an accessible executable file.";
    }
  }

  context.subscriptions.push(
    workspace.onDidChangeConfiguration(event => {
      if (event.affectsConfiguration("mizar.serverPath")) return refresh();
    }),
    workspace.onDidGrantWorkspaceTrust(refresh),
    { dispose() { ++revision; status.dispose(); } }
  );
  return refresh();
}

module.exports = { activate, serverLaunch };
