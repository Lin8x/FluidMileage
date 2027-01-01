<script lang="ts">
  import { call } from "../lib/core";
  import { copy } from "../lib/files";
  import { SHOW } from "../lib/filters";
  import { hue, num, typeName } from "../lib/fmt";
  import { t } from "../lib/i18n";
  import { open, S, toast } from "../lib/state.svelte";
  import type { Place } from "../lib/types";
  import Btn from "../components/Btn.svelte";
  import Tag from "../components/Tag.svelte";

  let rows = $state<Place[]>([]), total = $state(0), limit = $state(60), ready = $state(false), q = $state(S.q), wait = 0;
  $effect(() => {
    void S.rev;
    const a = { q: S.q, f: $state.snapshot(S.pf), limit };
    call("places", a).then((r) => { if (a.q === S.q) { rows = r.rows; total = r.total; ready = true; } }).catch((e) => toast(e.message));
  });
  const type = (v: string) => { q = v; clearTimeout(wait); wait = window.setTimeout(() => { S.q = v; limit = 60; }, 120); };
  const nF = $derived(Object.values(S.pf).filter(Boolean).length);
  const fText = $derived([S.pf.co === "-" ? t("No company") : S.companies.find((c) => String(c.id) === S.pf.co)?.name, S.pf.type && typeName(S.pf.type), SHOW.find((x) => x[0] === S.pf.show)?.[1]].filter(Boolean).join(", "));
  const group = (p: Place) => (p.unknown ? "?" : p.co ? String(p.co) : "-");
  // Every other line in a company is shaded, starting over under each heading.
  const list = $derived.by(() => { let last = "", z = 0; return rows.map((p) => { const g = group(p), head = g !== last; z = head ? 0 : z + 1; last = g; return { p, g, head, z: z % 2 === 1 }; }); });
  const copyP = async (id: number) => copy(await call("copy", { what: "place", id }), t("Copied. Now paste it anywhere."));
  const park = (id: number) => S.companies.find((c) => c.id === id)?.park;
</script>

<div class="go-{S.dir || 'n'}" id="pl">
  <div class="row hd"><h1 class="sp">{t("Places")}</h1>{#if S.places}<Btn c="q" g="out" label={t("Export as file")} onclick={() => open({ t: "save", title: t("Your places"), scope: { places: true, q: S.q, f: $state.snapshot(S.pf) }, places: total })} />{/if}</div>
  <div class="acts"><Btn g="plus" c="p" label={t("Add a place")} onclick={() => open({ t: "place" })} /><Btn g="paste" label={t("Paste a list")} onclick={() => open({ t: "paste", what: "places" })} /></div>
  {#if S.places > 5 || q}
    <div class="row fnd"><label class="srch sp"><span class="vh">{t("Find a place")}</span><input type="search" placeholder={t("Name, number or company")} value={q} oninput={(e) => type(e.currentTarget.value)} /></label><Btn c="q" g="filter" label={nF ? t("Filter ({n} on)", { n: nF }) : t("Filter")} onclick={() => open({ t: "pfilter" })} /></div>
  {/if}
  {#if nF}<p class="note">{t("Showing only: {x}.", { x: fText })} <Btn c="t" label={t("Show everything")} onclick={() => { S.pf = {}; }} /></p>{/if}
  {#if list.length}
    <div class="tb">
      <div class="tr th" aria-hidden="true"><span class="cn">{t("Number")}</span><span class="sp">{t("Place")}</span></div>
      {#each list as { p, g, head, z } (p.id)}
        {#if head}
          {#if g === "?"}<h2 class="coh q"><span class="sp">{t("Needs a name")}</span></h2>
          {:else if p.co}<h2 class="coh c{hue(p.co)}"><span class="sp"><span class="co c{hue(p.co)}">{p.coCode}</span> {p.coName}{#if S.set.costs && !park(p.co)}{" "}<Tag c="no" text={t("No parking back")} />{/if}</span><Btn c="t" label={t("Change")} al={t("Change {x}", { x: p.coName ?? "" })} onclick={() => open({ t: "company", id: p.co })} /></h2>
          {:else}<h2 class="coh"><span class="sp">{t("No company")}</span></h2>{/if}
        {/if}
        <div class={["tr place-r", { z }]}>
          <button class="li sp" onclick={() => open({ t: "place", id: p.id })}>
            <span class="cn num">{p.num}</span>
            <span class="sp nm"><b>{p.name}</b><span class="dim sm">{p.addr || t("No address yet")}{#if p.type !== "Other" && !p.unknown}<span class="ty">, {typeName(p.type)}</span>{/if}</span>{#if p.skip || p.hide}<span class="tags">{#if p.skip}<Tag c="no" text={t("Not counted")} />{/if}{#if p.hide}<Tag g="lock" text={t("Private")} />{/if}</span>{/if}</span>
          </button>
          {#if p.unknown}<Btn c="p" label={t("Name it")} onclick={() => open({ t: "place", id: p.id })} />{:else}<Btn c="t" label={t("Copy")} al={t("Copy {x}", { x: p.name })} onclick={() => copyP(p.id)} />{/if}
        </div>
      {/each}
    </div>
    {#if total > rows.length}<div class="acts"><Btn label={t("Show more ({n} left)", { n: num(total - rows.length) })} onclick={() => { limit += 200; }} /></div>{/if}
  {:else if ready}<div class="empty"><p>{S.q || nF ? t("No place matches.") : t("No places yet. They get saved as you drive, or you can add them.")}</p></div>{/if}
</div>
