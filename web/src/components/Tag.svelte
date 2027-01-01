<script lang="ts">
  import type { Glyph } from "../lib/icons";
  import Icon from "./Icon.svelte";
  let { text, c = "", g }: { text: string; c?: string; g?: Glyph } = $props();
</script>

<span class="tg {c}">{#if g}<Icon n={g} />{/if}{text}</span>
