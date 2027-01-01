<script lang="ts">
  import { call } from "../lib/core";
  import { drives } from "../lib/fmt";
  import { CNT, HOWS } from "../lib/filters";
  import { t } from "../lib/i18n";
  import { range, S, shut } from "../lib/state.svelte";
  import Btn from "../components/Btn.svelte";
  import Field from "../components/Field.svelte";
  import Sheet from "../components/Sheet.svelte";
  let n = $state(0);
  $effect(() => { const r = range(); const wait = setTimeout(async () => { n = (await call("totals", { ...r })).all.n; }, 100); return () => clearTimeout(wait); });
  const set = (k: string) => (v: string) => { S.f = { ...S.f, [k]: v }; };
</script>

{#snippet foot()}<Btn label={t("Clear")} onclick={() => { S.f = {}; }} /><Btn c="p" label={t("Show {x}", { x: drives(n) })} onclick={shut} />{/snippet}
<Sheet title={t("Filter your drives")} {foot}>
  <Field label={t("Name, ticket or number")} ph="NB-1042" value={S.f.q} oninput={set("q")} />
  <Field label={t("Company")} value={S.f.co} opts={[["", t("All companies")], ...S.companies.map((c): [string, string] => [String(c.id), c.name])]} onchange={set("co")} />
  <Field label={t("Reason")} value={S.f.kind} opts={[["", t("All reasons")], ["?", t("Needs an answer")], ...S.set.kinds.map((k): [string, string] => [k.id, k.name])]} onchange={set("kind")} />
  <Field label={t("Counted or not")} value={S.f.cnt} opts={[["", t("Both")], ...CNT]} onchange={set("cnt")} />
  <Field label={t("How it was added")} value={S.f.how} opts={[["", t("Any way")], ...HOWS]} onchange={set("how")} />
</Sheet>
