<script lang="ts">
  import { openUrl } from "../lib/files";
  import { t } from "../lib/i18n";
  import Btn from "./Btn.svelte";
  let { url, pin = "", drive = false }: { url: string; pin?: string; drive?: boolean } = $props();
</script>

{#if url}
  <div class="gm">
    <Btn c="w" g="map" label={t("See it in Google Maps")} onclick={() => openUrl(url)} />
    {#if pin && pin !== url}<Btn c="t w" label={t("See the exact pin")} onclick={() => openUrl(pin)} />{/if}
    <small class="dim">{drive ? t("Opens Google Maps and shares these places with Google.") : t("Opens Google Maps and shares this place with Google.")}</small>
  </div>
{/if}
