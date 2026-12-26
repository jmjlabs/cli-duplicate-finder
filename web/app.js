import init, { find_virtual_duplicates } from "./pkg/cli_duplicate_finder.js";

const statusEl = document.getElementById("wasmStatus");
const terminalEl = document.getElementById("terminalOut");
const inputEl = document.getElementById("inputText");
const minSizeEl = document.getElementById("minSize");
const mFiles = document.getElementById("mFiles");
const mHashed = document.getElementById("mHashed");
const mGroups = document.getElementById("mGroups");
const mWasted = document.getElementById("mWasted");
let ready = false;

function run() {
  if (!ready) return;
  const res = JSON.parse(find_virtual_duplicates(inputEl.value, Number(minSizeEl.value) || 0));
  terminalEl.textContent = res.report;
  mFiles.textContent = String(res.files);
  mHashed.textContent = String(res.hashed);
  mGroups.textContent = String(res.groups);
  mWasted.textContent = `${res.wasted} B`;
}

inputEl.addEventListener("input", run);
minSizeEl.addEventListener("change", run);
document.getElementById("runBtn").addEventListener("click", run);

init().then(() => {
  ready = true;
  statusEl.textContent = "Rust WASM Ready";
  statusEl.classList.add("ready");
  run();
}).catch((err) => {
  statusEl.textContent = "WASM Load Error";
  terminalEl.textContent = String(err);
});
