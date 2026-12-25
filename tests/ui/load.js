// Runs scripts from src/ outside the app, with just enough of a page for their top-level code.
const fs = require('fs');
const path = require('path');
const vm = require('vm');

/** The value of `names`, a comma-separated list, after running the given files of src/. */
module.exports = function load(files, names, globals = {}) {
  const context = vm.createContext({
    window: { __TAURI__: { core: { invoke: () => Promise.resolve() } } },
    document: { querySelector: () => null, querySelectorAll: () => [] },
    ...globals,
  });
  const source = files.map((file) => fs.readFileSync(path.join(__dirname, '../../src', file), 'utf8'));
  return vm.runInContext(`${source.join('\n;\n')}\n;({ ${names} })`, context);
};
