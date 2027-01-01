<script lang="ts">
  import type { Glyph } from "../lib/icons";
  import Icon from "./Icon.svelte";
  /** c: p = main action, t = text only, d = delete, i = round icon, q = quiet, w = full width */
  let { label = "", g, c = "", al, dis = false, busy = false, onclick }: { label?: string; g?: Glyph; c?: string; al?: string; dis?: boolean; busy?: boolean; onclick?: (e: MouseEvent) => unknown } = $props();
  let wait = $state(false);
  async function press(e: MouseEvent) {
    if (wait) return;
    const r = onclick?.(e);
    if (!(r instanceof Promise)) return;
    wait = true;
    try { await r; } finally { wait = false; }
  }
</script>

<button type="button" class="b {c}" disabled={dis} aria-busy={wait || busy || undefined} aria-label={al} onclick={press}>{#if g}<Icon n={g} />{/if}{#if label}<span>{label}</span>{/if}</button>
