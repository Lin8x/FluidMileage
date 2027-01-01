<script lang="ts">
  import { onMount } from "svelte";
  import { call, type Json } from "../lib/core";
  import { clockMs, dayMs } from "../lib/dates";
  import { at, mapDrive } from "../lib/geo";
  import { cash, counts, currencies, dist, HOW, unit, v1, val } from "../lib/fmt";
  import { t } from "../lib/i18n";
  import { edit, S, shut, toast } from "../lib/state.svelte";
  import type { Trip } from "../lib/types";
  import Btn from "../components/Btn.svelte";
  import Combo from "../components/Combo.svelte";
  import Field from "../components/Field.svelte";
  import GMap from "../components/GMap.svelte";
  import Here from "../components/Here.svelte";
  import Map from "../components/Map.svelte";
  import Picks from "../components/Picks.svelte";
  import Sheet from "../components/Sheet.svelte";
  import Switch from "../components/Switch.svelte";
  import Tag from "../components/Tag.svelte";
  import Tags from "../components/Tags.svelte";
  import { unpack } from "../lib/map";

  let { s }: { s: { id?: number; from?: string; to?: string; date?: string; time?: string } } = $props();
  // svelte-ignore state_referenced_locally
  const id = s.id;
  let v = $state<Trip | null>(null), ready = $state(!id), open = $state(false), kindSet = $state(!!id), saving = false;
  // svelte-ignore state_referenced_locally
  let d = $state({ from: s.from ?? "", to: s.to ?? "", date: s.date ?? S.now, time: s.time ?? "09:00", dist: "" as string | number, kind: "client", car: "1", cnt: true, purpose: "", ticket: "", parking: "" as string | number, tolls: "" as string | number, pcur: S.set.cur, o1: "" as string | number, o2: "" as string | number, back: false });
  /** gps = the phone counted it, auto = worked out from two places, hand = typed */
  let mode = $state<"gps" | "auto" | "hand">("auto");
  let est = $state<{ mi: number | null; how: string | null; kind: string | null; from: Json; to: Json } | null>(null), run = 0;

  onMount(async () => {
    if (!id) return;
    try { v = await call<Trip>("trip", { id }); } catch (e) { shut(); return toast((e as Error).message); }
    const o = (x?: number | null) => (x == null ? "" : v1(x));
    d = { from: v.fromName, to: v.toName, date: v.day, time: v.hm, dist: v1(v.mi), kind: v.kind ?? "", car: v.car || "1", cnt: !v.off && v.why !== "late", purpose: v.purpose, ticket: v.ticket, parking: v.parking || "", tolls: v.tolls || "", pcur: v.pcur || S.set.cur, o1: o(v.odo1), o2: o(v.odo2), back: false };
    mode = v.src === "auto" && Math.abs(v.mi - v.gps) < 0.04 ? "gps" : "hand";
    ready = true;
  });
  $effect(() => {
    const a = { from: d.from.trim(), to: d.to.trim(), fromAt: at(d.from), toAt: at(d.to) }, me = ++run;
    if (!ready || !a.from || !a.to) { est = null; if (mode === "auto") d.dist = ""; return; }
    const wait = setTimeout(async () => {
      const r = await call("miles", a).catch(() => null);
      if (me !== run || !r) return;
      est = r;
      if (mode === "auto") d.dist = r.mi ? v1(r.mi) : "";
      if (!kindSet && r.kind) d.kind = r.kind;
    }, 120);
    return () => clearTimeout(wait);
  });
  const lock = $derived(!!v?.sent && S.set.lock && !open);
  const pays = $derived(counts(d.kind, est?.from?.type === "Home"));
  const odo = $derived(S.set.odo && !id);
  const ok = $derived(!!d.from.trim() && !!d.to.trim() && !!d.date && (odo ? val(d.o2) > val(d.o1) : val(d.dist) > 0) && !(S.set.needT && pays && !d.ticket.trim()));
  const better = $derived(v?.src === "auto" ? v.gps : est?.mi ?? null);
  const hist = $derived(v ? [[v.made, v.src === "auto" ? t("Counted by GPS: {x}", { x: dist(v.gps) }) : `${HOW[v.src]}: ${dist(v.gps)}`], ...(v.hist ?? []), ...(v.sent ? [[v.sent, t("Marked as sent")]] : [])] as [number, string][] : []);
  const url = $derived(mapDrive({ name: d.from, ...(est?.from ?? {}) }, { name: d.to, ...(est?.to ?? {}) }));
  const path = $derived(v?.path ? v.path.split("\n").flatMap(unpack) : []);

  async function send() {
    if (saving) return;
    saving = true;
    const day = d.date;
    if (await edit("save_trip", { ...$state.snapshot(d), id, fromAt: at(d.from), toAt: at(d.to), unlocked: open })) { if (day <= S.now) S.day = day; }
    saving = false;
  }
</script>

