<script lang="ts">
  import { t } from "../lib/i18n";
  import { S, save, shut } from "../lib/state.svelte";
  import Btn from "../components/Btn.svelte";
  import Field from "../components/Field.svelte";
  import Sheet from "../components/Sheet.svelte";
  let me = $state({ ...$state.snapshot(S.set.me) });
  const keep = () => save({ me: { n: me.n.trim(), e: me.e.trim(), c1: me.c1.trim(), c2: me.c1.trim() ? me.c2.trim() : "" } });
</script>

{#snippet foot()}<Btn c="p" label={t("Done")} onclick={async () => { await keep(); shut(); }} />{/snippet}
<Sheet title={t("Your name and car")} {foot}>
  <p class="dim">{t("We put these on what you send, so your manager knows whose it is.")}</p>
  <Field label={t("Your name")} bind:value={me.n} onchange={keep} />
  <Field label={t("Employee number (you can skip this)")} bind:value={me.e} onchange={keep} />
  <Field label={t("Your car (you can skip this)")} ph={t("Blue van, or the plate number")} bind:value={me.c1} onchange={keep} />
  {#if me.c1}<Field label={t("Second car (you can skip this)")} bind:value={me.c2} onchange={keep} />{/if}
</Sheet>
