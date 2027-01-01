<script lang="ts">
  let { label, opts, value, onpick, c = "", show = true }: { label: string; opts: [string, string][]; value: string | null; onpick: (v: string) => void; c?: string; show?: boolean } = $props();
  // A few short choices sit in one bar; longer ones get a button each.
  const bar = $derived(opts.length < 5 && opts.map((o) => o[1]).join("").length < 32);
</script>

<div class="f">
  {#if show}<span aria-hidden="true">{label}</span>{/if}
  <div class={["pickr", c, { seg: bar }]} role="group" aria-label={label}>
    {#each opts as [k, n] (k)}<button type="button" class="pk" aria-pressed={k === value} onclick={() => onpick(k)}>{n}</button>{/each}
  </div>
</div>
