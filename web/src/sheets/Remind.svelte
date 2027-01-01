<script lang="ts">
  import { android, shell } from "../lib/core";
  import { t } from "../lib/i18n";
  import { ALSO, alsoText, GROUPS, MDAY, nextText, OFTEN, WD } from "../lib/remind";
  import { S, save, shut } from "../lib/state.svelte";
  import type { Reminders } from "../lib/types";
  import { val } from "../lib/fmt";
  import Btn from "../components/Btn.svelte";
  import Field from "../components/Field.svelte";
  import Picks from "../components/Picks.svelte";
  import Sheet from "../components/Sheet.svelte";
  const r = $derived(S.set.rem);
  const set = async (p: Partial<Reminders>) => { await save({ rem: { ...$state.snapshot(S.set.rem), ...p } }); if (android) shell("notify_ask").catch(() => {}); };
  const also = (k: string, n?: number) => { const a = { ...S.set.rem.also }; if (n === undefined) delete a[k]; else a[k] = n; return set({ also: a }); };
  const free = $derived(GROUPS.map(([h, ks]): [string, string[]] => [h, ks.filter((k) => !(k in r.also) && (k !== "cost" || S.set.costs) && (k !== "amount" || S.set.pay) && (k !== "odo" || S.set.odo))]).filter((g) => g[1].length));
</script>

{#snippet foot()}<Btn c="p" label={t("Done")} onclick={shut} />{/snippet}
<Sheet title={t("Remind me to send my miles")} {foot}>
  <Picks label={t("How often?")} opts={OFTEN} value={r.often} onpick={(v) => set({ often: v })} />
  {#if r.often === "week" || r.often === "two"}<Field label={t("Which day?")} value={r.day} opts={WD.map((w, i) => [i, w])} onchange={(v) => set({ day: +v })} />
  {:else if r.often === "month"}<Field label={t("Which day of the month?")} value={r.mday} opts={MDAY} onchange={(v) => set({ mday: v })} />{/if}
  {#if r.often}<Field label={t("What time?")} type="time" value={r.time} onchange={(v) => { if (v) set({ time: v }); }} />{/if}
  {#if nextText()}<p class="ready"><b>{t("Next reminder")}</b><span>{nextText()}</span>{#if !android}<span class="dim sm">{t("This computer can only remind you while FluidMileage is open.")}</span>{/if}</p>{/if}
  <div class="also">
    <h2>{t("Also remind me")}</h2>
    {#if Object.keys(r.also).length}<p class="dim sm">{t("You will see these when you open the app.")}</p>{/if}
    {#each Object.keys(r.also) as k (k)}
      <div class="li">
        <span class="sp"><b>{alsoText(k)}</b></span>
        {#if ALSO[k][1] !== undefined}<input inputmode="decimal" value={r.also[k]} aria-label={t("Number for: {x}", { x: alsoText(k) })} onchange={(e) => { const n = val(e.currentTarget.value); if (n > 0) also(k, n); else e.currentTarget.value = String(r.also[k]); }} />{/if}
        <Btn c="t" label={t("Remove")} al={t("Remove: {x}", { x: alsoText(k) })} onclick={() => also(k)} />
      </div>
    {/each}
    {#if free.length}
      <label class="f"><span class="vh">{t("Add another reminder")}</span>
        <select value="" onchange={(e) => { const k = e.currentTarget.value; e.currentTarget.value = ""; if (k) also(k, ALSO[k][1] ?? 1); }}>
          <option value="">{t("Add another reminder")}</option>
          {#each free as [h, ks] (h)}<optgroup label={h}>{#each ks as k (k)}<option value={k}>{alsoText(k)}</option>{/each}</optgroup>{/each}
        </select>
      </label>
    {/if}
  </div>
</Sheet>
