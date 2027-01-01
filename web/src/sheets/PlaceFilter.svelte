<script lang="ts">
  import { call } from "../lib/core";
  import { SHOW } from "../lib/filters";
  import { nPlaces, TYPES, typeName } from "../lib/fmt";
  import { t } from "../lib/i18n";
  import { S, shut } from "../lib/state.svelte";
  import Btn from "../components/Btn.svelte";
  import Field from "../components/Field.svelte";
  import Sheet from "../components/Sheet.svelte";
  let n = $state(0);
  $effect(() => { call("places", { q: S.q, f: $state.snapshot(S.pf), limit: 1 }).then((r) => { n = r.total; }); });
  const set = (k: string) => (v: string) => { S.pf = { ...S.pf, [k]: v }; };
</script>

{#snippet foot()}<Btn label={t("Clear")} onclick={() => { S.pf = {}; }} /><Btn c="p" label={t("Show {x}", { x: nPlaces(n) })} onclick={shut} />{/snippet}
<Sheet title={t("Filter your places")} {foot}>
  <Field label={t("Company")} value={S.pf.co} opts={[["", t("All companies")], ["-", t("No company")], ...S.companies.map((c): [string, string] => [String(c.id), c.name])]} onchange={set("co")} />
  <Field label={t("Kind of place")} value={S.pf.type} opts={[["", t("All kinds")], ...TYPES.map((x): [string, string] => [x, typeName(x)])]} onchange={set("type")} />
  <Field label={t("Show")} value={S.pf.show} opts={[["", t("All places")], ...SHOW]} onchange={set("show")} />
</Sheet>
