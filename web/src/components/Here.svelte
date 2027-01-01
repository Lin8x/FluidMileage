<script lang="ts">
  import { WHY, where } from "../lib/geo";
  import { t } from "../lib/i18n";
  import { toast } from "../lib/state.svelte";
  import Btn from "./Btn.svelte";
  let { onfound }: { onfound: (addr: string) => void } = $props();
  const find = async () => { try { onfound((await where()).addr); } catch (e) { toast(WHY[String(e)] ?? WHY.off); } };
</script>

<Btn c="t" g="places" label={t("Use where I am now")} onclick={find} />
