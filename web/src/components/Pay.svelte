<script lang="ts">
  import { currencies, km, RATE_CUR, RATES } from "../lib/fmt";
  import { t } from "../lib/i18n";
  import { S, save } from "../lib/state.svelte";
  import Field from "./Field.svelte";
  import Picks from "./Picks.svelte";
  const rate = (r: string) => save({ rate: r, ...(RATE_CUR[r] ?? {}) });
</script>

<Picks label={t("Who works out the money?")} opts={[["n", t("My company does")], ["y", t("Show me a guess")]]} value={S.set.pay ? "y" : "n"} onpick={(v) => save({ pay: v === "y" })} />
{#if S.set.pay}
  <Field label={t("Which rate?")} value={S.set.rate} opts={RATES} onchange={rate} />
  <div class="two">
    {#if S.set.rate === "custom"}<Field label={km() ? t("Pay for each kilometer") : t("Pay for each mile")} type="number" value={S.set.own} onchange={(v) => { const n = Number(v.replace(",", ".")); if (n > 0) save({ own: n }); }} />{/if}
    <Field label={t("What money do you get paid in?")} value={S.set.cur} opts={currencies()} onchange={(v) => save({ cur: v })} />
  </div>
{/if}
