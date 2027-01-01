<script lang="ts">
  import { t } from "../lib/i18n";
  import { S, save, shut } from "../lib/state.svelte";
  import type { Kind } from "../lib/types";
  import Btn from "../components/Btn.svelte";
  import Field from "../components/Field.svelte";
  import Sheet from "../components/Sheet.svelte";
  let name = $state("");
  const set = (f: (l: Kind[]) => Kind[]) => save({ kinds: f($state.snapshot(S.set.kinds)) });
  async function add() { const n = name.trim(); name = ""; await set((l) => [...l, { id: `k${Date.now().toString(36)}`, name: n, pay: true }]); }
</script>

{#snippet foot()}<Btn label={t("Add")} dis={!name.trim()} onclick={add} /><Btn c="p" label={t("Done")} onclick={shut} />{/snippet}
<Sheet title={t("Reasons for driving")} {foot}>
  <div>{#each S.set.kinds.filter((k) => k.id !== "commute") as k (k.id)}<div class="row"><span class="sp"><b>{k.name}</b><br /><span class="dim sm">{k.pay ? t("Counted") : t("Not counted")}</span></span><Btn c="t" label={k.pay ? t("Do not count") : t("Count it")} al={k.pay ? t("Do not count {x}", { x: k.name }) : t("Count {x}", { x: k.name })} onclick={() => set((l) => l.map((x) => (x.id === k.id ? { ...x, pay: !x.pay } : x)))} /></div>{/each}</div>
  <Field label={t("Add your own")} ph={t("Training")} bind:value={name} />
</Sheet>
