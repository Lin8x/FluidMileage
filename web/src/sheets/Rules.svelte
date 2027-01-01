<script lang="ts">
  import { t } from "../lib/i18n";
  import { open, S, save, shut } from "../lib/state.svelte";
  import Btn from "../components/Btn.svelte";
  import Field from "../components/Field.svelte";
  import Icon from "../components/Icon.svelte";
  import Sheet from "../components/Sheet.svelte";
  import Switch from "../components/Switch.svelte";
</script>

{#snippet foot()}<Btn c="p" label={t("Done")} onclick={shut} />{/snippet}
<Sheet title={t("Company rules and safety")} {foot}>
  <p class="dim">{t("Set these to match what your company asks for.")}</p>
  <div>
    <Switch label={t("Every work drive needs a ticket number")} on={S.set.needT} ontoggle={(v) => save({ needT: v })} />
    <Switch label={t("Lock drives after they are sent")} on={S.set.lock} ontoggle={(v) => save({ lock: v })} />
  </div>
  <Field label={t("Keep records for")} value={S.set.keep} hint={S.set.keep ? t("Older drives are deleted for good when you open the app.") : ""} opts={[[0, t("As long as I have the app")], ...[3, 4, 5, 7, 10].map((n): [number, string] => [n, t("{n} years", { n })])]} onchange={(v) => save({ keep: +v })} />
  <div><button class="li" onclick={() => open({ t: "log" })}><Icon n="list" /><span class="sp"><b>{t("See every change")}</b><span class="dim sm">{t("What changed, and when")}</span></span><Icon n="next" /></button></div>
  <div class="note"><b>{t("Who can see my drives?")}</b><p>{t("Only you, until you send them. Personal drives stay out unless you add them.")}</p></div>
</Sheet>
