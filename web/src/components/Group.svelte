<script lang="ts">
  import { call } from "../lib/core";
  import { clock, say } from "../lib/dates";
  import { cash, drives as nDrives, line, num, toU, trip, unit } from "../lib/fmt";
  import { copyDrives } from "../lib/files";
  import { t } from "../lib/i18n";
  import { open, S, toast } from "../lib/state.svelte";
  import type { Scope, Sum, Trip } from "../lib/types";
  import Btn from "./Btn.svelte";
  import Icon from "./Icon.svelte";
  // One row of a totals table. Opens into its repeated trips, and those open into single drives.
  let { title, sum, scope }: { title: string; sum: Sum; scope: Scope } = $props();
  type Pair = Trip & { n: number };
  let on = $state(false), all = $state(false), rows = $state<Pair[]>([]), total = $state(0);
  let openPair = $state(""), singles = $state<Trip[]>([]), singleTotal = $state(0), limit = $state(40);
  const key = (p: Pair) => `${p.pfrom}|${p.pto}`;
  const sub = (p: Pair): Scope => ({ ...scope, from: p.pfrom, to: p.pto });
  $effect(() => {
    void S.rev;
    if (on) call("pairs", { ...scope, limit: all ? 2000 : 25 }).then((r) => { rows = r.rows; total = r.total; }).catch((e) => toast(e.message));
  });
  $effect(() => {
    void S.rev;
    const p = rows.find((r) => key(r) === openPair);
    if (p) call("drives", { ...sub(p), limit }).then((r) => { singles = r.rows; singleTotal = r.total; }).catch((e) => toast(e.message));
  });
  const extra = $derived(scope.not ? "" : [S.set.pay && sum.pay ? cash(sum.pay) : "", sum.cost ? t("Parking and tolls {x}", { x: cash(sum.cost) }) : ""].filter(Boolean).join(", "));
  const save = (s: Scope, name: string) => open({ t: "save", title: name, scope: s, raw: true });
</script>

{#snippet miles(mi: number)}{num(toU(mi), 1)}<span class="vh"> {unit()}</span>{/snippet}
{#snippet one(v: Trip, name: string)}
  <button class="li" onclick={() => open({ t: "drive", id: v.id })}><span class="sp"><b>{name}</b><span class="dim sm">{line(v)}</span></span>{#if name === trip(v)}<span class="n1 num">1</span>{/if}<span class="n2 num">{@render miles(v.mi)}</span></button>
{/snippet}

<div class={["grp", { open: on }]}>
  <button class="li" aria-expanded={on} onclick={() => (on = !on)}><Icon n="next" /><span class="sp"><b>{title}</b>{#if extra}<span class="dim sm">{extra}</span>{/if}</span><span class="n1 num">{num(sum.n)}<span class="vh"> {t("drives")}</span></span><span class="n2 num"><b>{@render miles(sum.mi)}</b></span></button>
  {#if on}
    <div class="in">
      <div class="pair"><Btn g="copy" label={t("Copy")} onclick={() => copyDrives(scope, nDrives(sum.n))} /><Btn g="out" label={t("Export as file")} onclick={() => save(scope, title)} /></div>
      {#each rows as p (key(p))}
        {#if p.n === 1}{@render one(p, trip(p))}{:else}
          {const o = $derived(openPair === key(p))}
          <button class="li" aria-expanded={o} onclick={() => { openPair = o ? "" : key(p); singles = []; limit = 40; }}><Icon n="next" /><span class="sp"><b>{trip(p)}</b></span><span class="n1 num">{num(p.n)}<span class="vh"> {t("times")}</span></span><span class="n2 num">{@render miles(p.mi)}</span></button>
          {#if o}
            <div class="in">
              <div class="pair"><Btn g="copy" label={t("Copy")} onclick={() => copyDrives(sub(p), nDrives(p.n))} /><Btn g="out" label={t("Export as file")} onclick={() => save(sub(p), trip(p))} /></div>
              {#each singles as v (v.id)}{@render one(v, `${say(v.day, { weekday: "short", month: "short", day: "numeric" })}, ${clock(v.hm)}`)}{/each}
              {#if singleTotal > singles.length}<Btn c="t" label={t("Show more ({n} left)", { n: num(singleTotal - singles.length) })} onclick={() => { limit += 200; }} />{/if}
            </div>
          {/if}
        {/if}
      {/each}
      {#if total > rows.length}<Btn c="t" label={t("Show all {n}", { n: num(total) })} onclick={() => { all = true; }} />{/if}
    </div>
  {/if}
</div>
