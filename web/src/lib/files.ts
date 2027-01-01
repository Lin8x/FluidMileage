// Copying and saving. Everything that gets copied or saved is made by the core.
import { android, call, inApp, shell } from "./core";
import { t } from "./i18n";
import { shut, toast } from "./state.svelte";
import type { Scope } from "./types";

/** Copies text, and the same thing as a table when the other program can take one. */
export async function copy(text: string, done: string, html?: string) {
  let ok = false;
  try {
    if (html && typeof ClipboardItem !== "undefined") await navigator.clipboard.write([new ClipboardItem({ "text/plain": new Blob([text], { type: "text/plain" }), "text/html": new Blob([html], { type: "text/html" }) })]);
    else await navigator.clipboard.writeText(text);
    ok = true;
  } catch {
    const put = (e: ClipboardEvent) => { e.preventDefault(); e.clipboardData?.setData("text/plain", text); if (html) e.clipboardData?.setData("text/html", html); };
    const box = document.createElement("textarea");
    box.value = text;
    (document.querySelector("[role=dialog]") ?? document.body).append(box);
    box.select();
    document.addEventListener("copy", put);
    ok = document.execCommand("copy");
    document.removeEventListener("copy", put);
    box.remove();
  }
  toast(ok ? done : t("Copying did not work. Use Export as file."));
}
export const copyDrives = async (scope: Scope, n: string) => copy(await call("copy", { scope }), t("Copied {x}. Now paste it anywhere.", { x: n }));

const MIME: Record<string, string> = {
  xlsx: "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet", ods: "application/vnd.oasis.opendocument.spreadsheet", csv: "text/csv", tsv: "text/tab-separated-values", html: "text/html", txt: "text/plain", md: "text/markdown",
  json: "application/json", xml: "application/xml", kml: "application/vnd.google-earth.kml+xml", gpx: "application/gpx+xml", geojson: "application/geo+json",
};
/** Saves where the person picks, or opens the phone's share menu. `data` is base64. */
export async function saveFile(name: string, data: string, share = false) {
  const mime = MIME[name.split(".").pop() ?? ""] ?? "application/octet-stream";
  if (!inApp) {
    const a = document.createElement("a");
    a.href = `data:${mime};base64,${data}`;
    a.download = name;
    a.click();
    shut();
    return toast(t("Your file is saved"));
  }
  try {
    if (await shell<boolean>(share && android ? "share_file" : "save_file", { name, data, mime })) { shut(); if (!share) toast(t("Your file is saved")); }
  } catch (e) { toast(t("The file was not saved. {why}", { why: String(e) })); }
}
export const readFile = (f: File) => new Promise<string>((ok, no) => {
  const r = new FileReader();
  r.onload = () => ok(String(r.result).split(",")[1] ?? "");
  r.onerror = () => no(new Error(t("We could not open that file. Try saving it as CSV.")));
  r.readAsDataURL(f);
});

export const KINDS: [string, string, string][] = [["xlsx", t("Excel"), t("Opens in Microsoft Excel")], ["csv", t("CSV"), t("Opens in almost any app")], ["ods", t("OpenDocument"), t("Opens in LibreOffice")], ["html", t("Web page"), t("Good for printing")]];
export const MORE: [string, string, string][] = [["txt", t("Text"), ""], ["tsv", "TSV", ""], ["md", "Markdown", ""], ["json", "JSON", ""], ["xml", "XML", ""]];
export const MAPS: [string, string, string][] = [["kml", "KML", t("Google Earth")], ["gpx", "GPX", t("GPS devices")], ["geojson", "GeoJSON", t("Map apps")]];
export const openUrl = (url: string) => (inApp ? shell("open_url", { url }) : window.open(url, "_blank", "noopener"));
