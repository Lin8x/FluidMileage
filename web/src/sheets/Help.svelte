<script lang="ts">
  import { phone } from "../lib/core";
  import { openUrl } from "../lib/files";
  import { t } from "../lib/i18n";
  import Btn from "../components/Btn.svelte";
  import Sheet from "../components/Sheet.svelte";
  const LIST: [string, string][] = [
    [t("A drive is missing"), phone ? t("Go to Days, pick the day, and tap Add a drive. Then check that Find my drives for me is on in Settings, and that your phone lets this app use your location all the time.") : t("Go to Days, pick the day, and click Add a drive. Only the phone app can find drives by itself.")],
    [t("One drive shows as two"), t("This can happen if you stop for gas. Tap the second drive, then tap Join with the drive before.")],
    [t("The miles look wrong"), t("Tap the drive and type the right number. We keep the old number in History.")],
    [t("How do I send my miles?"), t("Go to Totals. Tap Copy it all and paste it into an email, or tap Export as file and attach the file.")],
    [t("Use it on my phone and my computer"), t("Each device keeps its own drives. To move them, make a backup on one, and bring it back on the other. That replaces what is there.")],
    [t("Who can see where I go?"), t("Your drives stay on this device, locked with a key, until you copy or export them. To look up an address we ask Photon, an open map service. Show streets loads pictures from OpenStreetMap. The Google Maps button opens Google. You can also keep a place private. Tap the place to do that.")],
    [t("I tapped the wrong thing"), t("Tap Undo at the bottom of the screen. It stays for 8 seconds.")],
  ];
</script>

<Sheet title={t("Help")}>
  <div>{#each LIST as [q, a] (q)}<details><summary>{q}</summary><p>{a}</p></details>{/each}</div>
  <Btn c="w" label={t("Ask a question or report a problem")} onclick={() => openUrl("https://github.com/Lin8x/FluidMileage/issues")} />
</Sheet>