{#snippet foot()}
  {#if lock}<Btn g="lock" label={t("Unlock to change it")} onclick={() => { open = true; }} />
  {:else}
    {#if id}<Btn c="d" g="trash" label={t("Delete")} onclick={() => edit("delete_trip", { id, unlocked: open })} />{/if}
    <Btn c="p" label={t("Save")} dis={!ok} onclick={send} />
  {/if}
{/snippet}

<Sheet title={id ? t("This drive") : t("Add a drive")} {foot}>
  {#if ready}
    {#if v}<div><Tag text={v.num} /> <Tags {v} /></div>{/if}
    {#if lock}<p class="note">{t("You sent this drive, so it is locked.")}</p>{/if}
    <fieldset disabled={lock}>
      <div>
        <Combo id="f-from" label={t("Where did you start?")} bind:value={d.from} src="sites" ph={t("Pick a place or type an address")} />
        {#if !id}<Here onfound={async (a) => { const p = await call("find", { q: a }); d.from = p?.name ?? a; }} />{/if}
      </div>
      <Combo id="f-to" label={t("Where did you go?")} bind:value={d.to} src="sites" ph={t("Pick a place or type an address")} />
      {#if S.set.odo}
        <div class="two"><Field label={t("Dashboard number at the start")} type="number" bind:value={d.o1} /><Field label={t("Dashboard number at the end")} type="number" bind:value={d.o2} /></div>
      {/if}
      {#if !odo}
        <div>
          <Field label={t("How many {unit}?", { unit: unit() })} type="number" bind:value={d.dist} oninput={() => { mode = "hand"; }} />
          <div class="dim sm mi" aria-live="polite">
            {#if mode === "gps"}<Tag text={t("Auto")} /> {t("Counted by GPS. You can change it.")}
            {:else if mode === "auto" && est?.mi}<Tag text={t("Auto")} /> {est.how === "past" ? t("The same as your last drive there. You can change it.") : t("This is a rough guess. Check it.")}
            {:else if val(d.dist) > 0}<Tag text={t("By hand")} /> {t("You typed this.")}{#if better && v1(better) !== val(d.dist)}{" "}<Btn c="t" label={t("Use {x}", { x: dist(better) })} onclick={() => { mode = v?.src === "auto" ? "gps" : "auto"; d.dist = v1(better); }} />{/if}
            {:else if d.from.trim() && d.to.trim()}{t("We do not know how far that is yet, so type it.")}
            {:else}{t("We work this out when you pick two places.")}{/if}
          </div>
        </div>
      {/if}
      <div class="two"><Field label={t("Day")} type="date" max={S.now} bind:value={d.date} /><Field label={t("Time")} type="time" bind:value={d.time} /></div>
      <Picks label={t("What was it for?")} opts={S.set.kinds.map((k) => [k.id, k.name])} value={d.kind} onpick={(k) => { d.kind = k; kindSet = true; }} />
      {#if S.set.me.c2}<Picks label={t("Which car?")} opts={[["1", S.set.me.c1], ["2", S.set.me.c2]]} value={d.car} onpick={(k) => { d.car = k; }} />{/if}
      {#if !id && !S.set.odo}<Switch label={t("I drove back too")} hint={t("Adds the drive back for you")} on={d.back} ontoggle={(x) => { d.back = x; }} />{/if}
      {#if pays}<Switch label={t("Count this drive")} hint={d.cnt ? t("It is in your total") : t("It is left out of your total")} on={d.cnt} ontoggle={(x) => { d.cnt = x; }} />
      {:else}<p class="dim sm"><Tag c="no" text={t("Not counted")} /> {d.kind === "commute" ? t("You chose to leave these out. Change it in Settings.") : t("Drives for this reason are left out.")}</p>{/if}
      <Field label={S.set.needT && pays ? t("Ticket or job number (your company needs this)") : t("Ticket or job number (you can skip this)")} ph="NB-1042" bind:value={d.ticket} />
      <Field label={t("Note (you can skip this)")} ph={t("Fixed the boiler")} bind:value={d.purpose} />
      {#if S.set.costs}
        <div class="two"><Field label={t("Parking")} type="number" ph="0.00" bind:value={d.parking} /><Field label={t("Tolls")} type="number" ph="0.00" bind:value={d.tolls} /><Field label={t("Money")} opts={currencies()} bind:value={d.pcur} /></div>
        {#if v && !v.park && (v.parking || v.tolls)}<p class="dim sm">{t("{x} does not pay parking back, so it is left out of your total.", { x: v.coName ?? "" })}</p>{/if}
      {/if}
    </fieldset>
    {#if path.length > 1}<div><Map routes={[{ path, n: 1, exact: true, a: { name: d.from, at: path[0] }, b: { name: d.to, at: path[path.length - 1] } }]} label={t("Map of this drive")} /></div>{/if}
    <GMap {url} drive />
    {#if v}
      <details><summary>{t("History")}</summary><div>{#each hist as [a, w], i (i)}<div class="li"><span class="sp"><b>{w}</b><span class="dim sm">{dayMs(a)}, {clockMs(a)}</span></span></div>{/each}</div></details>
      {#if v.prev && !lock}<div><Btn c="w" label={t("Join with the drive before")} onclick={() => edit("join_trip", { id })} /><small class="dim">{t("Use this if you only stopped for a minute, like for gas.")}</small></div>{/if}
      {#if v.cost && S.set.costs}<p class="dim sm">{t("Parking and tolls: {x}", { x: cash(v.cost) })}</p>{/if}
    {/if}
  {/if}
</Sheet>
