<script lang="ts">
  import { call } from "../lib/core";
  import { clockMs, dayMs } from "../lib/dates";
  import { t } from "../lib/i18n";
  import { open } from "../lib/state.svelte";
  import Btn from "../components/Btn.svelte";
  import Sheet from "../components/Sheet.svelte";
  let l = $state<{ at: number; what: string }[]>([]), more = $state(false);
  const load = async () => { const r = await call("log", { limit: 100, offset: l.length }); l = [...l, ...r]; more = r.length === 100; };
  load();
</script>

{#snippet foot()}<Btn label={t("Back")} onclick={() => open({ t: "rules" })} />{/snippet}
<Sheet title={t("Every change")} {foot}>
  {#each l as x, i (i)}<div class="li"><span class="sp"><b>{x.what}</b><span class="dim sm">{dayMs(x.at)}, {clockMs(x.at)}</span></span></div>{:else}<p class="empty">{t("No changes yet.")}</p>{/each}
  {#if more}<Btn label={t("Show more")} onclick={load} />{/if}
</Sheet>
