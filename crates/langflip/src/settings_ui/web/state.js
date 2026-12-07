/** @typedef {{enabled:boolean,language:string|null,excluded_apps:string[],keep_words:string[],fix_words:string[]}} Values */
/** @typedef {{values:Values,revision:string,issue:string|null,writable:boolean,permissions:{accessibility:boolean,monitoring:boolean,ready:boolean}|null,labels:Record<string,string>,languages:[string,string][],locale:string}} Snapshot */
/** @type {{snapshot:Snapshot|null,dirty:boolean,busy:boolean}} */
export const state = { snapshot: null, dirty: false, busy: false };
/** @param {string} id */
export function element(id) {
  const value = document.getElementById(id);
  if (!value) throw new Error(`Missing settings control: ${id}`);
  return value;
}
/** @param {string} key */
export function label(key) {
  const fallback = {
    loading: "Loading settings…",
    request: "Could not load settings. Keep Langflip running and try Reload settings.",
    unconfirmed:
      "Could not confirm this action. Your draft is still here. Reload to check saved settings before trying again.",
  };
  return state.snapshot?.labels[key] ?? fallback[/** @type {keyof typeof fallback} */ (key)] ?? key;
}
/** @param {string} path @param {unknown} [body] */
export async function request(path, body) {
  const response = await fetch(path, {
    method: body === undefined ? "GET" : "POST",
    headers: body === undefined ? {} : { "Content-Type": "application/json" },
    body: body === undefined ? undefined : JSON.stringify(body),
    signal: AbortSignal.timeout(10000),
  });
  /** @type {Snapshot & {error?:string}} */
  const result = await response.json();
  if (!response.ok) throw new Error(label(result.error ?? "request"));
  return result;
}
/** @param {unknown} error */
export function failed(error) {
  const notice = element("error");
  notice.textContent =
    error instanceof Error && error.name === "Error" ? error.message : label("unconfirmed");
  notice.hidden = false;
  notice.focus();
}
/** @param {boolean} busy */
export function pending(busy) {
  state.busy = busy;
  for (const control of document.querySelectorAll("button")) control.disabled = busy;
  const fields = element("fields");
  if (fields instanceof HTMLFieldSetElement) fields.disabled = busy || !state.snapshot?.writable;
}
