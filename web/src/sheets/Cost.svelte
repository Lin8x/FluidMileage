<script lang="ts">
  import { CATS, currencies, val } from "../lib/fmt";
  import { t } from "../lib/i18n";
  import { edit, S } from "../lib/state.svelte";
  import type { Cost } from "../lib/types";
  import Btn from "../components/Btn.svelte";
  import Field from "../components/Field.svelte";
  import Picks from "../components/Picks.svelte";
  import Sheet from "../components/Sheet.svelte";
  let { s }: { s: { cost?: Cost } } = $props();
  // svelte-ignore state_referenced_locally
  const old = s.cost;
  let d = $state({ cat: "parking", amt: "" as string | number, cur: S.set.cur, day: S.now, note: "", ...old });
</script>

{#snippet foot()}
  {#if old}<Btn c="d" g="trash" label={t("Delete")} onclick={() => edit("delete_cost", { id: old.id })} />{/if}
  <Btn c="p" label={t("Save")} dis={!(val(d.amt) > 0 && d.day)} onclick={() => edit("save_cost", { ...$state.snapshot(d) })} />
{/snippet}
<Sheet title={old ? t("Change this cost") : t("Add a cost")} {foot}>
  <Picks label={t("What did you pay for?")} opts={CATS} value={d.cat} onpick={(v) => { d.cat = v; }} />
  <div class="two"><Field label={t("How much?")} type="number" ph="0.00" bind:value={d.amt} /><Field label={t("Money")} opts={currencies()} bind:value={d.cur} /></div>
  <Field label={t("Day")} type="date" max={S.now} bind:value={d.day} />
  <Field label={t("Note (you can skip this)")} bind:value={d.note} />
</Sheet>
