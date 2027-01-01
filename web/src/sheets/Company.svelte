<script lang="ts">
  import { onMount } from "svelte";
  import { call } from "../lib/core";
  import { nPlaces } from "../lib/fmt";
  import { t } from "../lib/i18n";
  import { edit, S, save } from "../lib/state.svelte";
  import type { Place } from "../lib/types";
  import Btn from "../components/Btn.svelte";
  import Field from "../components/Field.svelte";
  import Sheet from "../components/Sheet.svelte";
  import Switch from "../components/Switch.svelte";
  import Tag from "../components/Tag.svelte";
  let { s }: { s: { id: number } } = $props();
  // svelte-ignore state_referenced_locally
  const c = S.companies.find((x) => x.id === s.id)!;
  let d = $state({ name: c.name, code: c.code, acct: c.acct, park: !!c.park }), l = $state<Place[]>([]), total = $state(0);
  onMount(async () => { const r = await call("places", { f: { co: String(c.id) }, limit: 30 }); l = r.rows; total = r.total; });
</script>

{#snippet foot()}<Btn c="p" label={t("Save")} dis={!d.name.trim()} onclick={() => edit("save_company", { id: c.id, ...$state.snapshot(d) })} />{/snippet}
<Sheet title={t("Change this company")} {foot}>
  <Field label={t("Company name")} bind:value={d.name} />
  <div class="two"><Field label={t("Short code")} hint={t("New places get numbers like {x}.", { x: `${d.code || "NOR"}-01` })} bind:value={d.code} /><Field label={t("Account number (you can skip this)")} bind:value={d.acct} /></div>
  <Switch label={t("Pay me back for parking and tolls here")} hint={S.set.costs ? t("Turn off if drives for this company do not get parking back") : t("Turning this on also turns on parking")} on={S.set.costs && d.park} ontoggle={(x) => { d.park = x; if (x && !S.set.costs) save({ costs: true }); }} />
  <div><h2>{nPlaces(total)}</h2>{#each l as p (p.id)}<div class="li"><span class="sp"><b>{p.name}</b><span class="dim sm">{p.addr}</span></span><Tag text={p.num} /></div>{/each}</div>
</Sheet>
