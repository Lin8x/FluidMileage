<script lang="ts">
  import { inApp, shell } from "../lib/core";
  import { t } from "../lib/i18n";
  import { fit, labels, type Route } from "../lib/map";
  import { S, save } from "../lib/state.svelte";
  import Btn from "./Btn.svelte";
  let { routes, label }: { routes: Route[]; label: string } = $props();
  let w = $state(0), h = $state(0), pics = $state<Record<string, string>>({});
  const view = $derived(fit(routes.flatMap((r) => r.path), w, h));
  const top = $derived(Math.max(1, ...routes.map((r) => r.n)));
  const many = $derived(routes.length > 1);
  const stops = $derived.by(() => {
    const m = new Map<string, { name: string; x: number; y: number; n: number }>();
    if (view) for (const r of routes) for (const e of [r.a, r.b]) { const k = e.at.join(), o = m.get(k); if (o) o.n += r.n; else m.set(k, { name: e.name, x: view.x(e.at), y: view.y(e.at), n: r.n }); }
    return [...m.values()].sort((a, b) => b.n - a.n);
  });
  // Street pictures come from OpenStreetMap and are off until asked for. The shell keeps them on the device.
  $effect(() => {
    if (!S.set.streets || !inApp || !view || view.tiles.length > 60) return;
    for (const q of view.tiles) if (!(q.k in pics)) shell<string>("tile", { z: q.z, x: q.x, y: q.y }).then((d) => (pics[q.k] = `data:image/png;base64,${d}`)).catch(() => {});
  });
</script>

{#if routes.length}
  <div class="map" role="img" aria-label={label} bind:clientWidth={w} bind:clientHeight={h}>
    {#if view}
      <svg viewBox="0 0 {w} {h}" width={w} height={h} aria-hidden="true">
        {#if S.set.streets}<g class="tiles">{#each view.tiles as q (q.k)}{#if pics[q.k]}<image href={pics[q.k]} x={q.px} y={q.py} width={q.s + 0.5} height={q.s + 0.5} />{/if}{/each}</g>{/if}
        {#each [...routes].reverse() as r, i (i)}
          {const hot = $derived(!many || r.n === top)}
          <path d={"M" + r.path.map((p) => `${view.x(p)} ${view.y(p)}`).join("L")} fill="none" stroke={hot ? "var(--or)" : "var(--ink)"} stroke-opacity={hot ? 1 : 0.3 + (0.5 * r.n) / top} stroke-width={many ? 3 + (8 * r.n) / top : 6} stroke-linejoin="round" stroke-linecap="round" stroke-dasharray={r.exact ? undefined : "1 11"} />
        {/each}
        {#each stops.slice(0, 40) as s (s.x + "," + s.y)}<circle cx={s.x} cy={s.y} r="6" fill="var(--bg)" stroke="var(--ink)" stroke-width="3.5" />{/each}
        {#each labels(stops.slice(0, 40), w, h) as s (s.name + s.x)}<text x={s.x} y={s.y}>{s.name}</text>{/each}
      </svg>
    {/if}
  </div>
  <div class="row mapn">
    <p class="dim sm sp">{#if routes.some((r) => !r.exact)}{t("A dotted line joins two places. We do not know the road.")}{/if}{#if S.set.streets} {t("Streets © OpenStreetMap contributors")}{/if}</p>
    {#if inApp}<Btn c="t" label={S.set.streets ? t("Hide streets") : t("Show streets")} onclick={() => save({ streets: !S.set.streets })} />{/if}
  </div>
{/if}
