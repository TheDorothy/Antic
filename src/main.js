const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;

let greetInputEl;
let greetMsgEl;

async function greet() {
  // Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
  greetMsgEl.textContent = await invoke("greet", { name: greetInputEl.value });
}

// Handle global shortcut Ctrl+Shift+Z - enter selection mode
async function handleEnterSelectionMode() {
  console.log("Enter selection mode triggered");
  // TODO: Implement selection UI logic
  // This should show the selection overlay and start the capture process
  alert("Selection mode activated! (Selection UI to be implemented)");
}

window.addEventListener("DOMContentLoaded", () => {
  greetInputEl = document.querySelector("#greet-input");
  greetMsgEl = document.querySelector("#greet-msg");
  document.querySelector("#greet-form").addEventListener("submit", (e) => {
    e.preventDefault();
    greet();
  });

  // Listen for global shortcut event from Rust backend
  listen("enter-selection-mode", (event) => {
    console.log("Received enter-selection-mode event:", event.payload);
    handleEnterSelectionMode();
  }).catch((err) => {
    console.error("Failed to listen for shortcut event:", err);
  });
});
