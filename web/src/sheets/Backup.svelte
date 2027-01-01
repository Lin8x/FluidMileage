<script lang="ts">
  import { call } from "../lib/core";
  import { readFile, saveFile } from "../lib/files";
  import { t } from "../lib/i18n";
  import { boot, S, shut, toast } from "../lib/state.svelte";
  import Btn from "../components/Btn.svelte";
  import Field from "../components/Field.svelte";
  import Icon from "../components/Icon.svelte";
  import Sheet from "../components/Sheet.svelte";
  import Switch from "../components/Switch.svelte";
  let { s }: { s: { back?: boolean } } = $props();
  let pass = $state(""), pass2 = $state(""), lock = $state(true), data = $state(""), file = $state(""), sure = $state(false), err = $state("");
  const make = async () => saveFile(`fluidmileage-${S.now}.fmbackup`, await call("backup", { pass: lock ? pass : "" }));
  async function bring() {
    err = "";
    try {
      await call("restore", { data, pass });
      await boot();
      S.setup = false; shut(); toast(t("Your drives are back"));
    } catch (e) { err = (e as Error).message; }
  }
  async function pick(e: Event & { currentTarget: HTMLInputElement }) {
    const f = e.currentTarget.files?.[0];
    if (f) try { data = await readFile(f); file = f.name; err = ""; } catch (x) { err = (x as Error).message; }
  }
</script>

{#snippet foot()}
  {#if s.back}<Btn c="p" label={t("Bring it back")} dis={!data || (S.drives > 0 && !sure)} onclick={bring} />
  {:else}<Btn c="p" g="out" label={t("Save the backup")} dis={lock && (!pass || pass !== pass2)} onclick={make} />{/if}
{/snippet}
{#if s.back}
  <Sheet title={t("Bring back a backup")} {foot}>
    <p>{t("Pick the backup file you saved before.")}</p>
    <label class="b w pf"><Icon n="in" /><span>{file || t("Pick a file")}</span><input type="file" onchange={pick} /></label>
    <Field label={t("Password (leave empty if it has none)")} type="password" bind:value={pass} />
    {#if S.drives > 0}<Switch label={t("Replace what is here now")} hint={t("The drives and places on this device will be gone")} on={sure} ontoggle={(v) => { sure = v; }} />{/if}
    {#if err}<p class="note" role="alert">{err}</p>{/if}
  </Sheet>
{:else}
  <Sheet title={t("Make a backup")} {foot}>
    <p>{t("This saves everything in one file. Use it if you get a new phone, or to see your drives on a computer.")}</p>
    <Switch label={t("Lock it with a password")} hint={lock ? t("If you forget the password, nobody can open the file, not even us") : t("Anyone who has the file can see where you went")} on={lock} ontoggle={(v) => { lock = v; }} />
    {#if lock}<Field label={t("Password")} type="password" bind:value={pass} /><Field label={t("Type it again")} type="password" bind:value={pass2} hint={pass2 && pass !== pass2 ? t("These two are not the same.") : ""} />{/if}
  </Sheet>
{/if}
