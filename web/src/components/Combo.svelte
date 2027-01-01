<script lang="ts">
  import { call } from "../lib/core";
  import { find, type Spot } from "../lib/geo";
  import { t } from "../lib/i18n";
  import Icon from "./Icon.svelte";
  // A box you can type in with a list under it. src: sites = saved places and addresses, addr = addresses only, cos = companies.
  let { id, label, value = $bindable(""), src, ph = "", onpick }: { id: string; label: string; value: string; src: "sites" | "addr" | "cos"; ph?: string; onpick?: () => void } = $props();
  type Row = { v: string; hint: string; kind: "saved" | "addr" | "new" };
  let open = $state(false), rows = $state<Row[]>([]), more = $state(false), on = $state(-1), note = $state(""), input: HTMLInputElement, box = $state<HTMLDivElement>();
  let run = 0, late = 0;

  async function load(q: string) {
    const me = ++run;
    clearTimeout(late);
    q = q.trim();
    note = "";
    const saved: Row[] = src === "addr" ? [] : (await call<{ name: string; hint: string }[]>("suggest", { q, what: src })).map((x) => ({ v: x.name, hint: x.hint, kind: "saved" }));
    if (me !== run) return;
    more = saved.length > 30;
    const exact = saved.some((r) => r.v.toLowerCase() === q.toLowerCase());
    const fresh: Row[] = q && !exact && src !== "addr" ? [{ v: q, hint: src === "cos" ? t("Save it as a new company") : t("Save it as a new place"), kind: "new" }] : [];
    rows = [...saved.slice(0, 30), ...fresh];
    on = -1;
    if (src === "cos" || exact || q.length < 3) return;
    late = window.setTimeout(async () => {
      let l: Spot[] = [];
      try { l = await find(q); note = l.length ? t("Addresses from OpenStreetMap, through Photon") : t("No address found yet. Keep typing, or add the city."); } catch { note = t("Address search is not working. You can still type it all."); }
      if (me !== run) return;
      rows = [...rows.filter((r) => r.kind === "saved"), ...l.map((x): Row => ({ v: x.addr, hint: "", kind: "addr" })), ...fresh];
    }, 350);
  }
  function show(all: boolean) { open = true; load(all ? "" : value); }
  function hide() { open = false; run++; clearTimeout(late); }
  function pick(r: Row) { value = r.v; hide(); onpick?.(); input.focus(); }
  function keys(e: KeyboardEvent) {
    if (e.key === "Escape" && open) { hide(); e.stopPropagation(); }
    else if (e.key === "Enter" && open && rows[on]) { e.preventDefault(); pick(rows[on]); }
    else if (e.key === "ArrowDown" || e.key === "ArrowUp") {
      e.preventDefault();
      if (!open) return show(true);
      if (rows.length) on = (on + (e.key === "ArrowDown" ? 1 : on < 0 ? 0 : -1) + rows.length) % rows.length;
      box?.children[on]?.scrollIntoView({ block: "nearest" });
    }
  }
</script>

<div class="f cb" onfocusout={(e) => { if (!e.currentTarget.contains(e.relatedTarget as Node)) hide(); }}>
  <label for={id}><b>{label}</b></label>
  <div class="cbw">
    <input {id} bind:this={input} role="combobox" aria-expanded={open} aria-controls="{id}-l" aria-autocomplete="list" aria-activedescendant={on >= 0 ? `${id}-${on}` : undefined} autocomplete="off" placeholder={ph} {value}
      oninput={(e) => { value = e.currentTarget.value; show(false); onpick?.(); }} onclick={(e) => { if (!open && src !== "addr") { show(true); e.currentTarget.select(); } }} onkeydown={keys} />
    {#if src !== "addr"}<button type="button" tabindex="-1" aria-label={t("Show the list")} onmousedown={(e) => e.preventDefault()} onclick={() => { input.focus(); if (open) hide(); else show(true); }}><Icon n="down" /></button>{/if}
  </div>
  <div class="cbl" id="{id}-l" role="listbox" aria-label={label} hidden={!open || (!rows.length && !note)} bind:this={box}>
    {#each rows as r, i (r.kind + r.v)}
      <button type="button" role="option" id="{id}-{i}" tabindex="-1" aria-selected={r.v === value} class={{ on: i === on }} onmousedown={(e) => e.preventDefault()} onclick={() => pick(r)}>
        <b>{r.kind === "new" ? t("Use “{x}”", { x: r.v }) : r.v}</b>{#if r.hint}<span class="dim sm">{r.hint}</span>{/if}
      </button>
    {/each}
    {#if more}<p class="dim sm">{t("There are more. Type to find one.")}</p>{/if}
    {#if note}<p class="dim sm">{note}</p>{/if}
  </div>
</div>
