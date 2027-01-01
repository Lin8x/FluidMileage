<script lang="ts">
  import { G, type Glyph } from "../lib/icons";
  let { n }: { n: Glyph } = $props();
</script>

<svg class="gl" viewBox="0 0 24 24" width="22" height="22" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d={G[n]} /></svg>
