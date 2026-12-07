import { state, element, label, request, failed, pending } from "./state.js";
import { show, values } from "./form.js";
/** @param {() => Promise<void>} action */
async function run(action) {
  if (state.busy) return;
  const focus = document.activeElement;
  pending(true);
  element("error").hidden = true;
  try {
    await action();
  } catch (error) {
    element("status").textContent = state.dirty ? label("unsaved") : "";
    failed(error);
  } finally {
    pending(false);
    if (document.activeElement === document.body && focus instanceof HTMLElement) focus.focus();
  }
}
async function reload() {
  if (state.dirty && !confirm(label("discard"))) return;
  await run(async () => {
    element("status").textContent = label("loading");
    show(await request("api"));
    element("status").textContent = label("loaded");
  });
}
element("settings").addEventListener("input", () => {
  state.dirty = true;
  element("status").textContent = label("unsaved");
});
element("settings").addEventListener("submit", (event) => {
  event.preventDefault();
  void run(async () => {
    element("status").textContent = label("saving");
    show(await request("api", { revision: state.snapshot?.revision, values: values() }));
    element("status").textContent = label("saved");
  });
});
element("reload").addEventListener("click", () => void reload());
element("check").addEventListener(
  "click",
  () =>
    void run(async () => {
      show(await request("api"), false);
    }),
);
for (const button of document.querySelectorAll("[data-open]")) {
  button.addEventListener(
    "click",
    () =>
      void run(async () => {
        await request(button.getAttribute("data-open") ?? "", {});
        element("status").textContent = label("opened");
      }),
  );
}
window.addEventListener("beforeunload", (event) => {
  if (state.dirty || state.busy) {
    event.preventDefault();
    event.returnValue = "";
  }
});
void reload();
