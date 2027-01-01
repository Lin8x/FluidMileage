<script lang="ts">
  import { guessNote, rateSay } from "../lib/fmt";
  import { t } from "../lib/i18n";
  import { S, save, shut } from "../lib/state.svelte";
  import Btn from "../components/Btn.svelte";
  import Pay from "../components/Pay.svelte";
  import Sheet from "../components/Sheet.svelte";
  import Switch from "../components/Switch.svelte";
</script>

{#snippet foot()}<Btn c="p" label={t("Done")} onclick={shut} />{/snippet}
<Sheet title={t("Money")} {foot}>
  <Pay />
  {#if S.set.pay}<p class="dim sm">{rateSay()}. {guessNote()}</p>{:else}<p class="eg">{t("We count the miles and leave the money to your company.")}</p>{/if}
  <div><Switch label={t("My company pays me back for parking and tolls")} hint={t("Write down what you paid, and add it to your total")} on={S.set.costs} ontoggle={(v) => save({ costs: v })} /></div>
</Sheet>
