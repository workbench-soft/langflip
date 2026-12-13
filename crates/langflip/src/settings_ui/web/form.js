import { state, element, label } from "./state.js";
/** @param {import('./state.js').Snapshot} snapshot @param {boolean} [replace] */
export function show(snapshot, replace = true) {
  if (!replace && state.snapshot) {
    snapshot = { ...snapshot, revision: state.snapshot.revision, values: state.snapshot.values };
  }
  state.snapshot = snapshot;
  document.documentElement.lang = snapshot.locale;
  document.title = label("title");
  for (const node of document.querySelectorAll("[data-label]")) {
    node.textContent = label(node.getAttribute("data-label") ?? "");
  }
  if (replace) {
    const enabled = element("enabled");
    if (enabled instanceof HTMLInputElement) enabled.checked = snapshot.values.enabled;
    const language = element("language");
    if (language instanceof HTMLSelectElement) {
      language.replaceChildren(
        new Option(label("system"), ""),
        ...snapshot.languages.map(([code, name]) => {
          const option = new Option(name, code);
          option.lang = code;
          return option;
        }),
      );
      language.value = snapshot.values.language ?? "";
    }
    for (const key of ["excluded_apps", "keep_words", "fix_words"]) {
      const input = element(key);
      if (input instanceof HTMLTextAreaElement)
        input.value = snapshot.values[
          /** @type {'excluded_apps'|'keep_words'|'fix_words'} */ (key)
        ].join("\n");
    }
    state.dirty = false;
  }
  const permission = snapshot.permissions;
  element("permissions").hidden = !permission;
  element("permission-state").textContent = label(
    permission?.ready
      ? "accessReady"
      : !permission?.accessibility
        ? "accessAccessibility"
        : !permission.monitoring
          ? "accessMonitoring"
          : "accessWaiting",
  );
  if (snapshot.issue) {
    element("error").textContent = `${label("repair")} ${snapshot.issue}`;
    element("error").hidden = false;
  }
}
/** @returns {import('./state.js').Values} */
export function values() {
  const enabled = element("enabled");
  const language = element("language");
  /** @param {string} key */
  const lines = (key) => {
    const input = element(key);
    return input instanceof HTMLTextAreaElement
      ? input.value
          .split(/\r?\n/)
          .map((v) => v.trim())
          .filter(Boolean)
      : [];
  };
  return {
    enabled: enabled instanceof HTMLInputElement && enabled.checked,
    language: language instanceof HTMLSelectElement ? language.value || null : null,
    excluded_apps: lines("excluded_apps"),
    keep_words: lines("keep_words"),
    fix_words: lines("fix_words"),
  };
}
