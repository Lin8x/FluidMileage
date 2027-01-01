<script lang="ts">
  import { how } from "../lib/fmt";
  import { t } from "../lib/i18n";
  import type { Trip } from "../lib/types";
  import Tag from "./Tag.svelte";
  let { v }: { v: Trip } = $props();
</script>

<span class="tags">
  {#if v.why}<Tag text={v.why === "ask" ? t("Needs an answer") : t("Not counted")} c="no" />{:else}<Tag text={t("Counted")} c="yes" g="check" />{/if}
  <Tag text={how(v)} />
  {#if v.ticket}<Tag text={t("Ticket {x}", { x: v.ticket })} />{/if}
  {#if v.sent}<Tag text={t("Sent")} g="lock" />{/if}
</span>
