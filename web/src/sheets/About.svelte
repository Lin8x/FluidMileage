<script lang="ts">
  import { onMount } from "svelte";
  import { call, inApp, shell } from "../lib/core";
  import { copy, openUrl } from "../lib/files";
  import { t } from "../lib/i18n";
  import { boot, S, shut } from "../lib/state.svelte";
  import { check, install, prefs, savePrefs, type Update } from "../lib/updates";
  import Btn from "../components/Btn.svelte";
  import Sheet from "../components/Sheet.svelte";
  import Switch from "../components/Switch.svelte";
  // These ask for a password or can't be reached from inside the app.
  const BY_HAND = ["nix", "flatpak", "snap", "chocolatey", "aur"];
  let ver = $state(""), auto = $state(prefs().auto), u = $state<Update | null>(null), pct = $state(-1), err = $state(""), sure = $state(false);
  onMount(async () => { if (inApp) ver = (await shell("install_info")).version; if (S.update) look(); });
  async function look() { err = ""; try { u = await check(); if (u.error) err = u.error; } catch (e) { err = String(e); } }
  async function go() { err = ""; pct = 0; try { await install((p) => (pct = p)); } catch (e) { err = String(e); } pct = -1; }
  async function erase() { await call("erase"); await boot(); S.setup = true; shut(); }
</script>

<Sheet title={t("About and updates")}>
  <p><b>FluidMileage {ver}</b><br /><span class="dim">{t("Free and open source, made by Lin8x. Apache 2.0 license.")}</span></p>
  {#if inApp}
    <div>
      {#if u?.available}
        <div class="ready"><b>{t("Version {x} is ready", { x: u.version ?? "" })}</b>{#if u.notes}<span>{u.notes}</span>{/if}
          {#if u.command && BY_HAND.includes(u.method)}<span>{t("Type this in a terminal:")} <code>{u.command}</code></span><Btn g="copy" label={t("Copy")} onclick={() => copy(u!.command!, t("Copied"))} />
          {:else}<Btn c="p" label={pct >= 0 ? t("Getting it: {n}%", { n: Math.round(pct) }) : t("Update now")} busy={pct >= 0} onclick={go} />{/if}
        </div>
      {:else}<Btn c="w" label={u && !err ? t("You have the newest version") : t("Look for a new version")} onclick={look} />{/if}
      <Switch label={t("Look for new versions once a day")} on={auto} ontoggle={(v) => { auto = v; savePrefs({ auto: v }); }} />
    </div>
    {#if err}<p class="note" role="alert">{err}</p>{/if}
  {/if}
  <div>
    <Btn c="t" label={t("What is new")} onclick={() => openUrl("https://github.com/Lin8x/FluidMileage/releases")} />
    <Btn c="t" label={t("See the code")} onclick={() => openUrl("https://github.com/Lin8x/FluidMileage")} />
  </div>
  <p class="dim sm">{t("Addresses and maps: © OpenStreetMap contributors, through Photon. Letters: Overpass, SIL Open Font License.")}</p>
  <div>
    <Switch label={t("I want to erase everything")} hint={t("Deletes every drive, place and setting on this device")} on={sure} ontoggle={(v) => { sure = v; }} />
    {#if sure}<Btn c="d w" g="trash" label={t("Erase everything now")} onclick={erase} />{/if}
  </div>
</Sheet>
