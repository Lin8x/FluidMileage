<script lang="ts">
  import { num } from "../lib/fmt";
  // A half-circle gauge. `value` and `top` are in the person's own unit.
  let { value, top, labels = true }: { value: number; top: number; labels?: boolean } = $props();
  let angle = $state(-90);
  // Starts at zero and sweeps to the value, so the needle moves when a day opens.
  $effect(() => {
    const to = -90 + 180 * Math.min(1, value / (top || 1));
    const id = requestAnimationFrame(() => (angle = to));
    return () => cancelAnimationFrame(id);
  });
  const p = (a: number, r: number) => `${(160 + r * Math.cos(((a - 90) * Math.PI) / 180)).toFixed(1)} ${(160 + r * Math.sin(((a - 90) * Math.PI) / 180)).toFixed(1)}`;
  const arc = "M28 160A132 132 0 0 1 292 160";
  const ticks = Array.from({ length: 21 }, (_, i) => ({ a: -90 + i * 9, m: i % 5 === 0 }));
</script>

<div class="dial">
  <svg viewBox="8 14 304 172" aria-hidden="true">
    <path d={arc} fill="none" stroke="var(--line)" stroke-width="13" stroke-linecap="round" />
    <path class="arc" d={arc} pathLength="100" fill="none" stroke="var(--or)" stroke-width="13" stroke-dasharray="100 200" style:stroke-dashoffset={100 - (angle + 90) / 1.8} />
    {#each ticks as { a, m } (a)}<path d="M{p(a, m ? 100 : 106)}L{p(a, 114)}" stroke="var(--ink)" stroke-opacity={m ? 1 : 0.4} stroke-width={m ? 4 : 2.5} stroke-linecap="round" />{/each}
    {#if labels}
      <text x="72" y="165" font-size="15" font-weight="700" fill="var(--dim)">0</text>
      <text x="248" y="165" text-anchor="end" font-size="15" font-weight="700" fill="var(--dim)">{num(top)}</text>
    {/if}
    <g class="nd" style:transform="rotate({angle}deg)"><path d="M154 160L158.500 66h3L166 160Z" fill="var(--or)" /></g>
    <circle cx="160" cy="160" r="15" fill="var(--ink)" /><circle cx="160" cy="160" r="5.500" fill="var(--bg)" />
  </svg>
</div>
