<script lang="ts">
  import { call } from "../lib/core";
  import { add, at, monthOf, say } from "../lib/dates";
  import { drives } from "../lib/fmt";
  import { t } from "../lib/i18n";
  import { WD } from "../lib/remind";
  import { S, toDay } from "../lib/state.svelte";
  import Btn from "../components/Btn.svelte";
  import Sheet from "../components/Sheet.svelte";
  let { s }: { s: { day: string } } = $props();
  const [y, m] = S.now.split("-").map(Number);
  // svelte-ignore state_referenced_locally
  const [dy, dm] = s.day.split("-").map(Number);
  let back = $state((y - dy) * 12 + m - dm), n = $state<Record<string, number>>({});
  const mo = $derived(monthOf(back, at(S.now)));
  const days = $derived(Array.from({ length: +mo.b.slice(8) }, (_, i) => add(mo.a, i)));
  $effect(() => { const { a, b } = mo; call("days", { a, b }).then((r) => { if (a === mo.a) n = r; }); });
</script>

<Sheet title={t("Pick a day")}>
  <div class="step"><Btn c="i" g="back" al={t("Month before")} onclick={() => { back++; }} /><h2 class="ctr" aria-live="polite">{mo.name}</h2><Btn c="i" g="next" al={t("Month after")} dis={!back} onclick={() => { back--; }} /></div>
  <div class="cal">
    {#each WD as w (w)}<b class="dim sm" aria-label={w}>{w[0]}</b>{/each}
    {#each { length: at(mo.a).getDay() } as _, i (i)}<span></span>{/each}
    {#each days as d (d)}<button class={{ has: n[d] }} aria-current={d === S.day ? "date" : undefined} disabled={d > S.now} aria-label={say(d, { month: "long", day: "numeric" }) + (n[d] ? `, ${drives(n[d])}` : "")} onclick={() => toDay(d)}>{+d.slice(8)}</button>{/each}
  </div>
  <p class="dim sm">{t("An orange dot means you drove that day.")}</p>
</Sheet>
