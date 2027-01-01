<script lang="ts">
  import { call, type Json } from "../lib/core";
  import { say } from "../lib/dates";
  import { dist, drives, num, trip } from "../lib/fmt";
  import { readFile } from "../lib/files";
  import { t } from "../lib/i18n";
  import { edit } from "../lib/state.svelte";
  import Btn from "../components/Btn.svelte";
  import Icon from "../components/Icon.svelte";
  import Sheet from "../components/Sheet.svelte";
  let { s }: { s: { what: "places" | "trips"; text?: string } } = $props();
  const trips = $derived(s.what === "trips");
  // svelte-ignore state_referenced_locally
  let text = $state(s.text ?? ""), data = $state(""), file = $state(""), err = $state(""), r = $state<{ rows: Json[]; n: number; dup: number; skipped: number } | null>(null), run = 0;
  const args = $derived(data ? { what: s.what, data } : { what: s.what, text });
  $effect(() => {
    const a = args, me = ++run;
    err = ""; r = null;
    if (!data && !text.trim()) return;
    const wait = setTimeout(async () => { try { const x = await call("paste", a); if (me === run) r = x; } catch (e) { if (me === run) err = (e as Error).message; } }, 200);
    return () => clearTimeout(wait);
  });
  async function pick(e: Event & { currentTarget: HTMLInputElement }) {
    const f = e.currentTarget.files?.[0];
    if (!f) return;
    try { data = await readFile(f); file = f.name; text = ""; } catch (x) { err = (x as Error).message; }
  }
  const example = () => { data = ""; text = trips ? "Date,From,To,Miles\n2026-12-28,Northbeam Depot,Ashdown School,13.5\n2026-12-29,Ashdown School,Lowell Street Garage,4.2" : "Lowell Street Garage: 12 Lowell Street, Larkfield\nNorth Yard: 5 Copper Lane, Larkfield\nKiln Street Clinic: 410 Kiln Street, Larkfield"; };
  const word = (n: number) => (trips ? drives(n) : t(n === 1 ? "{n} new place" : "{n} new places", { n: num(n) }));
</script>

{#snippet foot()}<Btn c="p" label={r?.n ? t("Add {x}", { x: word(r.n) }) : t("Add")} dis={!r?.n} onclick={() => edit("paste_save", args)} />{/snippet}
<Sheet title={trips ? t("Bring in old drives") : t("Paste a list of places")} {foot}>
  <p>{trips ? t("Copy the rows from your spreadsheet or old app. Then paste them here.") : t("Copy addresses from anywhere. Then paste them here, one on each line.")}</p>
  {#if data}<p class="note row"><span class="sp">{file}</span><Btn c="t" label={t("Remove")} onclick={() => { data = ""; file = ""; }} /></p>
  {:else}<label class="f"><span class="vh">{t("Paste here")}</span><textarea rows={r ? 4 : 6} placeholder={trips ? t("Date, From, To, Miles") : "Ashdown School: 120 Orchard Avenue\n58 Tannery Way, Larkfield"} bind:value={text}></textarea></label>{/if}
  <div class="acts"><label class="b pf"><Icon n="in" /><span>{t("Pick a file")}</span><input type="file" accept=".csv,.tsv,.txt,.json,.geojson,.kml,.gpx,.xlsx,.ods,.xls" onchange={pick} /></label>{#if !r && !data}<Btn c="t" label={t("Show me an example")} onclick={example} />{/if}</div>
  {#if err}<p class="note" role="alert">{err}</p>{/if}
  {#if r}
    <div aria-live="polite">
      <h2>{r.n ? t("We found {x}", { x: word(r.n) }) : t("Nothing new here")}</h2>
      {#if r.dup}<p class="dim sm">{t(r.dup === 1 ? "You already have {n} of them. We will skip it." : "You already have {n} of them. We will skip those.", { n: num(r.dup) })}</p>{/if}
      {#if r.skipped}<p class="dim sm">{t(r.skipped === 1 ? "We could not read {n} line." : "We could not read {n} lines.", { n: num(r.skipped) })}</p>{/if}
      {#each r.rows as x, i (i)}<div class="li"><span class="sp"><b>{trips ? trip({ fromName: x.from, toName: x.to }) : x.name || x.addr}</b><span class="dim sm">{trips ? say(x.day, { month: "short", day: "numeric", year: "numeric" }) : x.name ? x.addr : ""}</span></span>{#if trips}<span class="num">{dist(x.mi)}</span>{/if}</div>{/each}
      {#if r.n > r.rows.length}<p class="dim sm">{t("and {n} more", { n: num(r.n - r.rows.length) })}</p>{/if}
    </div>
  {/if}
</Sheet>
